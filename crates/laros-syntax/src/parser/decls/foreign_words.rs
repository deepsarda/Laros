//! The words TypeScript writes where Laros has none: `async` and `export default` before what's
//! declared, `type` before what's imported, and `const` or `readonly` before a parameter's type.
//! Each is one error, in an error node, and what follows it is read as ever.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::decls::dispatch;
use crate::parser::decls::foreign_types::{allowing_null, type_at};
use crate::parser::decls::imports::parse_refused_exports;
use crate::parser::decls::strings::at_string;
use crate::parser::decls::typed_name::name_before_type_at;
use crate::parser::{Parser, note};

/// Takes a `default` at the cursor, after the `export` at `export` on its line, and returns
/// whether one stood there. A `.` after it makes it a package's name, whose type a constant has.
pub(super) fn refuse_default(p: &mut Parser<'_>, export: TextRange) -> bool {
    if !p.at_contextual_kw("default") || p.current_break_before() || p.nth(1) == SyntaxKind::DOT {
        return false;
    }
    let example = format!("export {}", declaration_at(p, 1));
    let written = export.cover(p.current_range());
    refuse_word(p, written, NoteId::ExportAlone, example);
    true
}

/// Takes the names JavaScript lists after the `export` at `export`, `{ a, b }`, `type { A }`, `*` or
/// `a from`, with the file they come from, and returns whether there were any. Laros exports a name
/// where it's declared, and has no re-exports (Compiler → 10. The front end → Name resolution →
/// Imports, item 2).
pub(super) fn refuse_export_list(p: &mut Parser<'_>, export: TextRange) -> bool {
    if p.current_break_before() {
        return false;
    }
    let is_type_list =
        p.at_contextual_kw("type") && matches!(p.nth(1), SyntaxKind::L_BRACE | SyntaxKind::STAR);
    // The last token the message quotes.
    let last = match p.current() {
        SyntaxKind::L_BRACE | SyntaxKind::STAR => 0,
        SyntaxKind::NAME if p.nth_is_contextual_kw(1, "from") && at_string(p, 2) => 1,
        SyntaxKind::NAME if is_type_list => 0,
        _ => return false,
    };
    let range = export.cover(p.nth_range(last));
    let written = match p.current() {
        SyntaxKind::L_BRACE => Arg::Text("export { … }".into()),
        SyntaxKind::STAR => Arg::Text("export *".into()),
        _ => p.quote(range),
    };
    let args = [
        written,
        note(NoteId::ExportWhereDeclared),
        Arg::Text("export string title = \"Home\"".into()),
    ];
    p.error_at(Code::S156, range, args);
    if is_type_list {
        p.bump(); // `type`
    }
    parse_refused_exports(p);
    true
}

/// Whether an `async` stands at lookahead token `n`, before a `function` on its line.
pub(crate) fn is_async_before_function(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_is_contextual_kw(n, "async")
        && p.nth(n + 1) == SyntaxKind::KW_FUNCTION
        && !p.nth_break_before(n + 1)
}

/// Takes an `async` at the cursor before a `function` on its line.
pub(crate) fn refuse_async_before_function(p: &mut Parser<'_>) {
    if is_async_before_function(p, 0) {
        refuse_async(p, 2);
    }
}

/// Takes an `async` at the cursor straight after a `function`, where a return type or the name
/// goes. One that's the function's own name has its parameters after it.
pub(super) fn refuse_async_after_function(p: &mut Parser<'_>) {
    let goes_on = matches!(
        p.nth(1),
        SyntaxKind::NAME
            | SyntaxKind::KW_VOID
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE
    );
    if p.at_contextual_kw("async") && goes_on && !p.nth_break_before(1) {
        refuse_async(p, 1);
    }
}

/// Takes the `async` at the cursor, whose function's return type goes at lookahead token `head`.
fn refuse_async(p: &mut Parser<'_>, head: usize) {
    let example = function_at(p, head);
    let written = p.current_range();
    refuse_word(p, written, NoteId::TheFunctionWithoutIt, example);
}

/// Takes the `type` or the `typeof` at the cursor, after the `import` at `import` on its line: an
/// import of a type is any other. One that's the imported name itself has its `from` after it.
pub(super) fn refuse_type_after_import(p: &mut Parser<'_>, import: TextRange) {
    let names = match p.nth(1) {
        SyntaxKind::L_BRACE | SyntaxKind::STAR => true,
        SyntaxKind::NAME => !p.nth_is_contextual_kw(1, "from") || p.nth_is_contextual_kw(2, "from"),
        _ => false,
    };
    if !names || !at_type_word(p) || p.current_break_before() {
        return;
    }
    let example = format!("import {} from \"…\"", imported_at(p, 1));
    let written = import.cover(p.current_range());
    refuse_word(p, written, NoteId::ImportAlone, example);
}

/// Takes the `type` or the `typeof` at the cursor before a name in an import's braces. One that's
/// an imported name itself has an `as`, a `,` or the `}` after it.
pub(super) fn refuse_type_before_name(p: &mut Parser<'_>) {
    let named = p.nth(1) == SyntaxKind::NAME && !p.nth_is_contextual_kw(1, "as");
    if named && at_type_word(p) {
        let example = format!("{{ {} }}", p.nth_text(1));
        let written = p.current_range();
        refuse_word(p, written, NoteId::TheNameAlone, example);
    }
}

fn at_type_word(p: &mut Parser<'_>) -> bool {
    (p.at_contextual_kw("type") || p.at_contextual_kw("typeof")) && !p.nth_break_before(1)
}

/// What the import whose names start at lookahead token `n` imports, or an example where it's long.
fn imported_at(p: &mut Parser<'_>, n: usize) -> String {
    /// The most tokens a message writes out.
    const LONGEST: usize = 12;
    let end = match p.nth(n) {
        SyntaxKind::NAME => Some(n),
        SyntaxKind::STAR => (p.nth(n + 2) == SyntaxKind::NAME).then_some(n + 2),
        _ => (n + 1..n + LONGEST).find(|&end| p.nth(end) == SyntaxKind::R_BRACE),
    };
    match end {
        Some(end) if (n + 1..=end).all(|n| !p.nth_break_before(n)) => tokens(p, n, end).to_owned(),
        _ => "{ Todo }".to_owned(),
    }
}

/// Takes a word at the cursor before the type and the name of a parameter or a field, like the
/// `const` of `const string a` and the `readonly` of `readonly string a`.
pub(super) fn refuse_word_before_type(p: &mut Parser<'_>) {
    let word = p.current_text();
    if !p.at(SyntaxKind::NAME)
        || !word.starts_with(|c: char| c.is_ascii_lowercase())
        || p.nth_break_before(1)
    {
        return;
    }
    let declares = matches!(word, "const" | "let" | "var");
    let Some(example) = pair_at(p, 1, declares) else {
        return;
    };
    let written = p.current_range();
    if declares {
        refuse_word(p, written, NoteId::AType, example);
    } else {
        p.error_at(
            Code::S150,
            written,
            [p.quote(written), Arg::Text(example.into())],
        );
        bump_as_error(p);
    }
}

/// The type and the name at lookahead token `n`, in Laros's order. A name alone is one only after
/// a word that `declares`.
fn pair_at(p: &mut Parser<'_>, n: usize, declares: bool) -> Option<String> {
    if let Some(ty) = name_before_type_at(p, n) {
        let mut ty = type_at(p, ty).map_or_else(|| "string".to_owned(), |(_, ty)| ty);
        if p.nth(n + 1) == SyntaxKind::QUESTION {
            ty = allowing_null(&ty);
        }
        return Some(format!("{ty} {}", p.nth_text(n)));
    }
    if let Some(pair) = type_and_name_at(p, n) {
        return Some(pair);
    }
    let named = declares && p.nth(n) == SyntaxKind::NAME;
    named.then(|| format!("string {}", p.nth_text(n)))
}

/// The type and the name after it at lookahead token `n`, on one line, as Laros writes them.
fn type_and_name_at(p: &mut Parser<'_>, n: usize) -> Option<String> {
    let (name, ty) = type_at(p, n)?;
    let named = p.nth(name) == SyntaxKind::NAME && !p.nth_break_before(name);
    named.then(|| format!("{ty} {}", p.nth_text(name)))
}

/// Takes the word at the cursor, the last of what's `written`, with its error: what to write
/// `instead`, and an `example` of it.
fn refuse_word(p: &mut Parser<'_>, written: TextRange, instead: NoteId, example: String) {
    p.error_at(
        Code::S156,
        written,
        [p.quote(written), note(instead), Arg::Text(example.into())],
    );
    bump_as_error(p);
}

fn bump_as_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// The declaration at lookahead token `n`, up to its name, or an example where none stands there.
fn declaration_at(p: &mut Parser<'_>, n: usize) -> String {
    let n = n + usize::from(p.nth_is_contextual_kw(n, "async"));
    if p.nth(n) == SyntaxKind::KW_FUNCTION {
        return function_at(p, n + 1);
    }
    if dispatch::decl_word_at(p, n).is_some() && p.nth(n + 1) == SyntaxKind::NAME {
        return tokens(p, n, n + 1).to_owned();
    }
    type_and_name_at(p, n).unwrap_or_else(|| "string title = \"Home\"".to_owned())
}

/// `function void load()` for the function whose return type goes at lookahead token `n`, with its
/// own type and name where they stand there.
fn function_at(p: &mut Parser<'_>, n: usize) -> String {
    let n = n + usize::from(p.nth_is_contextual_kw(n, "async"));
    if p.nth_break_before(n) && dispatch::decl_word_at(p, n).is_some() {
        return "function void load()".to_owned(); // the declaration below
    }
    if p.nth(n) == SyntaxKind::KW_VOID && p.nth(n + 1) == SyntaxKind::NAME {
        return format!("function void {}()", p.nth_text(n + 1));
    }
    match type_and_name_at(p, n) {
        Some(head) => format!("function {head}()"),
        None if p.nth(n) == SyntaxKind::NAME => format!("function void {}()", p.nth_text(n)),
        None => "function void load()".to_owned(),
    }
}

/// The text from lookahead token `first` to token `last`.
pub(super) fn tokens<'a>(p: &mut Parser<'a>, first: usize, last: usize) -> &'a str {
    let from = p.nth_range(first).start();
    let to = p.nth_range(last).end();
    &p.text()[range_usize(usize::from(from), usize::from(to))]
}
