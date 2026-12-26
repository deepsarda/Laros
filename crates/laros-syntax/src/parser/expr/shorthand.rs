//! JavaScript's `{ id, title }`, where a name alone is a field and its value. In Laros each field has
//! its name, a `:` and a value (Language specification → Expressions → Grammar). However many names
//! stand alone in the braces, that's one mistake: one error where the first `:` is missing, which
//! writes all of the braces, `{ id: id, title: title }`.
//!
//! The names may stand on lines of their own, or have a `;` between them, as a record's fields do. Braces
//! with no type before them take only a `,`, and that's part of the one mistake too: the advice has it.

use laros_base::TextRange;
use laros_diagnostics::messages::S020;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::code_to_write::{LEFT_OUT, on_its_line};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::{Checkpoint, CompletedMarker, Parser, decls, quoted, token};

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

/// The fields or the entries of the braces being read, for the advice to write all of them out.
#[derive(Debug)]
pub(super) struct Shorthand {
    /// The first name alone, and the token found where its `:` goes.
    first_alone: Option<(TextRange, TextRange)>,
    fields: Vec<Written>,
    /// They're a record's, where a `;` or a line's end stands between two fields as a `,` does.
    of_record: bool,
}

/// A field as it stands in the braces.
#[derive(Debug, Clone, Copy)]
enum Written {
    /// By its name alone.
    Alone(TextRange),
    /// In full.
    Whole(TextRange),
    /// With a mistake of its own.
    Wrong,
}

impl Written {
    /// Whether a `;` stands straight after the field.
    fn has_semi(self, p: &Parser<'_>) -> bool {
        match self {
            Self::Alone(field) | Self::Whole(field) => {
                code_at(p, field.end().into()).kind == SyntaxKind::SEMI
            }
            Self::Wrong => false,
        }
    }
}

impl Shorthand {
    /// None yet: in a record literal's braces, or in ones with no type before them.
    pub(super) const fn new(of_record: bool) -> Self {
        Self {
            first_alone: None,
            fields: Vec::new(),
            of_record,
        }
    }

    /// Takes what stands between the field that began at `item` and the next one in braces with no type
    /// before them, where it's a `;` or a line's end and one of the two is a name alone, or another was
    /// before. Returns whether it did: the `,` missing there is part of the names' one mistake.
    pub(super) fn take_separator(&self, p: &mut Parser<'_>, item: Checkpoint) -> bool {
        let is_semi = p.at(SyntaxKind::SEMI);
        let next = usize::from(is_semi);
        let is_one = (is_semi || p.current_break_before())
            && p.clean_since(item)
            && !p.at(SyntaxKind::R_BRACE)
            && field_at(p, next)
            && (self.first_alone.is_some() || name_alone_at(p, next));
        if is_one && is_semi {
            let semi = p.start();
            p.bump();
            semi.complete(p, SyntaxKind::ERROR);
        }
        is_one
    }

    /// Reads the [name alone](at_name_alone) at the cursor, and gives back the field and its name.
    pub(super) fn read_name(
        &mut self,
        p: &mut Parser<'_>,
    ) -> Option<(CompletedMarker, CompletedMarker)> {
        self.fields.push(Written::Alone(p.current_range()));
        let field = p.start();
        let at = p.current_range();
        let name = p.node_of(decls::parse_name_ref);
        let field = field.complete(p, SyntaxKind::RECORD_FIELD);
        let found = p.current_range();
        self.first_alone.get_or_insert((at, found));
        name.map(|name| (field, name))
    }

    /// Adds the field read since `before`, which wasn't a name alone.
    pub(super) fn add(&mut self, p: &Parser<'_>, before: Checkpoint) {
        let field = p.span_since(before).filter(|_| p.clean_since(before));
        self.fields
            .push(field.map_or(Written::Wrong, Written::Whole));
    }

    /// Reports the names alone, if there are any, once the braces are read. In a map, a name alone is
    /// the text of its key: `{ "a-b": 1, id }` is `{ "a-b": 1, "id": id }`.
    pub(super) fn report(&self, p: &mut Parser<'_>, is_map: bool) {
        let Some((name, found)) = self.first_alone else {
            return;
        };
        let in_full = |field: &Written| match *field {
            Written::Alone(name) => {
                let name = &p.text()[name];
                let quote = if is_map { "\"" } else { "" };
                format!("{quote}{name}{quote}: {name}")
            }
            Written::Whole(field) => on_its_line(p, field).unwrap_or_else(|| LEFT_OUT.to_owned()),
            Written::Wrong => LEFT_OUT.to_owned(),
        };
        let mut fields = String::new();
        let mut separator = "";
        for field in &self.fields {
            fields.push_str(separator);
            fields.push_str(&in_full(field));
            // One that may stand there does.
            separator = if self.of_record && field.has_semi(p) {
                "; "
            } else {
                ", "
            };
        }
        let braces = format!("{{ {fields} }}");
        let message = S020::WithAdvice {
            expected: token(":"),
            found: quoted(p.quote(found)),
            fix: write_instead(&braces),
        };
        p.error_said_at(message, found, name);
    }
}
