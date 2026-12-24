//! Skipping a whole construct as one unit, with a loop over the tokens and an explicit
//! stack of lexer modes, never by recursing (Compiler → 10. The front end → The parser → Recovery).
//!
//! The skipper reads each part of the construct in the mode the lexer needs there: a
//! string's contents as a string, an element's content as markup, a style block as CSS.
//! So recovery never lexes a string's contents as code (where `//` would read as a
//! comment and `'` as a quote), and an over-deep construct ends at its true matching
//! close, wherever that is.

use std::collections::BTreeMap;

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::{Mode, range_usize};
use crate::parser::ahead::is_left_open;
use crate::parser::markup::{ElseWord, QuotedValue, ValuePart, else_after_block};
use crate::parser::{OuterEnd, Parser, stmt};

mod markup;

/// One construct open inside the skipped region.
#[derive(Debug)]
enum Frame {
    /// Code inside brackets, ending at `close`.
    Code { close: SyntaxKind },
    /// The code of a one-line hole, a string's `${ }` or the `@{ }` of a quoted attribute
    /// value, ending at its `}` or with its line.
    Hole,
    /// The code of JSX's `{ }` in a tag, ending at its `}` or at a line break directly in it
    /// ([`Parser::finish_jsx_line`]): brackets inside, like a handler's body, may span lines.
    JsxBraces,
    /// What follows `@for`, `@match` or `@catch` in content: code up to and including its block.
    Control,
    /// What follows `@if` in content, or the `if` of an `else if`: code up to and including its
    /// block, and then, with `after_block`, the `else` that may continue it.
    If { after_block: bool },
    /// An `else` that continues an `@if`, or one more after the last, or the refused `@else` of
    /// content (`stray`): its block, or an `if`.
    Else { stray: bool },
    /// `style` in code, before its `{`.
    StyleHead,
    /// A style block's CSS, `depth` braces deep.
    Css { depth: usize },
    /// A string's contents.
    Str { multi: bool },
    /// A start tag's attributes; `name` is the tag's name once read.
    Tag { name: Option<String> },
    /// A quoted attribute value.
    AttrText(QuotedValue),
    /// An element's content, ending at `</name>`.
    Content { name: String },
    /// A list of type arguments or type parameters after its `<`, ending at `>`.
    Angle,
    /// A closing tag after its `</`.
    EndTag,
}

impl Frame {
    const fn mode(&self) -> Mode {
        match self {
            Self::Code { .. }
            | Self::Hole
            | Self::JsxBraces
            | Self::Control
            | Self::If { .. }
            | Self::Else { .. }
            | Self::StyleHead
            | Self::Angle => Mode::Code,
            Self::Css { .. } => Mode::Css,
            Self::Str { multi: false } => Mode::StringSingle,
            Self::Str { multi: true } => Mode::StringMulti,
            Self::Tag { .. } | Self::EndTag => Mode::Tag,
            Self::AttrText(_) => Mode::AttrText,
            Self::Content { .. } => Mode::Content,
        }
    }

    /// The bracket that closes this frame's code, if it's code inside brackets.
    const fn close(&self) -> Option<SyntaxKind> {
        match self {
            Self::Code { close } => Some(*close),
            Self::Hole | Self::JsxBraces => Some(SyntaxKind::R_BRACE),
            _ => None,
        }
    }

    /// The kind of the text around a one-line hole, in a string or a quoted value, and the
    /// quote that closes it.
    const fn text_around_hole(&self) -> Option<(SyntaxKind, &'static str)> {
        match self {
            Self::Str { multi: false } => Some((SyntaxKind::STRING_TEXT, "\"")),
            Self::Str { multi: true } => Some((SyntaxKind::STRING_TEXT, "\"\"\"")),
            Self::AttrText(_) => Some((SyntaxKind::ATTR_TEXT, "\"")),
            _ => None,
        }
    }
}

/// The constructs open in the skipped region, innermost last, with where each starts, and where
/// the text around each one-line hole among them ends.
#[derive(Debug, Default)]
struct Open {
    frames: Vec<Frame>,
    starts: Vec<usize>,
    holes: Vec<OuterEnd>,
    /// How many of `frames` each bracket closes, and how many a closing tag of each name does.
    /// The skipper goes as deep as the text does, so a close that closes none of them must not
    /// walk them all.
    brackets: BTreeMap<SyntaxKind, usize>,
    elements: BTreeMap<String, usize>,
}

impl Open {
    fn push(&mut self, frame: Frame, start: usize) {
        if let Some(close) = frame.close() {
            *self.brackets.entry(close).or_default() += 1;
        }
        if let Frame::Content { name } = &frame {
            *self.elements.entry(name.clone()).or_default() += 1;
        }
        self.frames.push(frame);
        self.starts.push(start);
    }

    /// Ends the innermost construct, and gives it back with where it starts.
    fn pop(&mut self) -> Option<(Frame, usize)> {
        let (frame, start) = (self.frames.pop()?, self.starts.pop()?);
        if let Some(count) = frame.close().and_then(|c| self.brackets.get_mut(&c)) {
            *count -= 1;
        }
        if let Frame::Content { name } = &frame
            && let Some(count) = self.elements.get_mut(name)
        {
            *count -= 1;
        }
        Some((frame, start))
    }

    /// Whether the bracket `close` closes one of the constructs.
    fn has_bracket(&self, close: SyntaxKind) -> bool {
        self.brackets.get(&close).is_some_and(|&count| count > 0)
    }

    /// Whether `</name>` closes one of the constructs.
    fn has_element(&self, name: &str) -> bool {
        self.elements.get(name).is_some_and(|&count| count > 0)
    }
}

const CODE_IN_PARENS: Frame = Frame::Code {
    close: SyntaxKind::R_PAREN,
};
const CODE_IN_BRACKETS: Frame = Frame::Code {
    close: SyntaxKind::R_BRACKET,
};
const CODE_IN_BRACES: Frame = Frame::Code {
    close: SyntaxKind::R_BRACE,
};

/// What one step of the skipper decided about the current token.
#[derive(Debug)]
enum Step {
    /// Consume it.
    Consume,
    /// Consume the text of a quoted value from the cursor up to this byte.
    TextTo(usize),
    /// Consume it, inside a new frame.
    Push(Frame),
    /// Consume it, and replace the innermost frame.
    Replace(Frame),
    /// Replace the innermost frame without consuming it.
    ReplaceOnly(Frame),
    /// Consume it, closing the innermost frame.
    Pop,
    /// Close the innermost frame without consuming it.
    PopOnly,
    /// Stop skipping, leaving it for the code around the construct.
    Stop,
}

impl Parser<'_> {
    /// Consumes the construct that opens at the current token, through its matching
    /// close (or the end of the file). It's part of a region reported as one error
    /// already, so what its tokens report on their own is dropped ([`Parser::cover`]).
    pub(crate) fn skip_construct(&mut self) {
        let caller_mode = self.mode();
        match self.opening_frame() {
            Some(first) => {
                self.skip_from(first, caller_mode);
            }
            None => {
                let token = self.current_range();
                let broke = self.at(SyntaxKind::BAD_STRING) && is_left_open(self.current_text());
                self.skip_token();
                if broke {
                    self.end_line_of_broken_string(&mut Open::default(), token);
                }
            }
        }
    }

    /// Consumes a list of type arguments or type parameters, from its `<` through its `>`.
    pub(super) fn skip_type_args(&mut self) {
        let caller_mode = self.mode();
        self.skip_from(Frame::Angle, caller_mode);
    }

    /// Consumes an element, from its `<` through its end tag.
    pub(super) fn skip_element(&mut self) {
        let caller_mode = self.mode();
        self.bump_trivia();
        self.switch_mode(Mode::Tag);
        self.skip_from(Frame::Tag { name: None }, caller_mode);
    }

    /// Consumes a `{` read in `Mode::Tag`, like JSX's `name={expr}`, and the code it opens,
    /// through its matching `}` or the end of its line, whichever comes first: a `{` left
    /// open then never takes the `}` of a block around the tag. Nothing inside is reported.
    /// Returns whether its `}` closed it.
    pub(crate) fn skip_jsx_braces(&mut self) -> bool {
        let caller_mode = self.mode();
        self.skip_from(Frame::JsxBraces, caller_mode)
    }

    /// Consumes the current token, which opens `first`, and everything through the close
    /// of `first`, reading each part in the mode its frame names, and hands back
    /// `caller_mode`. Returns whether `first` ended at its own close.
    fn skip_from(&mut self, first: Frame, caller_mode: Mode) -> bool {
        let as_written = std::mem::replace(&mut self.reads_closes_as_written, true);
        let element = matches!(first, Frame::Tag { .. });
        let opened = self.checkpoint();
        let mut open = Open::default();
        let mut closed = false;
        self.skip_into(&mut open, first);

        while let Some(top) = open.frames.last() {
            self.switch_mode(top.mode());
            // The blanks after an `@if`'s last block are content, even where the text ends. A
            // one-line string or hole left open there ends as at a line's end, with its error, and
            // so do JSX's braces.
            let ends_later = matches!(
                top,
                Frame::If { after_block: true } | Frame::Str { multi: false } | Frame::JsxBraces
            ) || self.in_one_line_hole();
            if !ends_later
                && self.at(SyntaxKind::EOF)
                && self.current_token_start() >= self.text().len()
            {
                if matches!(top, Frame::Tag { .. }) {
                    // A `/*` read to the end as the tag's comment is no text of what's around.
                    self.bump_trivia();
                } else if matches!(open.frames.first(), Some(Frame::JsxBraces)) {
                    self.finish_jsx_line();
                }
                break;
            }
            let mut step = self.skip_step(&mut open);
            if !matches!(
                step,
                Step::PopOnly | Step::ReplaceOnly(_) | Step::Stop | Step::TextTo(_)
            ) && self.at(SyntaxKind::EOF)
            {
                // A mode's end before the text's end (a line's end in a one-line string or
                // hole) closes the frame; consuming it would make no progress.
                step = Step::PopOnly;
            }
            match step {
                Step::Consume => {
                    let string = self.current_range();
                    let broke =
                        self.at(SyntaxKind::BAD_STRING) && is_left_open(self.current_text());
                    self.bump();
                    if broke {
                        self.end_line_of_broken_string(&mut open, string);
                    }
                }
                Step::TextTo(end) => self.bump_text_to(SyntaxKind::ATTR_TEXT, end),
                Step::Push(frame) => self.skip_into(&mut open, frame),
                Step::Replace(frame) => {
                    let start = self.current_token_start();
                    self.bump();
                    let start = open.pop().map_or(start, |(_, start)| start);
                    open.push(frame, start);
                }
                Step::ReplaceOnly(frame) => {
                    let start = open.pop().map_or(self.offset(), |(_, start)| start);
                    open.push(frame, start);
                }
                Step::Pop => {
                    self.bump();
                    self.skip_out_of(&mut open);
                    closed = open.frames.is_empty();
                }
                Step::PopOnly => {
                    let cut = self.at_hole_end();
                    match self.skip_out_of(&mut open) {
                        Some((Frame::Hole, start)) if cut => {
                            self.note_skipped_opening(range_usize(start, start + "${".len()));
                            self.skip_after_cut_hole(&open, start);
                        }
                        Some((Frame::Str { multi: false }, start)) => {
                            let string = range_usize(start, start + 1);
                            self.end_line_of_broken_string(&mut open, string);
                        }
                        _ => {}
                    }
                }
                Step::Stop => break,
            }
        }
        for outer in open.holes.into_iter().rev() {
            self.leave_hole(outer);
        }

        self.cover_since(opened);
        self.reads_closes_as_written = as_written;
        self.switch_mode(caller_mode);
        if element {
            // An element is a complete value (Language specification → Lexical structure →
            // Statements and line breaks).
            self.last_token_can_end_stmt = true;
        }
        closed
    }

    /// Consumes the current token, which opens `frame`.
    fn skip_into(&mut self, open: &mut Open, frame: Frame) {
        let start = self.current_token_start();
        self.bump();
        if matches!(frame, Frame::Hole) {
            open.holes.push(self.enter_hole());
        }
        open.push(frame, start);
    }

    /// Closes the innermost frame, and gives it back with where it starts.
    fn skip_out_of(&mut self, open: &mut Open) -> Option<(Frame, usize)> {
        let closed = open.pop();
        if matches!(closed, Some((Frame::Hole, _)))
            && let Some(outer) = open.holes.pop()
        {
            self.leave_hole(outer);
        }
        closed
    }

    /// Goes on after the hole opened at byte `hole`, cut at its line, with the text around it: from
    /// its `}` on a later line, when the string's quote follows it there, and otherwise from the
    /// line's end.
    fn skip_after_cut_hole(&mut self, open: &Open, hole: usize) {
        let around = open.frames.last();
        if matches!(around, Some(Frame::Str { multi: false }))
            && let Some(close) = self.late_hole_close(hole + "${".len())
        {
            self.skip_to_late_close(close);
            self.eat(SyntaxKind::R_BRACE);
        } else if let Some((text, quote)) = around.and_then(Frame::text_around_hole) {
            self.bump_text_after_cut_hole(text, quote);
        }
    }

    /// Ends the brackets opened on the line of `string`, which was left open there, as the parser
    /// does (Recovery, rule 3). A block whose `{` the string swallowed goes on below, inside those
    /// that its text didn't close.
    fn end_line_of_broken_string(&mut self, open: &mut Open, string: TextRange) {
        self.note_skipped_opening(string);
        self.note_broken_string(string);
        let start = usize::from(string.start());
        let line = self.next_line(start);
        let closed = self.closed_before_swallowed_block();
        let mut ended = 0;
        while closed != Some(ended)
            && let (Some(Frame::Code { .. } | Frame::Angle), Some(&start)) =
                (open.frames.last(), open.starts.last())
            && self.next_line(start) == line
        {
            open.pop();
            ended += 1;
        }
        // With nothing around the string, it's skipped by itself, and what follows it isn't.
        if closed == Some(ended) && (ended > 0 || !open.frames.is_empty()) {
            open.push(CODE_IN_BRACES, start);
        }
    }

    /// Consumes the current token, and the whole string, attribute value, hole or element
    /// it opens, if it opens one, so recovery never reads a string's contents or markup as
    /// code. Brackets are single tokens here: a bracket left open in broken text never
    /// takes the rest of the file with it.
    pub(crate) fn bump_unit(&mut self) {
        if matches!(
            self.current(),
            SyntaxKind::STRING_OPEN
                | SyntaxKind::MULTILINE_STRING_OPEN
                | SyntaxKind::DOLLAR_L_BRACE
                | SyntaxKind::AT_BRACE
        ) || self.at_code_tag_start()
        {
            self.skip_construct();
        } else {
            self.skip_token();
        }
    }

    /// Consumes the current token as part of a region reported as one error.
    fn skip_token(&mut self) {
        let before = self.checkpoint();
        self.bump();
        self.cover_since(before);
    }

    /// The frame the construct at the current token opens, if it opens one. Switches to
    /// `Mode::Tag` for a start tag, whose `<` is read there, and not the comment before it.
    fn opening_frame(&mut self) -> Option<Frame> {
        let mode = self.mode();
        let frame = match self.current() {
            SyntaxKind::L_PAREN => CODE_IN_PARENS,
            SyntaxKind::L_BRACKET => CODE_IN_BRACKETS,
            SyntaxKind::DOLLAR_L_BRACE => Frame::Hole,
            SyntaxKind::AT_BRACE if mode == Mode::AttrText => Frame::Hole,
            SyntaxKind::L_BRACE if mode == Mode::Tag => Frame::JsxBraces,
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => CODE_IN_BRACES,
            SyntaxKind::STRING_OPEN if mode == Mode::Tag => self.quoted_value_frame(),
            SyntaxKind::STRING_OPEN => Frame::Str { multi: false },
            SyntaxKind::MULTILINE_STRING_OPEN => Frame::Str { multi: true },
            SyntaxKind::LT if mode == Mode::Tag || self.at_code_tag_start() => {
                self.bump_trivia();
                self.switch_mode(Mode::Tag);
                Frame::Tag { name: None }
            }
            SyntaxKind::AT_IF => Frame::If { after_block: false },
            SyntaxKind::AT_FOR | SyntaxKind::AT_MATCH | SyntaxKind::AT_CATCH => Frame::Control,
            _ => return None,
        };
        Some(frame)
    }

    /// Whether an element starts at the cursor, in code, where a value can start.
    ///
    /// The last token alone doesn't tell where that is: `return <b>it's</b>` and `if (a) <b>:)</b>`
    /// hold one too. And it's one only with its end: TypeScript's `<any>a` starts like an element, and
    /// the lines below one that's left open are no text of it.
    fn at_code_tag_start(&mut self) -> bool {
        if !self.at_tag_start() {
            return false;
        }
        let lt = self.current_range();
        (!self.last_token_can_end_stmt
            || self.current_break_before()
            || self.tag_starts_after_last_token(lt.end().into()))
            && self.end_of_element(lt.start().into()).is_some()
    }

    fn skip_step(&mut self, open: &mut Open) -> Step {
        // Before any token is read: what follows the block may be text, not code.
        if let Some(Frame::If { after_block: true }) = open.frames.last() {
            return match else_after_block(self) {
                Some(ElseWord::Else) => Step::Replace(Frame::Else { stray: false }),
                Some(ElseWord::ElseIf { .. }) => {
                    self.eat(SyntaxKind::AT);
                    Step::Replace(Frame::If { after_block: false })
                }
                None => Step::PopOnly,
            };
        }
        // Nor here: a comment may take every line below with it.
        if matches!(open.frames.last(), Some(Frame::JsxBraces)) && self.finish_jsx_line() {
            return Step::PopOnly;
        }
        let kind = self.current();
        let Some(top) = open.frames.last_mut() else {
            return Step::Stop;
        };
        match top {
            Frame::JsxBraces if self.current_break_before() => Step::PopOnly,
            Frame::Code { .. } | Frame::Hole | Frame::JsxBraces => {
                if top.close() == Some(kind) {
                    Step::Pop
                } else {
                    self.skip_code_step(kind, open)
                }
            }
            Frame::Control => match kind {
                SyntaxKind::L_PAREN => Step::Push(CODE_IN_PARENS),
                SyntaxKind::L_BRACE => Step::Replace(CODE_IN_BRACES),
                // A header that never reaches its block ends here.
                _ => Step::PopOnly,
            },
            Frame::If { after_block } => match kind {
                SyntaxKind::L_PAREN => Step::Push(CODE_IN_PARENS),
                SyntaxKind::L_BRACE => {
                    *after_block = true;
                    Step::Push(CODE_IN_BRACES)
                }
                _ => Step::PopOnly,
            },
            Frame::Else { stray } => match kind {
                SyntaxKind::L_BRACE if *stray => Step::Replace(CODE_IN_BRACES),
                SyntaxKind::L_BRACE => {
                    // Another `else` may follow, refused and read all the same.
                    *top = Frame::If { after_block: true };
                    Step::Push(CODE_IN_BRACES)
                }
                SyntaxKind::KW_IF => Step::Replace(Frame::If { after_block: false }),
                // The word of an `@else`, and the refused `@` of an `else @if`.
                SyntaxKind::KW_ELSE => Step::Consume,
                SyntaxKind::AT if stmt::stray_at_keyword(self).is_some() => Step::Consume,
                _ => Step::PopOnly,
            },
            Frame::StyleHead => match kind {
                SyntaxKind::L_BRACE => Step::Replace(Frame::Css { depth: 1 }),
                _ => Step::PopOnly,
            },
            Frame::Css { depth } => match kind {
                SyntaxKind::CSS_L_BRACE => {
                    *depth += 1;
                    Step::Consume
                }
                SyntaxKind::CSS_R_BRACE if *depth <= 1 => Step::Pop,
                SyntaxKind::CSS_R_BRACE => {
                    *depth -= 1;
                    Step::Consume
                }
                _ => Step::Consume,
            },
            Frame::Str { .. } => match kind {
                SyntaxKind::STRING_CLOSE | SyntaxKind::MULTILINE_STRING_CLOSE => Step::Pop,
                SyntaxKind::DOLLAR_L_BRACE => Step::Push(Frame::Hole),
                // A one-line string ends at its line.
                SyntaxKind::EOF => Step::PopOnly,
                _ => Step::Consume,
            },
            Frame::AttrText(value) => match value.part(self) {
                ValuePart::Text(end) => Step::TextTo(end),
                // A hole in a quoted value ends at its line, as the parser reads it.
                ValuePart::Insertion => Step::Push(Frame::Hole),
                ValuePart::Close => Step::Pop,
                ValuePart::CutAtLine => Step::PopOnly,
            },
            Frame::Tag { name } => {
                let name = name.clone();
                self.skip_tag_step(kind, name, open)
            }
            Frame::Angle => match kind {
                SyntaxKind::GT => Step::Pop,
                SyntaxKind::LT => Step::Push(Frame::Angle),
                SyntaxKind::L_PAREN => Step::Push(CODE_IN_PARENS),
                SyntaxKind::L_BRACKET => Step::Push(CODE_IN_BRACKETS),
                SyntaxKind::NAME
                | SyntaxKind::DOT
                | SyntaxKind::COMMA
                | SyntaxKind::QUESTION
                | SyntaxKind::FAT_ARROW
                | SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
                | SyntaxKind::KW_VOID
                | SyntaxKind::KW_NEVER => Step::Consume,
                // Nothing else can stand in a list of types: the list ends unclosed.
                _ => Step::PopOnly,
            },
            Frame::EndTag => match kind {
                // The name, `</Card.Header>`'s second part included.
                SyntaxKind::ATTR_NAME => Step::Consume,
                SyntaxKind::ATTR_TEXT if self.nth_offset(0) == self.offset() => Step::Consume,
                SyntaxKind::GT => Step::Pop,
                _ => Step::PopOnly,
            },
            Frame::Content { name } => {
                let name = name.clone();
                self.skip_content_step(kind, &name, open)
            }
        }
    }

    fn skip_code_step(&mut self, kind: SyntaxKind, open: &Open) -> Step {
        match kind {
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                if open.has_bracket(kind) {
                    // It closes a bracket further out in the skipped region: the ones
                    // inside that never closed end here.
                    Step::PopOnly
                } else if self.closes_enclosing_bracket(kind) {
                    // Brackets around the construct are never swallowed (Recovery rule 2).
                    Step::Stop
                } else {
                    Step::Consume
                }
            }
            SyntaxKind::NAME
                if self.current_text() == "style" && self.nth(1) == SyntaxKind::L_BRACE =>
            {
                Step::Push(Frame::StyleHead)
            }
            _ => self.opening_frame().map_or(Step::Consume, Step::Push),
        }
    }
}
