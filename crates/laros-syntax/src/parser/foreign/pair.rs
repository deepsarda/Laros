//! A type and a name read ahead, with the words before them and a type after them.
//!
//! It's told by the line's first few words and at most two types, so what isn't one costs little.

use crate::SyntaxKind;
use crate::name_case::starts_uppercase;
use crate::parser::Parser;
use crate::parser::foreign::names::{is_foreign_type_name, laros_name_of};
use crate::parser::foreign::report::place_of_row;
use crate::parser::foreign::type_at::{
    TypeAt, TypeNames, type_at, type_behind_at, type_in_code_at,
};
use crate::parser::stmt::{ValueSite, ends_line, is_keyword};

/// How many words before a type or a name are read with them.
const MOST_WORDS: usize = 4;

/// Which types may stand in a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Takes {
    /// Any that a value can have.
    AnyType,
    /// One that has a text form, as an environment variable's does (API reference → 5.2 The
    /// text-form rule): no record, no list, and a union only where no case holds data.
    TextForm,
}

/// Where a type and a name stand: it tells which words may stand before them, and what may follow
/// the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A value's declaration, where a statement or a file's item starts.
    Value(ValueSite),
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
            Self::Value(_) | Self::AfterWord | Self::Alone => Takes::AnyType,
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
    /// `: Type`, or `?: Type`, or Go's type with nothing before it.
    Type(TypeAt),
    /// A `:` and a `(` that starts no type which can be read ahead.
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
        (0..self.words)
            .filter_map(|n| self.word(p, n))
            .filter(|word| !matches!(word, Word::Declares | Word::Unknown))
            .collect()
    }

    /// Whether its parts stand in Laros's order, however its type is written: what's wrong with it
    /// is wrong with its type alone.
    pub(crate) fn is_in_order(self, p: &mut Parser<'_>) -> bool {
        let modifiers = self.modifiers(p);
        self.ty.is_some()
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
/// A type whose name is a lowercase word that no language has for one is only one before a name with a value:
/// `foo a` may be anything where a statement starts, and elsewhere it's in Laros's order.
pub(crate) fn pair_at(p: &mut Parser<'_>, start: usize, place: Place) -> Option<Pair> {
    let mut words = 0;
    loop {
        if let Some(pair) = typed_at(p, start, words, place) {
            return Some(pair);
        }
        if word_at(p, start + words, place).is_none() {
            break;
        }
        words += 1;
        if words > MOST_WORDS || p.nth_break_before(start + words) {
            break;
        }
    }
    // The last word is what's declared.
    let words = words.checked_sub(1).filter(|&words| words > 0)?;
    let name = start + words;
    let is_told =
        matches!(place, Place::Value(_)) || word_at(p, start, place) == Some(Word::Declares);
    if !is_told || p.nth(name) != SyntaxKind::NAME {
        return None;
    }
    Some(Pair {
        place,
        start,
        words,
        ty: None,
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
        name: at,
        after: After::Other,
    };
    if p.nth(at) == SyntaxKind::NAME {
        pair.after = after_name(p, at + 1, place);
        // The name in `let X = 3` could be a type's.
        let is_name = match pair.after {
            After::Type(_) | After::ColonValue | After::BrokenType => true,
            After::Value => words > 0,
            After::End => words > 0 && word_at(p, start, place) == Some(Word::Declares),
            After::Other => false,
        };
        if is_name {
            return Some(pair);
        }
    }
    let ty = type_in_code_at(p, at).or_else(|| unknown_type_at(p, at, place))?;
    let is_value = matches!(place, Place::Value(_));
    // `any word` may be a line's first two, and `short ? a : b` a value.
    let word = p.nth_text(at);
    let may_be_text = words == 0 && is_foreign_type_name(word) && laros_name_of(word).is_none();
    if is_value && (may_be_text || ty.may_start_a_value(p)) {
        let after = ty.end + 1;
        let ends = p.nth(ty.end - 1) == SyntaxKind::QUESTION && ends_line(p, after);
        if p.nth(after) != SyntaxKind::EQ && !ends {
            return None;
        }
    }
    pair.ty = Some(ty);
    pair.name = ty.end;
    pair.after = after_name(p, ty.end + 1, place);
    let is_named =
        p.nth(ty.end) == SyntaxKind::NAME && (!p.nth_break_before(ty.end) || p.in_list_or_parens());
    is_named.then_some(pair)
}

/// The type at lookahead token `n` whose first word nothing knows, where only a type can stand: before a name
/// and its value, like the `duration` of `duration timeout = 5s`. Name lookup tells which one was meant.
fn unknown_type_at(p: &mut Parser<'_>, n: usize, place: Place) -> Option<TypeAt> {
    let word = p.nth_text(n);
    let is_known = word == "key" || is_keyword(word) || place_of_row(word).is_some();
    if is_known || word_at(p, n, place) != Some(Word::Unknown) {
        return None;
    }
    let ty = type_at(p, n, TypeNames::Any)?;
    let is_before_value = p.nth(ty.end) == SyntaxKind::NAME
        && !p.nth_break_before(ty.end)
        && p.nth(ty.end + 1) == SyntaxKind::EQ;
    is_before_value.then_some(ty)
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
        let alone = place.is_alone().then(|| type_alone_at(p, n)).flatten();
        return alone.map_or(After::Other, After::Type);
    }
    if p.nth(ty) == SyntaxKind::EQ && !optional {
        return After::ColonValue;
    }
    // Any name is a type after a `:` where only a type can be.
    let names = if place.is_alone() {
        TypeNames::Any
    } else {
        TypeNames::Known
    };
    match type_behind_at(p, ty, names) {
        Some(ty) => After::Type(ty),
        None if place.is_alone() && p.nth(ty) == SyntaxKind::L_PAREN => After::BrokenType,
        None => After::Other,
    }
}

/// The type at lookahead token `n`, straight behind a name and with nothing else after it on its line, as in
/// Go: `title string`.
fn type_alone_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let is_name = !starts_uppercase(p.nth_text(n - 1))
        && laros_name_of(p.nth_text(n - 1)).is_none()
        && !is_declaring_word(p, n - 1);
    // A `(` opens the parameters of a function: `void onSave()`. A `{` opens its body, behind a header
    // that's never closed.
    let opens = matches!(p.nth(n), SyntaxKind::L_PAREN | SyntaxKind::L_BRACE);
    if !is_name || p.nth_break_before(n) || opens {
        return None;
    }
    let ty = type_behind_at(p, n, TypeNames::Known)?;
    let ends = ends_line(p, ty.end)
        || matches!(
            p.nth(ty.end),
            SyntaxKind::COMMA | SyntaxKind::R_PAREN | SyntaxKind::EQ
        );
    ends.then_some(ty)
}

/// The word at lookahead token `n`, if one may stand before a type and a name in `place`.
pub(super) fn word_at(p: &mut Parser<'_>, n: usize, place: Place) -> Option<Word> {
    let is_value = matches!(place, Place::Value(_));
    if is_value && p.nth(n) == SyntaxKind::KW_MUT {
        return Some(Word::Mut);
    }
    if p.nth(n) != SyntaxKind::NAME || starts_uppercase(p.nth_text(n)) {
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
/// line. In front of a `.` it's a module's name, as in `let.Page x`.
pub(crate) fn is_declaring_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && matches!(p.nth_text(n), "let" | "const" | "var")
        && p.nth(n + 1) != SyntaxKind::DOT
        && !ends_line(p, n + 1)
}
