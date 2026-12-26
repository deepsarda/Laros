//! The body of an `if`, an `else`, a `for` or a `while`, with its braces or without them.
//!
//! Every body stands in braces (Language specification → Statements → Grammar). One written
//! without its `{`, as other languages allow or by a slip, is one mistake however long it is, so
//! what stands there is still read as the body: an `else` after it goes on with its `if`, and the
//! names of a `for` are known in it.

use laros_base::TextRange;
use laros_diagnostics::{Code, Message, messages::S194};

use crate::SyntaxKind;
use crate::parser::cursor::ErrorId;
use crate::parser::lines::LineItems;
use crate::parser::markup;
use crate::parser::stmt::control::at_else;
use crate::parser::stmt::returns::{ReturnsAbove, at_refused_return};
use crate::parser::stmt::{Branch, StmtList, at_stmt_start, eat_then, parse_block_inner};
use crate::parser::{Checkpoint, HeaderEnd, Parser};

/// What a body belongs to, which the error about its missing braces names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BodyOf {
    If,
    Else,
    For,
    While,
    After,
    Every,
    EveryFrame,
}

impl BodyOf {
    /// What the error of such a body without its braces says.
    const fn needs_braces(self) -> S194::BracesAroundABlock<&'static str, &'static str> {
        let (word, example) = match self {
            Self::If => ("if", "if (count > 1) { log.info(\"many\") }"),
            Self::Else => ("else", "else { log.info(\"one\") }"),
            Self::For => (
                "for",
                "for (Todo todo of todos) { log.info(\"todo\", title: todo.title) }",
            ),
            Self::While => ("while", "while (count > 1) { count -= 1 }"),
            Self::After => ("after", "after(3s) { count = 0 }"),
            Self::Every => ("every", "every(5s) { count += 1 }"),
            Self::EveryFrame => ("everyFrame", "everyFrame (Duration step) { time += step }"),
        };
        S194::BracesAroundABlock { word, example }
    }
}

/// A statement whose bodies follow headers: `if … else if … else …`, a `for` or a `while`. Or an `if`
/// that is a value, for the branches that [Python's `:`](Self::parse_after_colon) starts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bodies {
    /// The statement's first word: its line's indentation is what a body's is measured against.
    word: TextRange,
    /// What each body holds.
    list: StmtList,
    /// An error said of a body, by its `then` or its `:`, what the others lack too.
    said: bool,
}

impl Bodies {
    /// The bodies of the statement whose first word is at the cursor.
    pub(crate) fn of_statement_here(p: &mut Parser<'_>, list: StmtList) -> Self {
        Self {
            word: p.current_range(),
            list,
            said: false,
        }
    }

    /// Reads the `then` of another language after a condition whose header ended as `header` says,
    /// and gives how the header ends with it: even one with no `)` ends there. The one error at the
    /// `then` stands for the braces too where none follow.
    pub(super) fn eat_then(&mut self, p: &mut Parser<'_>, header: HeaderEnd) -> HeaderEnd {
        let Some(then) = eat_then(p, Branch::Statement) else {
            return header;
        };
        then.report(p, Branch::Statement);
        self.said |= then.stands_for_braces();
        HeaderEnd::Closed
    }

    /// Reads the body `of` a statement after its header. After one that broke, a `{` missing is part of its
    /// one mistake ([`HeaderEnd::Broken`]), so nothing more of the statement is read, unless a `:`
    /// stands in its place, as in Python: the body follows it, and the `:` is a mistake of its own.
    pub(super) fn parse_after(&mut self, p: &mut Parser<'_>, header: HeaderEnd, of: BodyOf) {
        if header == HeaderEnd::Closed || p.at_colon_for_brace() || p.at(SyntaxKind::L_BRACE) {
            self.parse(p, of);
        }
    }

    /// Reads the branch of an `if` that is a value where Python's `:` stands before it and an error is
    /// told already: the one that `is_said` of its header, or of one above it. Returns whether one
    /// does. In a map's key the `:` is the key's.
    pub(crate) fn parse_after_colon(&mut self, p: &mut Parser<'_>, is_said: bool) -> bool {
        let is_pythons = (is_said || self.said) && p.at_colon_for_brace() && !p.in_map_key();
        if is_pythons {
            self.said = true;
            self.parse(p, BodyOf::If); // nothing is said of its braces
        }
        is_pythons
    }

    /// Reads the body at the cursor, `of` a statement.
    pub(super) fn parse(&mut self, p: &mut Parser<'_>, of: BodyOf) {
        if p.at(SyntaxKind::L_BRACE) {
            parse_block_inner(p, self.list);
            return;
        }
        if p.at(SyntaxKind::SEMI) && p.nth(1) == SyntaxKind::L_BRACE {
            p.bump_leftover_to_remove();
            parse_block_inner(p, self.list);
            return;
        }
        let mut error = None;
        if p.at_colon_for_brace() {
            if !self.said {
                p.error_here(of.needs_braces());
            }
            p.skip_colon_for_brace();
            self.said = true;
        } else if !self.said && !(at_refused_return(p, self.list) && self.starts_here(p)) {
            // The error of a `return` where none can stand writes the braces too.
            error = report_missing_braces(p, of.needs_braces());
        }
        if self.starts_here(p) {
            self.read_without_braces(p, error, |p| self.parse_stmts(p));
        }
    }

    /// Reads the body of the construct in page text whose last word is `word`, where no `{` stands at the
    /// cursor, with the error that `message` says. Only an element there is the body, and each one on a line
    /// below that's indented further: anything else is text.
    pub(crate) fn parse_in_page_text(p: &mut Parser<'_>, word: TextRange, message: Message) {
        let (list, said) = (StmtList::UiBody, false);
        let body = Self { word, list, said };
        let error = report_missing_braces(p, message);
        if p.at_tag_start() && body.starts_here(p) {
            body.read_without_braces(p, error, |p| {
                loop {
                    let stmt = p.start();
                    markup::parse_element(p);
                    stmt.complete(p, SyntaxKind::EXPR_STMT);
                    if !p.at_tag_start() || !p.at_deeper_line(word) {
                        break;
                    }
                }
            });
        }
    }

    /// Whether a body starts at the cursor with no `{`: on the header's line, or on a line below
    /// that's indented further.
    fn starts_here(&self, p: &mut Parser<'_>) -> bool {
        at_stmt_start(p) && (!p.current_break_before() || p.at_deeper_line(self.word))
    }

    /// Reads what `read` does as the body, and [its `}`](Parser::read_unopened). Where it has none and is the
    /// rest of its line, the quick fix of its `error` writes the braces.
    fn read_without_braces(
        &self,
        p: &mut Parser<'_>,
        error: Option<ErrorId>,
        read: impl FnOnce(&mut Parser<'_>),
    ) {
        let from = p.checkpoint();
        let is_on_line = !p.current_break_before();
        let block = p.start();
        let is_closed = p.read_unopened(read);
        block.complete_unless_empty(p, SyntaxKind::BLOCK);
        if let Some(error) = error
            && is_on_line
            && !is_closed
            && let Some(body) = rest_of_line(p, from)
        {
            let braces = [(body.start(), "{ "), (body.end(), " }")];
            let braces = braces.map(|(at, sign)| (TextRange::empty(at), sign.to_owned()));
            p.give_edit(error, braces);
        }
    }

    /// Reads the statements at the cursor, on its line and on those indented further than the statement.
    fn parse_stmts(&self, p: &mut Parser<'_>) {
        let mut lines = LineItems::default();
        let returns = ReturnsAbove::in_list(p, self.list);
        loop {
            let before = p.checkpoint();
            let item = lines.start(p);
            returns.read_stmt(p);
            lines.finish(p, item);
            // An `else` that no statement here took goes on with the one around them.
            let goes_on =
                p.consumed_since(before) && p.at_deeper_line(self.word) && at_stmt_start(p);
            if !goes_on || at_else(p) {
                break;
            }
        }
    }
}

/// Reports that the body which starts at the cursor lacks its braces, as `message` says.
fn report_missing_braces(p: &mut Parser<'_>, message: impl Into<Message>) -> Option<ErrorId> {
    if p.report_stray_close() {
        return None;
    }
    let (from, first) = (p.checkpoint(), p.current_range());
    p.error_missing_here(message);
    p.error_since(from, Code::S194, first)
}

/// What was read since `from`, if it stands on one line, and is the last thing in it or in the braces around.
fn rest_of_line(p: &mut Parser<'_>, from: Checkpoint) -> Option<TextRange> {
    let read = p.span_since(from)?;
    let line = if p.current_break_before() || p.at(SyntaxKind::EOF) {
        read
    } else if p.at(SyntaxKind::R_BRACE) {
        p.nest.last()?.at.cover(read)
    } else {
        return None;
    };
    (!p.text()[line].contains('\n')).then_some(read)
}
