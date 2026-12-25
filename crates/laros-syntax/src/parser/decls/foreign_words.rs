//! The words TypeScript writes where Laros has none: `export default` before what's declared, an
//! `async` after the `function`, and `type` before what's imported.
//! Each is one error, in an error node, and what follows it is read as ever. The ones before a
//! declaration, like `private`, are in [`words_before`](super::words_before).

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::decls::dispatch;
use crate::parser::decls::imports::parse_refused_exports;
use crate::parser::decls::script_function::header_after_name;
use crate::parser::decls::strings::at_string;
use crate::parser::decls::two_imports::two_imports_at;
use crate::parser::decls::words_before::words_before_any;
use crate::parser::foreign::{Form, report_word, report_word_as, type_at};
use crate::parser::sharing::{report_needless_export, takes_export};
use crate::parser::stmt::ends_line;
use crate::parser::type_scan::TypeNames;

/// Takes a `default` at the cursor, after the `export` at `export` on its line, and returns
/// whether one stood there. A `.` after it makes it a package's name, whose type a constant has.
pub(super) fn refuse_default(p: &mut Parser<'_>, export: TextRange) -> bool {
    if !p.at_contextual_kw("default") || p.current_break_before() || p.nth(1) == SyntaxKind::DOT {
        return false;
    }
    let written = export.cover(p.current_range());
    let named = is_name_alone(p, 1);
    if named && !takes_export(p) {
        let quoted = p.quote(written);
        report_needless_export(p, written, quoted);
        bump_as_error(p);
    } else if named {
        refuse_word(p, written, NoteId::ExportWhereDeclared, exported_example());
    } else {
        let example = declaration_at(p, 1);
        // What a file of markup holds is never exported.
        if takes_export(p) && !declares_markup_at(p, 1) {
            let example = format!("export {example}");
            refuse_word(p, written, NoteId::ExportAlone, example);
        } else {
            refuse_word(p, written, NoteId::TheDeclarationWithoutIt, example);
        }
    }
    p.note_refused_words();
    true
}

/// Skips the name of what's declared elsewhere, at the cursor after an `export default`, and returns
/// whether one stood there alone, as in `export default Card`.
pub(super) fn skip_name_alone(p: &mut Parser<'_>) -> bool {
    let is_alone = is_name_alone(p, 0);
    if is_alone {
        bump_as_error(p);
    }
    is_alone
}

/// Whether lookahead token `n` is such a name. It may be a word of Laros's too: `export default
/// config` starts a block only where its `{` follows.
fn is_name_alone(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && ends_line(p, n + 1)
        && !(p.nth(n + 1) == SyntaxKind::L_BRACE && dispatch::is_declaration_word(p.nth_text(n)))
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
    if takes_export(p) {
        report_word_as(
            p,
            range,
            written,
            NoteId::ExportWhereDeclared,
            exported_example(),
        );
    } else {
        report_needless_export(p, range, written);
    }
    if is_type_list {
        p.bump(); // `type`
    }
    parse_refused_exports(p);
    true
}

/// Whether the error for a word before the function at the cursor writes out how the function
/// starts: one like `async` or `private`, or an `export default`.
pub(super) fn is_start_written(p: &Parser<'_>) -> bool {
    p.after_refused_words()
}

/// Takes an `async` at the cursor straight after a `function`, where a return type or the name
/// goes, and returns whether one stood there. One that's the function's own name has its parameters
/// after it.
pub(super) fn refuse_async_after_function(p: &mut Parser<'_>) -> bool {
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
    let refused = p.at_contextual_kw("async") && goes_on && !p.nth_break_before(1);
    if refused {
        let example = function_at(p, 1);
        let written = p.current_range();
        refuse_word(p, written, NoteId::TheFunctionWithoutIt, example);
    }
    refused
}

/// Takes the `type` or the `typeof` at the cursor, after the `import` at `import` on its line: an
/// import of a type is any other. One that's the imported name itself has its `from` after it.
pub(super) fn refuse_type_after_import(p: &mut Parser<'_>, import: TextRange) {
    let names = match p.nth(1) {
        _ if two_imports_at(p, 1) => false, // the one error leaves out the word too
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

/// Whether a `type` or a `typeof` stands at the cursor, with what it's about on its line.
pub(super) fn at_type_word(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME) && is_type_word(p.current_text()) && !p.nth_break_before(1)
}

/// Whether `word` says, before what an import names, that it's a type.
pub(super) fn is_type_word(word: &str) -> bool {
    matches!(word, "type" | "typeof")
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

/// The type and the name after it at lookahead token `n`, on one line, as Laros writes them.
pub(super) fn type_and_name_at(p: &mut Parser<'_>, n: usize) -> Option<String> {
    let ty = type_at(p, n, TypeNames::Foreign).filter(|ty| ty.form != Form::Void)?;
    let named = p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end);
    named.then(|| {
        format!(
            "{} {}",
            ty.in_laros_leaving_any_out(p).text,
            p.nth_text(ty.end)
        )
    })
}

/// Takes the word at the cursor, the last of what's `written`, with its error: what to write
/// `instead`, and an `example` of it.
fn refuse_word(p: &mut Parser<'_>, written: TextRange, instead: NoteId, example: String) {
    report_word(p, written, instead, example);
    bump_as_error(p);
}

fn bump_as_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// A declaration with an `export`, in a file that takes one.
fn exported_example() -> String {
    "export function void load()".to_owned()
}

/// Whether the declaration at lookahead token `n` is one that a file of markup holds.
fn declares_markup_at(p: &mut Parser<'_>, n: usize) -> bool {
    let n = n + words_before_any(p, n);
    dispatch::decl_word_at(p, n).is_some()
        && matches!(p.nth_text(n), "component" | "page" | "layout" | "store")
}

/// The declaration at lookahead token `n`, up to its name and with its `export` where the file takes
/// one, or an example where none stands there.
pub(super) fn declaration_at(p: &mut Parser<'_>, n: usize) -> String {
    if !matches!(p.nth(n), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE) {
        return declaration_after_export(p, n);
    }
    let default = p.nth_is_contextual_kw(n + 1, "default");
    let declaration = declaration_after_export(p, n + 1 + usize::from(default));
    if p.nth(n) == SyntaxKind::KW_EXPORT && !takes_export(p) {
        return declaration;
    }
    format!("{} {declaration}", p.nth_text(n))
}

/// [`declaration_at`] lookahead token `n`, where no `export` stands before it any more.
fn declaration_after_export(p: &mut Parser<'_>, n: usize) -> String {
    let n = n + words_before_any(p, n);
    if p.nth(n) == SyntaxKind::KW_FUNCTION {
        return function_at(p, n + 1);
    }
    if let Some(declares) = dispatch::decl_word_at(p, n) {
        let word = p.nth_text(n);
        if matches!(word, "cookie" | "metric")
            && let Some(named) = type_and_name_at(p, n + 1)
        {
            return format!("{word} {named}");
        }
        match p.nth(n + 1) {
            SyntaxKind::NAME => return tokens(p, n, n + 1).to_owned(),
            SyntaxKind::STRING_OPEN => return format!("{word} \"…\" {{ … }}"),
            // Its name is missing, which has its own error.
            _ if declares.takes_name_then_more() => return format!("{word} Name"),
            SyntaxKind::L_BRACE => return format!("{word} {{ … }}"),
            _ => {}
        }
    }
    if p.nth_is_contextual_kw(n, "class") {
        return "record … { … }".to_owned(); // one with no name
    }
    type_and_name_at(p, n).unwrap_or_else(|| "string title = \"Home\"".to_owned())
}

/// `function void load()` for the function whose return type goes at lookahead token `n`, with its
/// own type and name where they stand there. With no type before its name, it's written as in
/// TypeScript, and what stands after the name says the rest.
fn function_at(p: &mut Parser<'_>, n: usize) -> String {
    let n = n + usize::from(p.nth_is_contextual_kw(n, "async"));
    if p.nth_break_before(n) {
        return "function void load()".to_owned(); // the line below may be another declaration
    }
    if p.nth(n) == SyntaxKind::KW_VOID && p.nth(n + 1) == SyntaxKind::NAME {
        return format!("function void {}()", p.nth_text(n + 1));
    }
    match type_and_name_at(p, n) {
        Some(head) => format!("function {head}()"),
        None if p.nth(n) == SyntaxKind::NAME => {
            let name = p.nth_range(n);
            header_after_name(p, name)
        }
        None => "function void load()".to_owned(),
    }
}

/// The text from lookahead token `first` to token `last`.
pub(super) fn tokens<'a>(p: &mut Parser<'a>, first: usize, last: usize) -> &'a str {
    let from = p.nth_range(first).start();
    let to = p.nth_range(last).end();
    &p.text()[range_usize(usize::from(from), usize::from(to))]
}
