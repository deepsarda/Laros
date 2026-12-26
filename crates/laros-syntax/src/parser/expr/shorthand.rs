//! JavaScript's `{ id, title }`, where a name alone is a field and its value (`S201`). In Laros each field
//! has its name, a `:` and a value (Language specification → Expressions → Grammar).
//!
//! The names may stand on lines of their own, or have a `;` between them, as a record's fields do.

use laros_base::TextRange;
use laros_diagnostics::messages::S201;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::assign_ops::at_assign_op;

/// Whether a field stands at the cursor by its name alone.
pub(super) fn at_name_alone(p: &mut Parser<'_>) -> bool {
    name_alone_at(p, 0)
}

/// Whether a field stands at lookahead token `n` by its name alone: with a `,` or the `}` after it, or
/// with a `;` or a line's end and [another field](field_at) after that.
fn name_alone_at(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && match p.nth(n + 1) {
            SyntaxKind::COMMA | SyntaxKind::R_BRACE => true,
            SyntaxKind::SEMI => field_at(p, n + 2),
            _ => p.nth_break_before(n + 1) && field_at(p, n + 1),
        }
}

/// Whether a field starts at lookahead token `n`, or the braces end there. A name does with its `:`, the
/// `=` that some write for it, or nothing.
fn field_at(p: &mut Parser<'_>, n: usize) -> bool {
    match p.nth(n) {
        SyntaxKind::R_BRACE | SyntaxKind::STRING_OPEN => true,
        SyntaxKind::NAME => {
            matches!(
                p.nth(n + 1),
                SyntaxKind::COLON | SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE
            ) || p.nth_break_before(n + 1)
                || at_assign_op(p, n + 1)
        }
        _ => p.spread_at(n),
    }
}

/// Reports the `names` that stand alone in a record literal's braces, once for each line. The quick fix
/// writes the values of all that stand on it.
pub(super) fn report_names_in_a_record(p: &mut Parser<'_>, names: &[TextRange]) {
    let text = p.text();
    let on_one_line =
        |a: &TextRange, b: &TextRange| !text[TextRange::new(a.end(), b.start())].contains('\n');
    for names in names.chunk_by(on_one_line) {
        let name = p.quote(names[0]);
        let changes = names
            .iter()
            .map(|&name| (TextRange::empty(name.end()), format!(": {}", &text[name])));
        p.error_with_changes(S201::FieldWithoutAValue { name }, names[0], changes);
    }
}

/// Reports the `name` that stands alone in braces with no type before them. They may be meant for a record,
/// a map or named values, and in `@{{ price }}` for the inserted value.
pub(super) fn report_name_in_braces(p: &mut Parser<'_>, name: TextRange) {
    let before = p.text()[..usize::from(name.start())].trim_end();
    let around = before.strip_suffix('{').map(str::trim_end);
    let quoted = p.quote(name);
    if around.is_some_and(|around| around.ends_with("@{")) {
        p.error_at(S201::NameAloneInAnInsertion { name: quoted }, name);
    } else {
        p.error_at(S201::NameAloneInAMap { name: quoted }, name);
    }
}
