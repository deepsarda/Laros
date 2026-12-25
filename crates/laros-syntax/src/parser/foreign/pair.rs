//! A type and a name read ahead, with the words before them and a type after them.
//!
//! It's told by the line's first few words and at most two types, so what isn't one costs little.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::names::{holds_anything, is_foreign_null};
use crate::parser::foreign::type_at::{
    Form, TypeAt, tokens_range, type_at, type_in_code_at, whole_type_at,
};
use crate::parser::foreign::undeclared::Takes;
use crate::parser::foreign::value_type::told_by_value;
use crate::parser::stmt::{ValueSite, ends_line};
use crate::parser::type_scan::{LtBelow, TypeNames};

/// How many words before a type or a name are read with them.
const MOST_WORDS: usize = 4;

/// Where a type and a name stand: it tells which words may stand before them, and what may follow
/// the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A value's declaration, where a statement or a file's item starts.
    Value(ValueSite),
    /// The item of a `for`, before its `of`.
    Item,
    /// After `ref` or `mount`, which are names too.
    AfterWord,
    /// Where nothing else can stand, and a value may follow: a parameter, a field. The type is one
    /// that the place takes.
    WithDefault(Takes),
    /// Where nothing else can stand, nor a value: a cookie, a case's field.
    Alone,
}

impl Place {
    /// Whether nothing but a type and a name can stand there.
    const fn is_alone(self) -> bool {
        matches!(self, Self::WithDefault(_) | Self::Alone)
    }

    /// Which types may stand there.
    pub(crate) const fn takes(self) -> Takes {
        match self {
            Self::WithDefault(takes) => takes,
            Self::Value(_) | Self::Item | Self::AfterWord | Self::Alone => Takes::AnyType,
        }
    }
}

/// A word before a declaration's type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Word {
    Mut,
    Url,
    Local,
    Derived,
    Source,
    /// `let`, `const` or `var`, which declares a value in JavaScript.
    Declares,
    /// Any other name that starts lowercase, so no type.
    Unknown,
}

/// What follows a declaration's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum After {
    /// `=`.
    Value,
    /// `:=`.
    ColonValue,
    /// `: Type`, or `?: Type`.
    Type(TypeAt),
    /// A `:` and what starts a type, and has a mistake of its own.
    BrokenType,
    /// Nothing: the line ends.
    End,
    /// Anything else.
    Other,
}

/// A type and a name told ahead, by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pair {
    pub(super) place: Place,
    /// Where its first word stands.
    pub(crate) start: usize,
    /// How many words stand first.
    pub(crate) words: usize,
    pub(crate) ty: Option<TypeAt>,
    /// How many modifiers stand after the type.
    pub(crate) late: usize,
    pub(crate) name: usize,
    pub(crate) after: After,
}

impl Pair {
    /// Its word `n`, counted from its first.
    pub(crate) fn word(self, p: &mut Parser<'_>, n: usize) -> Option<Word> {
        (n < self.words)
            .then(|| word_at(p, self.start + n, self.place))
            .flatten()
    }

    /// Every word that says how the value is kept, in the order written.
    pub(crate) fn modifiers(self, p: &mut Parser<'_>) -> Vec<Word> {
        if !matches!(self.place, Place::Value(_)) {
            return Vec::new();
        }
        (self.start..self.start + self.words)
            .chain(self.name - self.late..self.name)
            .filter_map(|n| word_at(p, n, self.place))
            .filter(|word| !matches!(word, Word::Declares | Word::Unknown))
            .collect()
    }

    /// Whether its parts stand in Laros's order, however its type is written: what's wrong with it
    /// is wrong with its type alone.
    pub(crate) fn is_in_order(self, p: &mut Parser<'_>) -> bool {
        let modifiers = self.modifiers(p);
        self.ty.is_some()
            && self.late == 0
            && modifiers.len() == self.words
            && go_together(&modifiers)
            && !matches!(
                self.after,
                After::ColonValue | After::Type(_) | After::BrokenType
            )
    }

    /// The lookahead index after it, where all of it can be read.
    pub(crate) fn end(self) -> Option<usize> {
        match self.after {
            After::Type(ty) => Some(ty.end),
            After::BrokenType => None,
            _ => Some(self.name + 1),
        }
    }

    /// Its type as Laros writes it, if it has one that a value can have. Of two, it's the first,
    /// unless only the second says which: `any a: string`. For a type of any value it's the one
    /// that its value shows, `number` for `a: any = 1`.
    pub(crate) fn type_in_laros(self, p: &mut Parser<'_>) -> Option<LarosType> {
        self.type_written_by(p, TypeAt::in_laros)
    }

    /// [`Self::type_in_laros`], with a `…` for a type of any value in it.
    pub(crate) fn type_leaving_any_out(self, p: &mut Parser<'_>) -> Option<LarosType> {
        self.type_written_by(p, TypeAt::in_laros_leaving_any_out)
    }

    fn type_written_by(
        self,
        p: &mut Parser<'_>,
        in_laros: fn(TypeAt, &mut Parser<'_>) -> LarosType,
    ) -> Option<LarosType> {
        let after = match self.after {
            After::Type(ty) => Some(ty),
            _ => None,
        };
        let mut types = [self.ty, after]
            .into_iter()
            .flatten()
            .filter(|ty| ty.form != Form::Void);
        let mut ty = types.next()?;
        let mut laros = in_laros(ty, p);
        if laros.holds_anything
            && let Some(second) = types.next()
        {
            ty = second;
            laros = in_laros(ty, p);
        }
        let value = self.value(p);
        let laros = told_by_value(p, ty, laros, value);
        Some(if self.is_optional(p) || self.is_none(p, &laros) {
            laros.allowing_null()
        } else {
            laros
        })
    }

    /// Whether its value may be `null`, whatever its type says: a `?` follows the name, as in
    /// `name?: Type`, or it starts as `null`, as in `name: Type = undefined`.
    pub(super) fn is_optional(self, p: &mut Parser<'_>) -> bool {
        let has_question = matches!(self.after, After::Type(_) | After::BrokenType)
            && p.nth(self.name + 1) == SyntaxKind::QUESTION;
        has_question
            || self.one_token_value(p).is_some_and(|value| {
                let value = &p.text()[value];
                value == "null" || is_foreign_null(value)
            })
    }

    /// Its value, where that's one token, or a string.
    pub(super) fn one_token_value(self, p: &mut Parser<'_>) -> Option<TextRange> {
        let value = self.value(p)?;
        let ends = ends_line(p, value + 1) || p.nth(value + 1) == SyntaxKind::COMMA;
        ends.then(|| tokens_range(p, value, value + 1))
    }

    /// The lookahead token that its value starts with, if it has one.
    pub(super) fn value(self, p: &mut Parser<'_>) -> Option<usize> {
        match self.after {
            After::Value => Some(self.name + 2),
            After::ColonValue => Some(self.name + 3),
            After::Type(ty) if p.nth(ty.end) == SyntaxKind::EQ => Some(ty.end + 1),
            _ => None,
        }
    }
}

/// Whether `modifiers` stand before a type together, in that order (Language specification →
/// Declarations → Values).
pub(super) const fn go_together(modifiers: &[Word]) -> bool {
    matches!(
        modifiers,
        [] | [Word::Mut | Word::Derived | Word::Source] | [Word::Url | Word::Local, Word::Mut]
    )
}

/// The type and the name at lookahead token `start`, in either order and with words before them,
/// if they stand there. A name alone is one where a word before it says so, like `let`.
///
/// A type whose name is a lowercase word that no language has for one is none here: `foo a` may be
/// anything where a statement starts, and elsewhere it's in Laros's order.
pub(crate) fn pair_at(p: &mut Parser<'_>, start: usize, place: Place) -> Option<Pair> {
    let mut words = 0;
    loop {
        let at = start + words;
        if let Some(pair) = typed_at(p, start, words, place) {
            return Some(pair);
        }
        if word_at(p, at, place).is_none() {
            // The last word is what's declared.
            words = words.checked_sub(1)?;
            break;
        }
        if words == MOST_WORDS || p.nth_break_before(at + 1) {
            break;
        }
        words += 1;
    }
    let (words, ty, name) = match place {
        Place::Value(_) => {
            // Two words that say nothing are the declaration's, however many follow, unless one after
            // them declares a value: `private const n = 1`.
            if words > 1 && word_at(p, start, place) == Some(Word::Unknown) {
                let declares =
                    (1..words).find(|&n| word_at(p, start + n, place) == Some(Word::Declares));
                words = declares
                    .map(|n| n + 1)
                    .filter(|&n| p.nth(start + n + 1) == SyntaxKind::EQ)
                    .unwrap_or(1);
            }
            (words, None, start + words)
        }
        Place::Item | Place::AfterWord | Place::WithDefault(_) | Place::Alone => {
            let declares = (0..words).find(|&n| is_declaring_word(p, start + n))?;
            let at = start + declares + 1;
            // `const foo a`. With no `of` after them, the second is the list: `const item items`.
            let ty = type_at(p, at, TypeNames::Any).filter(|ty| {
                ty.end <= start + words
                    && p.nth(ty.end) == SyntaxKind::NAME
                    && (place != Place::Item || is_word_before_list(p, ty.end + 1))
            });
            (declares + 1, ty, ty.map_or(at, |ty| ty.end))
        }
    };
    if words == 0 || p.nth(name) != SyntaxKind::NAME {
        return None;
    }
    Some(Pair {
        place,
        start,
        words,
        ty,
        late: 0,
        name,
        after: after_name(p, name + 1, place),
    })
}

/// The pair at lookahead token `start` whose type or name stands after `words` words, with a type
/// before the name or after it.
fn typed_at(p: &mut Parser<'_>, start: usize, words: usize, place: Place) -> Option<Pair> {
    let at = start + words;
    let mut pair = Pair {
        place,
        start,
        words,
        ty: None,
        late: 0,
        name: at,
        after: After::Other,
    };
    if is_name(p, at, place) {
        pair.after = after_name(p, at + 1, place);
        if matches!(
            pair.after,
            After::Type(_) | After::ColonValue | After::BrokenType
        ) {
            return Some(pair);
        }
    }
    let ty = type_before_name(p, start, words, place)?;
    if is_name_instead(p, start, words, ty, place) {
        return (words > 0).then_some(pair);
    }
    if matches!(place, Place::Value(_)) {
        while is_late_word(p, ty.end + pair.late, place) {
            pair.late += 1;
        }
    }
    pair.ty = Some(ty);
    pair.name = ty.end + pair.late;
    pair.after = after_name(p, pair.name + 1, place);
    let named =
        is_name(p, pair.name, place) && (!p.nth_break_before(pair.name) || p.in_list_or_parens());
    // A capital is another mistake in a value's name, once the rest tells a declaration without it.
    let is_value = matches!(place, Place::Value(_))
        && is_uppercase(p, pair.name)
        && matches!(pair.after, After::End | After::Other);
    let told = !is_value || is_declaring_word(p, start) || ty.is_refused();
    (named && told).then_some(pair)
}

/// The type after `words` words from lookahead token `start`, where a name may follow it.
fn type_before_name(
    p: &mut Parser<'_>,
    start: usize,
    words: usize,
    place: Place,
) -> Option<TypeAt> {
    let at = start + words;
    if place.is_alone() {
        return type_at(p, at, TypeNames::Foreign);
    }
    let ty = type_in_code_at(p, at)?;
    let Place::Value(_) = place else {
        return Some(ty);
    };
    // A `(` after a name calls it.
    if words > 0
        && p.nth(at) == SyntaxKind::L_PAREN
        && word_at(p, at - 1, place) == Some(Word::Unknown)
    {
        return None;
    }
    let is_word = ty.starts_lowercase(p);
    // The first of `long long a` is a word before the type.
    if is_word
        && ty.end == at + 1
        && p.nth(at + 1) == SyntaxKind::NAME
        && p.nth(at + 2) == SyntaxKind::NAME
        && !p.nth_break_before(at + 2)
    {
        return None;
    }
    // `any word` may be a line's first two.
    let may_be_text = words == 0 && ty.end == at + 1 && holds_anything(p.nth_text(at));
    if ty.may_start_a_value(p) || may_be_text {
        let one_mark = p.nth(ty.end - 1) == SyntaxKind::QUESTION;
        let is_told = p.nth(ty.end) == SyntaxKind::NAME
            && match p.nth(ty.end + 1) {
                SyntaxKind::EQ => true,
                SyntaxKind::COMMA => one_mark,
                _ => one_mark && ends_line(p, ty.end + 1),
            };
        if !is_told {
            return None;
        }
    }
    ty.is_in_one_statement(p).then_some(ty)
}

/// Whether the type `ty`, after `words` words, is the declaration's name: `X` in `let X = 3`, and
/// `Item` in `const Item of items`.
fn is_name_instead(
    p: &mut Parser<'_>,
    start: usize,
    words: usize,
    ty: TypeAt,
    place: Place,
) -> bool {
    if ty.end != ty.start + 1 || p.nth(ty.start) != SyntaxKind::NAME {
        return false;
    }
    if !matches!(place, Place::Value(_)) {
        return (0..words).any(|n| is_declaring_word(p, start + n)) && !is_name(p, ty.end, place);
    }
    match p.nth(ty.end) {
        SyntaxKind::COLON => true,
        SyntaxKind::EQ => words > 0,
        _ => word_at(p, start, place) == Some(Word::Declares) && ends_line(p, ty.end),
    }
}

/// Whether lookahead token `n` is a name, and none of the words of a `for`'s header.
fn is_name(p: &mut Parser<'_>, n: usize, place: Place) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && !(place == Place::Item && is_word_before_list(p, n) && !is_word_before_list(p, n + 1))
}

/// Whether lookahead token `n` is the header's `of`, or the `in` of other languages.
fn is_word_before_list(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_is_contextual_kw(n, "of") || p.nth_is_contextual_kw(n, "in")
}

/// Whether the word at lookahead token `n`, after a declaration's type, is a modifier out of its
/// place. All but `mut` are names too, as in `number derived = 1`, so the name stands after it on
/// its line: `number derived g = 1`.
fn is_late_word(p: &mut Parser<'_>, n: usize, place: Place) -> bool {
    if p.nth_break_before(n) && !p.in_list_or_parens() {
        return false; // it starts the next statement
    }
    match word_at(p, n, place) {
        Some(Word::Mut) => true,
        Some(Word::Url | Word::Local | Word::Derived | Word::Source) => {
            matches!(p.nth(n + 1), SyntaxKind::NAME | SyntaxKind::KW_MUT)
                && !p.nth_break_before(n + 1)
        }
        _ => false,
    }
}

pub(super) fn is_uppercase(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
}

/// What follows a name, from lookahead token `n` on.
fn after_name(p: &mut Parser<'_>, n: usize, place: Place) -> After {
    let is_value = matches!(place, Place::Value(_));
    if p.nth(n) == SyntaxKind::EQ {
        return After::Value;
    }
    if is_value && ends_line(p, n) {
        return After::End;
    }
    // TypeScript's `name?: Type` too.
    let optional = p.nth(n) == SyntaxKind::QUESTION;
    let ty = n + usize::from(optional) + 1;
    if p.nth(ty - 1) != SyntaxKind::COLON {
        return After::Other;
    }
    if p.nth(ty) == SyntaxKind::EQ && !optional && (is_value || place.is_alone()) {
        return After::ColonValue;
    }
    // Any name is a type after a `:` where only a type can be.
    let names = match place {
        Place::WithDefault(_) | Place::Alone | Place::Item => TypeNames::Any,
        Place::Value(_) | Place::AfterWord => TypeNames::Foreign,
    };
    let lt_below = if is_value {
        LtBelow::Element
    } else {
        LtBelow::TypeArgs
    };
    match whole_type_at(p, ty, names, lt_below) {
        // With no `of` after it, what stands after the `:` is the list: `for (task : tasks)`.
        Some(ty) if place == Place::Item && !is_word_before_list(p, ty.end) => After::Other,
        Some(ty) if is_value && ty.form != Form::Untold && !ty.is_in_one_statement(p) => {
            After::Other
        }
        Some(ty) => After::Type(ty),
        None if place.is_alone() && starts_type(p.nth(ty)) => After::BrokenType,
        None => After::Other,
    }
}

const fn starts_type(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::L_PAREN
    )
}

/// The word at lookahead token `n`, if one may stand before a type and a name in `place`.
pub(super) fn word_at(p: &mut Parser<'_>, n: usize, place: Place) -> Option<Word> {
    let is_value = matches!(place, Place::Value(_));
    if is_value && p.nth(n) == SyntaxKind::KW_MUT {
        return Some(Word::Mut);
    }
    if !is_name(p, n, place) || is_uppercase(p, n) {
        return None;
    }
    Some(match p.nth_text(n) {
        "let" | "const" | "var" => Word::Declares,
        "url" if is_value => Word::Url,
        "local" if is_value => Word::Local,
        "derived" if is_value => Word::Derived,
        "source" if is_value => Word::Source,
        _ => Word::Unknown,
    })
}

/// Whether lookahead token `n` is `let`, `const` or `var`, with what it declares after it on its
/// line.
pub(crate) fn is_declaring_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && matches!(p.nth_text(n), "let" | "const" | "var")
        && !ends_line(p, n + 1)
}

/// Whether lookahead token `n` is [another language's `null`](is_foreign_null).
pub(crate) fn at_foreign_null(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && is_foreign_null(p.nth_text(n))
}

/// Whether the name at lookahead token `n` has a value, with a type after the name or without:
/// `i = 0`, `i := 0` or `i: number = 0`.
pub(crate) fn has_value(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && match after_name(p, n + 1, Place::Value(ValueSite::Body)) {
            After::Value | After::ColonValue => true,
            After::Type(ty) => p.nth(ty.end) == SyntaxKind::EQ,
            _ => false,
        }
}
