//! What only TypeScript writes in a type's place or before one: a value, a name with its `:`.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::type_scan::TypeNames;

impl Parser<'_> {
    /// The index after the value at `i` that TypeScript joins with a type as if it were one:
    /// `null`, `undefined`, `"draft"` or `1`, with a `|` before it or after it, or `alone`.
    pub(super) fn past_joined_value(&mut self, i: usize, alone: bool) -> Option<usize> {
        let after = match self.nth(i) {
            SyntaxKind::KW_NULL | SyntaxKind::NUMBER => i + 1,
            SyntaxKind::NAME if self.nth_text(i) == "undefined" => i + 1,
            SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING => {
                let start = self.nth_offset(i);
                let string = code_at(self, start);
                let is_closed = string.kind == SyntaxKind::STRING_CLOSE;
                if !is_closed || self.text()[string.start..string.end].contains("${") {
                    return None;
                }
                // Read as code, its text may take more than the string.
                let after = self.nth_at_offset(string.end);
                let last_end = usize::from(self.nth_range(after - 1).end());
                if last_end > string.end {
                    return None;
                }
                after
            }
            _ => return None,
        };
        let is_joined = alone
            || self.nth(after) == SyntaxKind::PIPE
            || (i > 0 && self.nth(i - 1) == SyntaxKind::PIPE);
        is_joined.then_some(after)
    }

    /// The index after the `name:` or `name?:` that TypeScript writes at `i` before the type of a
    /// function's parameter, and whether one stands there.
    pub(super) fn past_label(&mut self, i: usize, names: TypeNames) -> (usize, bool) {
        if !names.with_typescript() || self.nth(i) != SyntaxKind::NAME {
            return (i, false);
        }
        let colon = i + 1 + usize::from(self.nth(i + 1) == SyntaxKind::QUESTION);
        if self.nth(colon) == SyntaxKind::COLON {
            (colon + 1, true)
        } else {
            (i, false)
        }
    }

    /// The index after the `name:` of a field of TypeScript's `{ name: Type }`, at `i`.
    pub(super) fn past_field_name(&mut self, i: usize) -> Option<usize> {
        let is_readonly =
            self.nth_is_contextual_kw(i, "readonly") && self.nth(i + 1) == SyntaxKind::NAME;
        let (ty, named) = self.past_label(i + usize::from(is_readonly), TypeNames::Foreign);
        named.then_some(ty)
    }

    /// The index after the `[key:` that may stand at `i`, for every key of a `{ [key: string]: Type }`.
    pub(super) fn past_name_of_key(&mut self, i: usize) -> Option<usize> {
        let open = i + usize::from(self.nth_is_contextual_kw(i, "readonly"));
        let is_key = self.nth(open) == SyntaxKind::L_BRACKET
            && self.nth(open + 1) == SyntaxKind::NAME
            && self.nth(open + 2) == SyntaxKind::COLON;
        is_key.then_some(open + 3)
    }
}
