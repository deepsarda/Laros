//! A value declaration written in another language's words or order: `let x = 3`, `int x = 3`,
//! `string[] a = []`, `local string a = ""`, `x: number = 3`.
//!
//! Each is one mistake, told by what a declaration always has: a name, with words or a type before
//! it on its line, and usually an `=` after it. The name is declared all the same, so whatever uses
//! it below gives nothing more.
//!
//! Everything is told ahead, by the line's first few tokens and at most two types, so a line that
//! isn't one costs little.

mod loop_item;
mod messages;

use laros_base::Name;
use laros_diagnostics::{Arg, Code};

pub(super) use self::loop_item::{
    at_word_before_item, has_value, parse_type_after_item, refuse_word_before_item,
};
use self::messages::report;
pub(super) use self::messages::{report_no_type, tokens_range};

use crate::SyntaxKind;
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::{
    ContextualStmt, StmtList, ValueSite, borrowed, contextual_stmt_at, decl, foreign_type,
    misplaced, void_value,
};
use crate::parser::{Parser, decls, expr};

/// How many words before a type or a name are read as the declaration's.
const MOST_WORDS: usize = 4;

/// A word before a declaration's type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Word {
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

/// A type, from one lookahead token up to another.
#[derive(Debug, Clone, Copy)]
pub(super) struct TypeAt {
    pub(super) start: usize,
    pub(super) end: usize,
    /// It's none of a value's in Laros: `int`, `T[]` or `T | U`, as another language writes one,
    /// or `void`.
    pub(super) foreign: bool,
    /// Where its `?`s start, when they make it no type: `int?`, `number??`.
    marks: Option<usize>,
}

impl TypeAt {
    /// The type at lookahead token `n` that another language calls by one word, like `int`.
    pub(super) const fn foreign_name(n: usize) -> Self {
        Self {
            start: n,
            end: n + 1,
            foreign: true,
            marks: None,
        }
    }
}

/// What follows a declaration's name.
#[derive(Debug, Clone, Copy)]
enum After {
    /// `=`.
    Value,
    /// `:=`.
    ColonValue,
    /// `: Type`.
    Type(TypeAt),
    /// Nothing: the line ends.
    End,
    /// Something no declaration goes on with.
    Other,
}

/// A declaration told ahead.
#[derive(Debug, Clone, Copy)]
pub(super) struct Misread {
    site: ValueSite,
    /// How many words stand first.
    words: usize,
    ty: Option<TypeAt>,
    /// How many modifiers stand after the type.
    late: usize,
    /// The lookahead index of its name.
    name: usize,
    after: After,
}

/// Whether the word at the cursor starts something else than a declaration written another way: one
/// of the language's own, like `union U = A | B`, wherever it stands, a statement of the
/// language's, or another language's, like `throw e` or `not c`.
pub(super) fn is_another_statement(p: &mut Parser<'_>, site: ValueSite) -> bool {
    !matches!(contextual_stmt_at(p), None | Some(ContextualStmt::Value))
        || misplaced::at_top_level_item(p, StmtList::Code)
        || (site == ValueSite::Body && (borrowed::at_borrowed_stmt(p) || expr::at_foreign_word(p)))
}

/// The declaration at the cursor that's written another way than Laros writes one, in a list of
/// kind `list`, where [no other statement](is_another_statement) starts. In a body that produces
/// markup, a line of words is text (`S024`), so there more tells a declaration than two words.
///
/// A file's top level holds only constants, so there one with a modifier is no declaration.
pub(super) fn misread_at(p: &mut Parser<'_>, site: ValueSite, list: StmtList) -> Option<Misread> {
    let misread = shape_at(p, site)?;
    let declares = (0..misread.words).any(|n| word_at(p, n) == Some(Word::Declares));
    if site == ValueSite::File && !declares && !modifiers(p, misread).is_empty() {
        return None;
    }
    let accepted = match misread.after {
        After::Value | After::ColonValue => true,
        After::Type(ty) => {
            p.nth(ty.end) == SyntaxKind::EQ || (list != StmtList::UiBody && ends_line(p, ty.end))
        }
        After::End | After::Other if site == ValueSite::File => names_its_type(p, misread),
        After::End | After::Other => stands_without_value(p, misread, list),
    };
    (accepted && !is_whole(p, misread)).then_some(misread)
}

/// Whether `misread` has a type or a word for one, or `let` or the like: more than words that may
/// mean anything.
fn names_its_type(p: &mut Parser<'_>, misread: Misread) -> bool {
    misread.ty.is_some()
        || word_at(p, 0) == Some(Word::Declares)
        || foreign_type::laros_name_of(p.current_text()).is_some()
}

/// Whether `misread`, with no value, is a declaration still.
fn stands_without_value(p: &mut Parser<'_>, misread: Misread, list: StmtList) -> bool {
    let ends = matches!(misread.after, After::End);
    let first = word_at(p, 0);
    if misread.words > 0 && first == Some(Word::Mut) {
        return true;
    }
    if list == StmtList::UiBody {
        // `let me know` is text, as `local news` is.
        let of_language = misread.ty.is_some_and(|ty| {
            (ty.foreign && ty.marks.is_none())
                || matches!(
                    p.nth(ty.start),
                    SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
                )
        });
        let declares = first == Some(Word::Declares)
            && (misread.words == 1 || word_at(p, 1) == Some(Word::Mut));
        return ends && (of_language || declares);
    }
    if list == StmtList::Insertion && is_two_words(p, misread) {
        return false; // a value, and a word left over
    }
    match misread.ty {
        Some(ty) => misread.words > 0 || misread.late > 0 || (ty.foreign && ends),
        None => {
            // `hello there` is one, and so is `hello there, you`; `print user.name` is a word and
            // a value.
            first != Some(Word::Unknown)
                || ends
                || matches!(
                    p.nth(misread.name + 1),
                    SyntaxKind::NAME | SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::BANG
                )
        }
    }
}

/// Reads ahead the words, the type and the name of a declaration, whether it's written as Laros
/// writes one or not.
fn shape_at(p: &mut Parser<'_>, site: ValueSite) -> Option<Misread> {
    let mut words = 0;
    let mut ty = type_before_name(p, 0);
    while ty.is_none() && words < MOST_WORDS && word_at(p, words).is_some() {
        let next = words + 1;
        if p.nth_break_before(next) {
            break;
        }
        // A `(` after a name calls it.
        ty = (p.nth(next) != SyntaxKind::L_PAREN)
            .then(|| type_before_name(p, next))
            .flatten();
        if ty.is_none() && word_at(p, next).is_none() {
            break;
        }
        words = next;
    }
    let mut late = 0;
    let name = match ty {
        Some(read) if is_name_instead(p, words, read) => {
            ty = None;
            read.start
        }
        Some(ty) => {
            while is_late_word(p, ty.end + late) {
                late += 1;
            }
            ty.end + late
        }
        // Two words that say nothing are the declaration's, however many follow.
        None if words > 1 && word_at(p, 0) == Some(Word::Unknown) => {
            words = 1;
            1
        }
        None => words,
    };
    if p.nth(name) != SyntaxKind::NAME || (name > 0 && p.nth_break_before(name)) {
        return None;
    }
    let after = after_name(p, name + 1);
    // A capital is another mistake in the name, once the rest tells a declaration without it.
    if is_uppercase(p, name)
        && matches!(after, After::End | After::Other)
        && word_at(p, 0) != Some(Word::Declares)
        && !ty.is_some_and(|ty| ty.foreign)
    {
        return None;
    }
    if ty.is_none() && words == 0 && !matches!(after, After::ColonValue | After::Type(_)) {
        return None; // `x = 3` assigns
    }
    Some(Misread {
        site,
        words,
        ty,
        late,
        name,
        after,
    })
}

/// Whether the type read at `ty`, after `words` words, is the declaration's name, with a capital:
/// `X` in `let X = 3` and `X: number = 3`.
fn is_name_instead(p: &mut Parser<'_>, words: usize, ty: TypeAt) -> bool {
    if ty.end != ty.start + 1 || p.nth(ty.start) != SyntaxKind::NAME {
        return false;
    }
    match p.nth(ty.end) {
        SyntaxKind::COLON => true,
        SyntaxKind::EQ => words > 0,
        _ => word_at(p, 0) == Some(Word::Declares) && ends_line(p, ty.end),
    }
}

/// Whether the word at lookahead token `n`, after a declaration's type, is a modifier out of its
/// place. All but `mut` are names too, as in `number derived = 1`, so the name stands after it on
/// its line: `number derived g = 1`.
fn is_late_word(p: &mut Parser<'_>, n: usize) -> bool {
    match word_at(p, n) {
        Some(Word::Mut) => true,
        Some(Word::Url | Word::Local | Word::Derived | Word::Source) => {
            matches!(p.nth(n + 1), SyntaxKind::NAME | SyntaxKind::KW_MUT)
                && !p.nth_break_before(n + 1)
        }
        _ => false,
    }
}

fn is_uppercase(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
}

fn after_name(p: &mut Parser<'_>, n: usize) -> After {
    if p.nth(n) == SyntaxKind::EQ {
        return After::Value;
    }
    if ends_line(p, n) {
        return After::End;
    }
    // TypeScript's `name?: Type` too.
    let optional = p.nth(n) == SyntaxKind::QUESTION;
    let n = n + usize::from(optional);
    if p.nth(n) == SyntaxKind::COLON {
        if p.nth(n + 1) == SyntaxKind::EQ && !optional {
            return After::ColonValue;
        }
        if let Some(ty) = marked_type_at(p, n + 1).or_else(|| type_at(p, n + 1)) {
            return After::Type(ty);
        }
        if foreign_type::is_foreign_name(p, n + 1) {
            return After::Type(TypeAt::foreign_name(n + 1));
        }
    }
    After::Other
}

/// The type at lookahead token `n`, written either way.
pub(super) fn type_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let (end, foreign) = if let Some(end) = void_value::scan(p, n) {
        (end, true)
    } else if let Some(end) = foreign_type::scan(p, n) {
        (end, true)
    } else {
        (foreign_type::end_of_type(p, n)?, false)
    };
    let on_one_line = (n + 1..end).all(|i| !p.nth_break_before(i));
    on_one_line.then_some(TypeAt {
        start: n,
        end,
        foreign,
        marks: None,
    })
}

/// The type at lookahead token `n` that a name follows: [`type_at`], or one whose `?`s make it none.
/// `int ?? a` is a value, and only its `=` makes `int?? a = null` a declaration.
fn type_before_name(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    marked_type_at(p, n)
        .filter(|ty| {
            let one_mark = p.nth(ty.end - 1) == SyntaxKind::QUESTION;
            p.nth(ty.end) == SyntaxKind::NAME
                && (p.nth(ty.end + 1) == SyntaxKind::EQ || (one_mark && ends_line(p, ty.end + 1)))
        })
        .or_else(|| type_at(p, n))
}

/// The type at lookahead token `n` whose `?`s make it none, on one line.
fn marked_type_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let (marks, end) = foreign_type::scan_marks(p, n)?;
    let on_one_line = (n + 1..end).all(|i| !p.nth_break_before(i));
    on_one_line.then_some(TypeAt {
        start: n,
        end,
        foreign: true,
        marks: Some(marks),
    })
}

/// The word at lookahead token `n`, if a declaration may have it before its type.
fn word_at(p: &mut Parser<'_>, n: usize) -> Option<Word> {
    if p.nth(n) == SyntaxKind::KW_MUT {
        return Some(Word::Mut);
    }
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    Some(match p.nth_text(n) {
        "url" => Word::Url,
        "local" => Word::Local,
        "derived" => Word::Derived,
        "source" => Word::Source,
        "let" | "const" | "var" => Word::Declares,
        _ if is_uppercase(p, n) => return None,
        _ => Word::Unknown,
    })
}

/// Whether lookahead token `n` is `let`, `const` or `var`, with what it declares after it on its
/// line.
pub(super) fn is_declaring_word(p: &mut Parser<'_>, n: usize) -> bool {
    word_at(p, n) == Some(Word::Declares) && !ends_line(p, n + 1)
}

/// Every word of `misread` that says how the value is kept, in the order written.
fn modifiers(p: &mut Parser<'_>, misread: Misread) -> Vec<Word> {
    let late = misread.name - misread.late;
    (0..misread.words)
        .chain(late..misread.name)
        .filter_map(|n| word_at(p, n))
        .filter(|word| !matches!(word, Word::Declares | Word::Unknown))
        .collect()
}

/// Whether `modifiers` stand before a type together, in that order (Language specification →
/// Declarations → Values).
const fn go_together(modifiers: &[Word]) -> bool {
    matches!(
        modifiers,
        [] | [Word::Mut | Word::Derived | Word::Source] | [Word::Url | Word::Local, Word::Mut]
    )
}

/// Whether `misread` is a declaration as Laros writes one, which the value declaration's own
/// production reads.
fn is_whole(p: &mut Parser<'_>, misread: Misread) -> bool {
    let words = modifiers(p, misread);
    misread.ty.is_some_and(|ty| !ty.foreign)
        && misread.late == 0
        && words.len() == misread.words
        && go_together(&words)
        && !matches!(misread.after, After::ColonValue | After::Type(_))
}

/// Reads the declaration at the cursor into the node open around it, with its one error.
pub(super) fn parse_misread(p: &mut Parser<'_>, misread: Misread) {
    if is_two_words(p, misread) {
        parse_two_words(p);
        return;
    }
    let name = name_to_write(p, misread.name);
    report(p, misread, &name);
    let keeps = match misread.site {
        ValueSite::Body => modifiers(p, misread),
        ValueSite::File => Vec::new(),
    };
    let main = keeps
        .iter()
        .copied()
        .find(|word| *word != Word::Mut)
        .or_else(|| keeps.first().copied());

    let mut main_read = false;
    for _ in 0..misread.words {
        bump_word(p, main, &mut main_read);
    }
    if let Some(ty) = misread.ty {
        parse_type(p, ty);
    }
    for _ in 0..misread.late {
        bump_word(p, main, &mut main_read);
    }
    decls::parse_name_def(p);
    parse_type_after_name(p, misread.after);
    if p.eat(SyntaxKind::EQ) {
        decl::parse_stmt_value(p, "=");
    } else {
        p.recover_rest_of_statement();
    }
}

/// The `: Type` at the cursor after a declaration's name, or the `:` of a `:=`, if `after` has one.
fn parse_type_after_name(p: &mut Parser<'_>, after: After) {
    if !matches!(after, After::Type(_) | After::ColonValue) {
        return;
    }
    let colon = p.start();
    p.eat(SyntaxKind::QUESTION);
    p.bump();
    colon.complete(p, SyntaxKind::ERROR);
    if let After::Type(ty) = after {
        parse_type(p, ty);
    }
}

/// The name at lookahead token `n` as the declaration's message writes it. One with a capital is a
/// mistake of its own, reported here, and is written as that error renames it.
pub(super) fn name_to_write(p: &mut Parser<'_>, n: usize) -> String {
    if is_uppercase(p, n) {
        let range = p.nth_range(n);
        decls::report_uppercase_constant(p, range)
    } else {
        p.nth_text(n).to_owned()
    }
}

/// Whether `misread` is only two words that say nothing, like `hello there`.
fn is_two_words(p: &mut Parser<'_>, misread: Misread) -> bool {
    misread.words == 1
        && misread.ty.is_none()
        && matches!(misread.after, After::End | After::Other)
        && word_at(p, 0) == Some(Word::Unknown)
        && foreign_type::laros_name_of(p.current_text()).is_none()
}

/// Two words where code goes: a declaration that stops after its name, so the second has no
/// starting value (Language specification → Markup → Text, rule 2). What was meant isn't known, so
/// neither is looked up, and nothing is declared.
fn parse_two_words(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    let name = p.current_range();
    let written = Arg::Name(Name::new(p.current_text()));
    p.error_at(Code::S085, name, [written]);
    p.skip_rest_of_line();
    err.complete(p, SyntaxKind::ERROR);
}

/// Takes the word at the cursor: the `main` modifier and the `mut` after it as the declaration's
/// own tokens, so the value is kept as it was meant to be, and any other in an error node.
fn bump_word(p: &mut Parser<'_>, main: Option<Word>, main_read: &mut bool) {
    let word = word_at(p, 0);
    if word == main && !*main_read {
        *main_read = true;
        p.bump_remap(match word {
            Some(Word::Url) => Some(SyntaxKind::URL_KW),
            Some(Word::Local) => Some(SyntaxKind::LOCAL_KW),
            Some(Word::Derived) => Some(SyntaxKind::DERIVED_KW),
            Some(Word::Source) => Some(SyntaxKind::SOURCE_KW),
            _ => None,
        });
    } else if word == Some(Word::Mut) && *main_read && matches!(main, Some(Word::Url | Word::Local))
    {
        p.bump();
    } else {
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
}

/// The type `ty` at the cursor. One written another way, or that names another language's, is an
/// error node, so nothing is looked up in it: the declaration's error writes it right.
fn parse_type(p: &mut Parser<'_>, ty: TypeAt) {
    if !foreign_type::names_foreign_type(p, ty.end - ty.start) {
        if ty.marks.is_some() {
            // Which type it is stays known, and the `?` too many is said.
            let quiet = p.ctx().quiet();
            let _ = p.with_ctx(quiet, decls::parse_type_node);
            return;
        }
        if !ty.foreign {
            decls::parse_type(p);
            return;
        }
    }
    let err = p.start();
    for _ in ty.start..ty.end {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
}
