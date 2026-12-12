//! Bounded parser lookahead and line-break statement termination rules
//! (`docs/design.md:10780-10783, 28444-28484`).

use crate::SyntaxKind;
use crate::parser::{BracketKind, MAX_NESTING_DEPTH, Parser};

impl Parser<'_> {
    /// Evaluates the four statement-termination rules from `docs/design.md:28444-28461`.
    pub(crate) fn statement_ends_at_line_break(&mut self, header_waiting_for_body: bool) -> bool {
        if !self.current_break_before() {
            return false;
        }
        // Condition 1: last consumed token can end a statement.
        if !self.last_token_can_end_stmt {
            return false;
        }
        // Condition 3: innermost open bracket isn't `(`, `[`, or map `{`.
        if matches!(
            self.bracket_stack.last(),
            Some(BracketKind::Paren | BracketKind::Bracket | BracketKind::MapBrace)
        ) {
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

    /// Bounded lookahead checking `docs/design.md:10780-10783` (rule 3):
    /// In an expression after a name, `<` opens type arguments iff `< TypeList > (` holds.
    pub(crate) fn is_expr_type_args_call(&mut self) -> bool {
        if !self.at(SyntaxKind::LT) {
            return false;
        }
        let Some(after_gt) = self.scan_type_args_lookahead(0) else {
            return false;
        };
        self.nth(after_gt) == SyntaxKind::L_PAREN
    }

    /// Scans `< TypeArg (, TypeArg)* >` starting at lookahead index `i`.
    /// Returns the index immediately after the matching `>`, or `None`.
    pub(crate) fn scan_type_args_lookahead(&mut self, i: usize) -> Option<usize> {
        self.scan_type_args_lookahead_depth(i, 0)
    }

    fn scan_type_args_lookahead_depth(&mut self, mut i: usize, depth: usize) -> Option<usize> {
        if depth > MAX_NESTING_DEPTH || self.nth(i) != SyntaxKind::LT {
            return None;
        }
        laros_base::maybe_grow(|| {
            i += 1;
            let mut count = 0usize;
            loop {
                if self.nth(i) == SyntaxKind::KW_VOID {
                    i += 1;
                } else {
                    i = self.scan_type_lookahead_depth(i, depth + 1)?;
                }
                count += 1;
                if self.nth(i) == SyntaxKind::COMMA {
                    i += 1;
                    if self.nth(i) == SyntaxKind::GT {
                        return Some(i + 1);
                    }
                } else if self.nth(i) == SyntaxKind::GT {
                    return if count > 0 { Some(i + 1) } else { None };
                } else {
                    return None;
                }
            }
        })
    }

    /// Scans a syntactic `Type` starting at lookahead index `i` without emitting events.
    /// Never crosses mode switches.
    pub(crate) fn scan_type_lookahead(&mut self, i: usize) -> Option<usize> {
        self.scan_type_lookahead_depth(i, 0)
    }

    fn scan_type_lookahead_depth(&mut self, mut i: usize, depth: usize) -> Option<usize> {
        if depth > MAX_NESTING_DEPTH {
            return None;
        }
        laros_base::maybe_grow(|| {
            match self.nth(i) {
                SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
                | SyntaxKind::KW_NEVER
                | SyntaxKind::KW_SELF_TYPE => {
                    i += 1;
                }
                SyntaxKind::NAME => {
                    // `{ ident "." } type_identifier [ TypeArgs ]`
                    // Walk dotted prefixes while followed by `.` + `NAME`.
                    while self.nth(i) == SyntaxKind::NAME
                        && self.nth(i + 1) == SyntaxKind::DOT
                        && self.nth(i + 2) == SyntaxKind::NAME
                    {
                        i += 2;
                    }
                    let final_name = self.nth_text(i);
                    let is_upper = final_name
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_uppercase);
                    if !is_upper {
                        return None;
                    }
                    i += 1;
                    if self.nth(i) == SyntaxKind::LT {
                        i = self.scan_type_args_lookahead_depth(i, depth + 1)?;
                    }
                }
                SyntaxKind::L_PAREN => {
                    // Function type `(T, U) => R` or parenthesised type `(T)`.
                    i += 1;
                    if self.nth(i) == SyntaxKind::R_PAREN {
                        i += 1;
                        if self.nth(i) != SyntaxKind::FAT_ARROW {
                            return None;
                        }
                        i += 1;
                        if self.nth(i) == SyntaxKind::KW_VOID {
                            i += 1;
                        } else {
                            i = self.scan_type_lookahead_depth(i, depth + 1)?;
                        }
                    } else {
                        i = self.scan_type_lookahead_depth(i, depth + 1)?;
                        let mut multiple = false;
                        while self.nth(i) == SyntaxKind::COMMA {
                            multiple = true;
                            i += 1;
                            if self.nth(i) == SyntaxKind::R_PAREN {
                                break;
                            }
                            i = self.scan_type_lookahead_depth(i, depth + 1)?;
                        }
                        if self.nth(i) != SyntaxKind::R_PAREN {
                            return None;
                        }
                        i += 1;
                        if self.nth(i) == SyntaxKind::FAT_ARROW {
                            i += 1;
                            if self.nth(i) == SyntaxKind::KW_VOID {
                                i += 1;
                            } else {
                                i = self.scan_type_lookahead_depth(i, depth + 1)?;
                            }
                        } else if multiple {
                            return None;
                        }
                    }
                }
                _ => return None,
            }

            if self.nth(i) == SyntaxKind::QUESTION {
                i += 1;
            }
            Some(i)
        })
    }

    /// Lookahead: `Type lowercase_name` at index 0 on the same line (starts a `ValueDecl` or `TypedPat`).
    pub(crate) fn is_type_then_value_ident(&mut self) -> bool {
        let Some(after_ty) = self.scan_type_lookahead(0) else {
            return false;
        };
        if self.nth(after_ty) != SyntaxKind::NAME || self.nth_break_before(after_ty) {
            return false;
        }
        let text = self.nth_text(after_ty);
        text.as_bytes()
            .first()
            .is_some_and(|&b| b.is_ascii_lowercase() || b == b'_')
    }

    /// Lookahead: `(` starts a lambda iff `() =>` or `( Type lowercase_name (, | ))`.
    pub(crate) fn is_lambda_start(&mut self) -> bool {
        if !self.at(SyntaxKind::L_PAREN) {
            return false;
        }
        if self.nth(1) == SyntaxKind::R_PAREN {
            return self.nth(2) == SyntaxKind::FAT_ARROW;
        }
        let Some(after_ty) = self.scan_type_lookahead(1) else {
            return false;
        };
        if self.nth(after_ty) != SyntaxKind::NAME {
            return false;
        }
        let name = self.nth_text(after_ty);
        let is_lower = name
            .as_bytes()
            .first()
            .is_some_and(|&b| b.is_ascii_lowercase() || b == b'_');
        is_lower
            && matches!(
                self.nth(after_ty + 1),
                SyntaxKind::COMMA | SyntaxKind::R_PAREN
            )
    }
}
