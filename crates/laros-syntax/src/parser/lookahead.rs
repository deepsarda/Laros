//! Bounded parser lookahead and line-break statement termination rules
//! (Language specification → Markup → Modes → Where a tag can start; Compiler → 10. The front end →
//! The parser → Where a statement ends).

use crate::SyntaxKind;
use crate::parser::type_scan::TypeNames;
use crate::parser::{Nest, Parser};

impl Parser<'_> {
    /// Whether the innermost bracket open at the cursor is a `(`, a `[` or the `{` of a map, where a
    /// line break ends nothing (Language specification → Lexical structure → Statements and line
    /// breaks, rule 3).
    pub(crate) fn in_list_or_parens(&self) -> bool {
        matches!(
            self.innermost_bracket(),
            Some(Nest::Paren | Nest::Header | Nest::Bracket | Nest::Map)
        )
    }

    /// Evaluates the four statement-termination rules from Compiler → 10. The front end → The
    /// parser → Where a statement ends.
    pub(crate) fn statement_ends_at_line_break(&mut self, header_waiting_for_body: bool) -> bool {
        if !self.current_break_before() {
            return false;
        }
        // A header without its parentheses ends with its line: the lexer's or the parser's
        // one error quoted that line.
        if self.in_bare_header() {
            return true;
        }
        // Condition 1: last consumed token can end a statement.
        if !self.last_token_can_end_stmt {
            return false;
        }
        // Condition 3: innermost open bracket isn't `(`, `[`, or map `{`.
        if self.in_list_or_parens() {
            return false;
        }
        // Condition 4: no header is waiting for its body.
        if header_waiting_for_body {
            return false;
        }
        // Condition 2: next token isn't one that only continues a statement.
        let k = self.current();
        if matches!(
            k,
            SyntaxKind::DOT
                | SyntaxKind::QUESTION_DOT
                | SyntaxKind::PLUS
                | SyntaxKind::STAR
                | SyntaxKind::SLASH
                | SyntaxKind::PERCENT
                | SyntaxKind::EQ_EQ
                | SyntaxKind::BANG_EQ
                | SyntaxKind::LT_EQ
                | SyntaxKind::GT
                | SyntaxKind::AMP_AMP
                | SyntaxKind::PIPE_PIPE
                | SyntaxKind::QUESTION_QUESTION
                | SyntaxKind::EQ
                | SyntaxKind::PLUS_EQ
                | SyntaxKind::MINUS_EQ
                | SyntaxKind::STAR_EQ
                | SyntaxKind::SLASH_EQ
                | SyntaxKind::PERCENT_EQ
                | SyntaxKind::REFUSED_ASSIGN
                | SyntaxKind::FAT_ARROW
                | SyntaxKind::PIPE
                | SyntaxKind::KW_IS
                | SyntaxKind::KW_ELSE
                | SyntaxKind::REFUSED_EQ_EQ_EQ
                | SyntaxKind::REFUSED_BANG_EQ_EQ
                | SyntaxKind::REFUSED_STAR_STAR
        ) {
            return false;
        }
        // `<` directly followed by a name starts a tag, not a comparison; otherwise `<` continues!
        if k == SyntaxKind::LT {
            let next_is_tag_name =
                self.nth(1) == SyntaxKind::NAME && self.nth_is_contiguous_with_prev(1);
            if !next_is_tag_name {
                return false;
            }
        }
        true
    }

    /// Bounded lookahead checking Language specification → Markup → Modes → Where a tag can start
    /// (rule 3): In an expression after a name, `<` opens type arguments iff `< TypeList > (`
    /// holds. In `f<>()` the types are what's missing, and in `f<int>()` they're another
    /// language's.
    pub(crate) fn is_expr_type_args_call(&mut self) -> bool {
        if !self.at(SyntaxKind::LT) {
            return false;
        }
        if self.nth(1) == SyntaxKind::GT {
            return self.nth(2) == SyntaxKind::L_PAREN;
        }
        if let Some(after_gt) = self.scan_type_args_lookahead(0, TypeNames::Laros) {
            return self.nth(after_gt) == SyntaxKind::L_PAREN;
        }
        self.is_call_with_foreign_types()
    }

    /// Whether the `<` at the cursor opens type arguments written as in another language,
    /// `parse<int>(` or `parse<string[]>(`. By rule 3 it's less-than, so this takes only what's
    /// never right as that: one type, since `a<int>(b)` would compare a comparison, or a list with
    /// more in it than names. `both(a<int, int>(b))` may be two comparisons of a value called `int`.
    /// The `<` touches a name before it and the `>` the `(`, as no less-than of the formatter's does.
    fn is_call_with_foreign_types(&mut self) -> bool {
        let before = usize::from(self.current_range().start());
        let is_in_name = |c: char| c.is_alphanumeric() || c == '_';
        if !self.text()[..before].ends_with(is_in_name) {
            return false;
        }
        let Some(after_gt) = self.scan_type_args_lookahead(0, TypeNames::Foreign) else {
            return false;
        };
        self.nth(after_gt) == SyntaxKind::L_PAREN
            && self.nth_is_contiguous_with_prev(after_gt)
            && !self.is_list_of_names(1, after_gt - 1)
    }

    /// Whether lookahead tokens `from` to `end` are several names with a `,` between them.
    fn is_list_of_names(&mut self, from: usize, end: usize) -> bool {
        let mut several = false;
        for n in from..end {
            match self.nth(n) {
                SyntaxKind::COMMA => several = true,
                SyntaxKind::NAME | SyntaxKind::DOT => {}
                _ => return false,
            }
        }
        several
    }

    /// Lookahead: `Type lowercase_name` at index 0 on the same line (starts a `ValueDecl` or
    /// `TypedPat`). A keyword in the name's place, with `=` after it on the line, is a value
    /// declaration named with a keyword (`number if = 1`), which its name's error reports.
    pub(crate) fn is_type_then_value_ident(&mut self) -> bool {
        let Some(after_ty) = self.scan_type_lookahead(0) else {
            return false;
        };
        if self.nth_break_before(after_ty) {
            return false;
        }
        if self.nth(after_ty).is_reserved_keyword() {
            return self.nth(after_ty + 1) == SyntaxKind::EQ
                && !self.nth_break_before(after_ty + 1);
        }
        if self.nth(after_ty) != SyntaxKind::NAME {
            return false;
        }
        let text = self.nth_text(after_ty);
        text.as_bytes()
            .first()
            .is_some_and(|&b| b.is_ascii_lowercase() || b == b'_')
    }

    /// Whether a keyword stands where a name goes, on the name's line: the name its writer
    /// meant, not the start of what follows.
    pub(crate) fn at_keyword_as_name(&mut self) -> bool {
        self.current().is_reserved_keyword() && !self.current_break_before()
    }
}
