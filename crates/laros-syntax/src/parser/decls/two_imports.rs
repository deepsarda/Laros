//! Two of JavaScript's imports in one, `import dayjs, { isDayjs } from "dayjs"` and
//! `import dayjs, * as all from "dayjs"`, where Laros has an import for each (Language specification
//! → Modules → Imports, rule 2).
//!
//! It's one error over the names. They're read as those of any import are, so each is declared.

use laros_base::TextRange;
use laros_diagnostics::messages::S181;
use laros_diagnostics::words::{self, Place};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::decls::imports::{parse_default_import, parse_import_list, parse_whole_module};
use crate::parser::decls::words_before::take_words;

/// Whether what two imports name starts at the cursor: a name, and after a `,` a list in braces or a
/// `* as name`.
pub(super) fn at_two_imports(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::COMMA
        && matches!(p.nth(2), SyntaxKind::L_BRACE | SyntaxKind::STAR)
}

/// Reads what the two imports at the cursor name, up to their `from`, with their one error. Returns
/// whether that `from` ended a list left open.
pub(super) fn parse_two_imports(p: &mut Parser<'_>) -> bool {
    let first = p.current_range();
    let second = p.nth_range(2);
    parse_default_import(p);
    take_words(p, 1); // the `,`
    let left_open = if p.at(SyntaxKind::L_BRACE) {
        parse_import_list(p)
    } else {
        // In a list too: an import has one name of its own, or a list of them.
        let list = p.start();
        parse_whole_module(p);
        list.complete(p, SyntaxKind::IMPORT_LIST);
        false
    };
    report(p, first, second);
    left_open
}

/// Reports the two imports whose names stand before the cursor, from the one at `first` on. The quick fix writes
/// both, where nothing but a `,` stands between that and the `second`.
///
/// From a file of one's own, the first name only lacks its braces, and nobody needs `react`. The import has
/// an error for that, so this one is no longer than it, or it would be the one shown.
fn report(p: &mut Parser<'_>, first: TextRange, second: TextRange) {
    let names = first.cover(p.last_token_range().unwrap_or(second));
    let Some(path) = path_ahead(p) else {
        p.error_at(S181 {}, names);
        return;
    };
    let inside = p.text()[path].trim_matches(['"', '\'']);
    let between = &p.text()[TextRange::new(first.end(), second.start())];
    if inside.starts_with(['.', '~']) {
        p.error_of_word("import X from", Place::Import, first);
    } else if words::row(inside, Place::Package).is_some() {
        p.error_at(S181 {}, path);
    } else if between.trim() == "," {
        let is_crlf = p.text().contains("\r\n");
        let line_break = if is_crlf { "\r\n" } else { "\n" };
        let first = &p.text()[first];
        let second = &p.text()[TextRange::new(second.start(), names.end())];
        let both = format!("{first} from \"{inside}\"{line_break}import {second}");
        p.error_with_fix(S181 {}, names, both);
    } else {
        p.error_at(S181 {}, names);
    }
}

/// The path after the `from` at the cursor.
fn path_ahead(p: &mut Parser<'_>) -> Option<TextRange> {
    let from = p.current_range();
    let path = code_at(p, from.end().into());
    let is_path = matches!(path.kind, SyntaxKind::STRING_CLOSE | SyntaxKind::BAD_STRING);
    (p.at_contextual_kw("from") && is_path).then(|| range_usize(path.start, path.end))
}
