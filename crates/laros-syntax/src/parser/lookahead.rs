//! Bounded parser lookahead and line-break statement termination rules
//! (Language specification → Markup → Modes → Where a tag can start; Compiler → 10. The front end →
//! The parser → Where a statement ends).

use crate::SyntaxKind;
use crate::parser::ahead::{code_at, is_tag_after_lt};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Nest, Parser, decls, expr, stmt};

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

    /// Whether a value at the cursor goes on over line breaks, since none can end anything there: in
    /// brackets, or before the `else` of an `if` that gives a value.
    pub(crate) fn goes_on_over_lines(&self) -> bool {
        self.in_list_or_parens() || self.in_value_before_else()
    }

    /// Whether the line at the cursor is one of its own, though the value above it still needs its
    /// `else`, so the `else` is missing. A `-` directly in the arms of a `match` starts the next arm
    /// (Language specification → Lexical structure → Statements and line breaks), and `(…) =>` is a
    /// lambda, which no value goes on with.
    fn at_own_line_before_else(&mut self) -> bool {
        match self.current() {
            SyntaxKind::MINUS => expr::directly_in_arms(self),
            SyntaxKind::L_PAREN => self.follows_parens(0, "=>"),
            _ => false,
        }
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
        // The line above lacks a value or a type, and this line isn't it.
        if self.at_own_line() {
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
        // Condition 4: no header is waiting for its body, and no `if` that gives a value for its
        // `else`.
        if header_waiting_for_body
            || (self.in_value_before_else() && !self.at_own_line_before_else())
        {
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
                | SyntaxKind::REFUSED_BIT_AND
                | SyntaxKind::REFUSED_BIT_XOR
        ) || expr::at_foreign_infix(self)
        {
            return false;
        }
        k != SyntaxKind::LT || self.at_tag_on_line_below()
    }

    /// Whether the `<` at the cursor starts its line and a tag. In brackets too it's then no
    /// less-than of the value above (Language specification → Lexical structure → Statements and
    /// line breaks, rule 2). Nor is one directly before `string` or another type's own word.
    pub(crate) fn at_tag_on_line_below(&mut self) -> bool {
        self.current_break_before()
            && (self.at_tag_start() || self.at_type_word_in_angles())
            && !expr::at_foreign_infix(self)
    }

    /// Whether a `<` stands at the cursor, directly before a word that is one of the language's own
    /// types.
    pub(crate) fn at_type_word_in_angles(&mut self) -> bool {
        self.at(SyntaxKind::LT)
            && matches!(
                self.nth(1),
                SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
            )
            && self.nth_is_contiguous_with_prev(1)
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
        // In brackets no line break ends anything, so the name may stand on the line below its type.
        if self.nth_break_before(after_ty) && !self.in_list_or_parens() {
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

    /// Whether the cursor, after a `.` or `?.`, stands at the item on the line below rather than at a
    /// member's name: `a.` above `number n = 1`. In brackets no statement starts, but the next field,
    /// entry or argument does.
    pub(crate) fn at_item_below_dot(&mut self) -> bool {
        self.at_named_item_below() || (!self.in_list_or_parens() && self.at_item_on_line_below())
    }

    /// Whether the next field of a record literal, entry of a map or argument of a call starts at the
    /// cursor and its line, by its name or its key and the `:` after it: `d: 1` below `c: a +`. No value
    /// has a `:` after it, so the line above lacks its own (Compiler → 10. The front end → The parser →
    /// Recovery, rule 3). In a key, the `:` is that key's.
    pub(crate) fn at_named_item_below(&mut self) -> bool {
        let takes_names = matches!(
            self.innermost_bracket(),
            Some(Nest::Fields | Nest::Map | Nest::Paren)
        );
        if !takes_names || !self.current_break_before() || self.in_map_key() {
            return false;
        }
        let found = self.at_own_line() || self.key_ends_on_line();
        if found {
            self.note_own_line();
        }
        found
    }

    /// Whether what stands at the cursor has a `:` after it on its line, in no bracket of its own and
    /// before the next `,` or `;`. A key may be any value, so all of it is read, but no further than
    /// its line: text is read once however many lines lack a value.
    ///
    /// The `:` of JavaScript's `c ? a : b` is its own, and so is the first of `Color::Red`.
    fn key_ends_on_line(&mut self) -> bool {
        let start = self.current_token_start();
        let mut at = start;
        let mut before = SyntaxKind::COMMA;
        let mut closes = Vec::new();
        let mut questions = 0_usize;
        loop {
            let token = code_at(self, at);
            if token.break_before && at != start {
                return false;
            }
            match token.kind {
                SyntaxKind::EOF | SyntaxKind::STRING_OPEN => return false,
                // Markup is no key, and what it holds isn't code.
                SyntaxKind::LT
                    if before != SyntaxKind::NAME && is_tag_after_lt(self, token.end) =>
                {
                    return false;
                }
                SyntaxKind::L_PAREN => closes.push(SyntaxKind::R_PAREN),
                SyntaxKind::L_BRACKET => closes.push(SyntaxKind::R_BRACKET),
                SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => closes.push(SyntaxKind::R_BRACE),
                SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                    if closes.pop() != Some(token.kind) {
                        return false;
                    }
                }
                SyntaxKind::COMMA | SyntaxKind::SEMI if closes.is_empty() => return false,
                SyntaxKind::QUESTION if closes.is_empty() => questions += 1,
                SyntaxKind::COLON if closes.is_empty() => {
                    let Some(waiting) = questions.checked_sub(1) else {
                        return at != start && !self.text()[token.end..].starts_with(':');
                    };
                    questions = waiting;
                }
                _ => {}
            }
            before = token.kind;
            at = token.end;
        }
    }

    /// Whether a declaration, or a statement that starts with a word of its own, starts at the
    /// cursor and its line. The line above lacks a name, and the first word here could be that name
    /// too: what follows it on its line tells, since no name has that after it (Compiler → 10. The
    /// front end → The parser → Recovery, rule 3).
    pub(crate) fn at_item_on_line_below(&mut self) -> bool {
        if !self.current_break_before() || self.nth_break_before(1) {
            return false;
        }
        let next = self.nth(1);
        match self.current() {
            SyntaxKind::NAME if expr::at_word_after_value(self, 1) => false,
            SyntaxKind::NAME => {
                let sets_or_calls = matches!(next, SyntaxKind::EQ | SyntaxKind::L_PAREN);
                (!sets_or_calls && decls::at_declaration(self))
                    || stmt::contextual_stmt_at(self).is_some()
                    || self.at_type_and_name()
            }
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
                self.at_type_and_name()
            }
            SyntaxKind::KW_IF
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_MATCH => next == SyntaxKind::L_PAREN && self.follows_parens(1, "{"),
            SyntaxKind::KW_IMPORT | SyntaxKind::KW_EXPORT if next == SyntaxKind::STAR => true,
            SyntaxKind::KW_IMPORT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_RETURN => {
                matches!(
                    next,
                    SyntaxKind::NAME
                        | SyntaxKind::KW_STRING
                        | SyntaxKind::KW_NUMBER
                        | SyntaxKind::KW_BOOLEAN
                        | SyntaxKind::KW_VOID
                        | SyntaxKind::KW_NEVER
                        | SyntaxKind::KW_EXPOSE
                        | SyntaxKind::KW_FUNCTION
                        | SyntaxKind::STRING_OPEN
                        | SyntaxKind::NUMBER
                        | SyntaxKind::L_BRACE
                ) && !expr::at_word_after_value(self, 1)
            }
            _ => false,
        }
    }

    /// Whether a type and a value's name stand at the cursor, on its line. Two lowercase words are
    /// only that with an `=` after them, since a type's name starts uppercase.
    fn at_type_and_name(&mut self) -> bool {
        let is_word =
            self.at(SyntaxKind::NAME) && self.current_text().starts_with(char::is_lowercase);
        // A name whose `.` ends its line is one of a chain over lines, `a.` above `b.` above `c`, and
        // no type. Reading on at each of those lines would take each one's time times the others'.
        let mut last = 0;
        while self.nth(last + 1) == SyntaxKind::DOT {
            if self.nth_break_before(last + 2) {
                return false;
            }
            last += 2;
        }
        // Another language's type, as in `int n = 1`, is one word too.
        let name = self.scan_type_lookahead(0).unwrap_or(1);
        self.nth(name) == SyntaxKind::NAME
            && !self.nth_break_before(name)
            && !expr::at_word_after_value(self, name)
            && (!is_word || self.nth(name + 1) == SyntaxKind::EQ)
    }

    /// Whether the `(` at lookahead token `n` closes on its line, with `what` right after it: a `{`
    /// after the header of an `if` or a loop, or a lambda's `=>`.
    fn follows_parens(&mut self, n: usize, what: &str) -> bool {
        let open = self.nth_range(n).start();
        self.closes_on_line(open.into()).is_some_and(|close| {
            let after = &self.text()[close + 1..];
            after.trim_start_matches([' ', '\t']).starts_with(what)
        })
    }

    /// Whether a keyword stands where a name goes, on the name's line: the name its writer
    /// meant, not the start of what follows.
    pub(crate) fn at_keyword_as_name(&mut self) -> bool {
        self.current().is_reserved_keyword() && !self.current_break_before()
    }
}
