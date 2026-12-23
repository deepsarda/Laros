//! Writes a type token by token, each once.

use std::borrow::Cow;

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::Ahead;
use crate::parser::foreign::examples::record_example;
use crate::parser::foreign::laros_type::pieces::{Bracket, Kind, Open, Piece, Written};
use crate::parser::foreign::laros_type::refused::RefusedType;
use crate::parser::foreign::laros_type::{
    AnyValue, Declared, LarosType, NAME, REFUSED_TYPE, refused_at,
};
use crate::parser::foreign::names::{
    OfBrowser, TypeInLaros, holds_anything, laros_name_in_type, type_in_laros,
};

#[derive(Debug)]
pub(super) struct Writer<'a> {
    pub(super) text: &'a str,
    pub(super) tokens: Vec<Ahead>,
    /// The types that stand as one token each.
    refused: &'a [RefusedType],
    /// The next token.
    pub(super) at: usize,
    /// How many tokens stand before the one that ends the type being written.
    pub(super) read: usize,
    pub(super) pieces: Vec<Piece<'a>>,
    /// What's open, innermost last. The first is the whole, which never closes.
    pub(super) open: Vec<Open<'a>>,
    /// The type just written, which a `[]` or a `?` may follow.
    pub(super) now: Option<Written>,
    /// What Laros calls the type just written, which a `<` follows, and how many type arguments
    /// that takes.
    meant: Option<(&'static str, usize)>,
    pub(super) declares: Option<Declared>,
    made_of_another: Option<TextRange>,
    pub(super) holds_anything: bool,
    pub(super) is_untold: bool,
    pub(super) changed: bool,
    /// What's written for a type of any value.
    pub(super) any: AnyValue,
}

impl<'a> Writer<'a> {
    /// A writer of the type that is all of `tokens`, of the file `text`. Each of `refused` that
    /// stands in it is one of them.
    pub(super) fn new(
        text: &'a str,
        tokens: Vec<Ahead>,
        any: AnyValue,
        refused: &'a [RefusedType],
    ) -> Self {
        Self {
            text,
            tokens,
            refused,
            at: 0,
            read: 0,
            pieces: Vec::new(),
            open: vec![Open::new(Bracket::None, 0)],
            now: None,
            meant: None,
            declares: None,
            made_of_another: None,
            holds_anything: false,
            is_untold: false,
            changed: false,
            any,
        }
    }

    pub(super) fn write(&mut self) {
        while let Some(&token) = self.tokens.get(self.at) {
            self.read = self.at;
            if token.break_before
                && self.now.is_some()
                && self.is_in(Bracket::Record)
                && self.at_label()
            {
                self.end_type(); // a field with no `;` after it
            }
            self.at += 1;
            match token.kind {
                SyntaxKind::NAME if self.takes_label(token) => {}
                SyntaxKind::KW_NULL => self.write_null(token),
                SyntaxKind::NAME if self.text_of(token) == "undefined" => self.write_null(token),
                SyntaxKind::STRING_CLOSE => self.write_value(token, "string"),
                SyntaxKind::NUMBER => self.write_value(token, "number"),
                SyntaxKind::L_PAREN => self.open_paren(token),
                SyntaxKind::R_PAREN => self.close_paren(),
                SyntaxKind::GT if self.is_in(Bracket::Paren) => self.close_group(),
                SyntaxKind::LT => {
                    let (owner, meant) = (self.now.take(), self.meant.take());
                    self.open(Bracket::Angle, token);
                    let open = self.innermost();
                    (open.owner, open.meant) = (owner, meant);
                    self.push("<");
                }
                SyntaxKind::GT => self.close_angle(),
                SyntaxKind::L_BRACKET if self.now.is_some() => {
                    self.at += 1; // `]`
                    self.write_list();
                }
                SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => {
                    self.start_type(token);
                    self.open(Bracket::Record, token);
                }
                SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => self.close_record(token),
                SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION => {
                    if let Some(now) = &mut self.now {
                        self.changed |= now.nullable || token.kind == SyntaxKind::QUESTION_QUESTION;
                        now.nullable = true;
                    }
                }
                SyntaxKind::PIPE => {
                    self.changed = true;
                    self.end_member();
                }
                SyntaxKind::COMMA | SyntaxKind::SEMI => self.end_type(),
                REFUSED_TYPE => self.write_refused(token),
                _ => self.write_name(token),
            }
        }
    }

    /// The type, where `written` is how it was written.
    pub(super) fn finish(mut self, written: &str) -> LarosType {
        self.read = self.tokens.len();
        self.close_results();
        let ty = self.end_union();
        let bare = self.take_text(0);
        let is_function = ty.is_some_and(|ty| ty.kind == Kind::Function);
        let is_nullable = ty.is_some_and(|ty| ty.nullable);
        // A message has it on one line.
        let text = if !self.changed && !written.contains(['\n', '\r']) {
            written.to_owned()
        } else if !is_nullable {
            bare.clone()
        } else if is_function {
            format!("({bare})?")
        } else {
            format!("{bare}?")
        };
        LarosType {
            text,
            declares: self.declares,
            made_of_another: self.made_of_another,
            holds_anything: self.holds_anything,
            is_untold: self.is_untold,
            changed: self.changed,
            bare,
            is_function,
            is_nullable,
        }
    }

    pub(super) fn text_of(&self, token: Ahead) -> &'a str {
        &self.text[token.start..token.end]
    }

    pub(super) fn innermost(&mut self) -> &mut Open<'a> {
        let last = self.open.len() - 1;
        &mut self.open[last]
    }

    fn close(&mut self) -> Option<Open<'a>> {
        (self.open.len() > 1).then(|| self.open.pop()).flatten()
    }

    /// Opens the parentheses around a type, or around a function's parameters, that start at
    /// `token`.
    fn open_paren(&mut self, token: Ahead) {
        self.start_type(token);
        self.open(Bracket::Paren, token);
        self.push("(");
    }

    fn open(&mut self, bracket: Bracket, token: Ahead) {
        let mut open = Open::new(bracket, self.pieces.len());
        open.from = token.start;
        self.open.push(open);
    }

    pub(super) fn push(&mut self, text: impl Into<Cow<'a, str>>) -> usize {
        self.pieces.push(Piece {
            before: Vec::new(),
            text: text.into(),
        });
        self.pieces.len() - 1
    }

    /// The text of the pieces from `first` on, which it takes out.
    pub(super) fn take_text(&mut self, first: usize) -> String {
        let mut text = String::new();
        for piece in self.pieces.drain(first..) {
            text.extend(piece.before.iter().rev().copied());
            text.push_str(&piece.text);
        }
        text
    }

    /// Notes that a type starts at `token`, and writes the `,` before it.
    fn start_type(&mut self, token: Ahead) {
        let open = self.innermost();
        let is_first = open.start.is_none();
        open.start.get_or_insert(token.start);
        if is_first && open.count > 0 && open.bracket != Bracket::Record {
            self.push(", ");
        }
    }

    fn write_type(&mut self, token: Ahead, text: impl Into<Cow<'a, str>>, kind: Kind) {
        self.start_type(token);
        let first = self.push(text);
        self.now = Some(Written {
            first,
            kind,
            nullable: false,
        });
    }

    /// Writes the refused type that is `token`, with its one `?`.
    fn write_refused(&mut self, token: Ahead) {
        let Some(ty) = refused_at(self.refused, token) else {
            return;
        };
        let kind = if ty.is_function {
            Kind::Function
        } else {
            Kind::Other
        };
        self.changed = true;
        self.write_type(token, ty.bare.as_str(), kind);
        if let Some(now) = &mut self.now {
            now.nullable = true;
        }
    }

    fn write_null(&mut self, token: Ahead) {
        self.start_type(token);
        self.innermost().nullable = true;
        self.changed = true;
    }

    /// Writes the type of the one value `token`.
    fn write_value(&mut self, token: Ahead, ty: &'static str) {
        self.changed = true;
        self.write_type(token, ty, Kind::OneValue(self.at - 1));
    }

    /// Writes the type that `token` names, or starts to: `pkg.Type`.
    fn write_name(&mut self, token: Ahead) {
        let mut written = Cow::Borrowed(self.text_of(token));
        while let [dot, name, ..] = self.tokens[self.at..]
            && dot.kind == SyntaxKind::DOT
        {
            // Each may stand on a line of its own.
            written = written + "." + self.text_of(name);
            self.at += 2;
        }
        if matches!(token.kind, SyntaxKind::KW_VOID | SyntaxKind::KW_NEVER) {
            self.write_type(token, written, Kind::NoMember);
            return;
        }
        if let Some(ty) = OfBrowser::of(&written) {
            self.write_type_of_browser(token, ty);
            return;
        }
        let next = self.tokens.get(self.at);
        let takes_args = next.is_some_and(|next| next.kind == SyntaxKind::LT);
        if holds_anything(&written) && (self.any == AnyValue::LeftOut || self.is_inside_record()) {
            (self.holds_anything, self.changed) = (true, true);
            self.write_untold(token);
            return;
        }
        if takes_args {
            self.write_name_with_args(token, written);
            return;
        }
        let laros = match &*written {
            // The other names may be those of the program's own types.
            "Array" | "ReadonlyArray" | "ArrayList" => Some("List<string>"),
            "HashMap" => Some("Map<string, string>"),
            "HashSet" => Some("Set<string>"),
            _ if token.kind == SyntaxKind::NAME => laros_name_in_type(&written),
            _ => None,
        };
        self.changed |= laros.is_some();
        self.holds_anything |= holds_anything(&written);
        let name = laros.map_or(written, Cow::Borrowed);
        let kind = match &*name {
            "string" | "number" | "boolean" => Kind::OfLanguage,
            _ if name.contains(['.', '<']) => Kind::Other,
            _ => Kind::Name,
        };
        self.write_type(token, name, kind);
    }

    /// Writes the type that `token` names, `written`, which has type arguments.
    fn write_name_with_args(&mut self, token: Ahead, written: Cow<'a, str>) {
        match type_in_laros(&written) {
            Some(TypeInLaros::ItsArgument) => {
                // The type in the `< >` is the type, as if parentheses stood around it.
                self.changed = true;
                self.at += 1;
                self.open_paren(token);
                return;
            }
            Some(TypeInLaros::MadeOfAnother) => {
                self.changed = true;
                self.write_untold(token);
                self.pass_type_args();
                let end = self.tokens[self.at - 1].end;
                let whole = range_usize(token.start, end);
                self.made_of_another.get_or_insert(whole);
                return;
            }
            Some(TypeInLaros::Named { name, args }) if args > 0 => self.meant = Some((name, args)),
            _ => {}
        }
        self.write_type(token, written, Kind::Other);
    }

    /// Writes what Laros has for the type of React's or the browser's that `token` starts, and
    /// passes its type arguments.
    fn write_type_of_browser(&mut self, token: Ahead, ty: OfBrowser) {
        self.changed = true;
        match ty {
            OfBrowser::Named(name) => self.write_type(token, name, Kind::Other),
            OfBrowser::Untold => self.write_untold(token),
        }
        self.pass_type_args();
    }

    /// Passes the type arguments that may stand at the next token.
    fn pass_type_args(&mut self) {
        let mut depth = 0usize;
        while let Some(next) = self.tokens.get(self.at) {
            match next.kind {
                SyntaxKind::LT => depth += 1,
                SyntaxKind::GT => depth = depth.saturating_sub(1),
                _ if depth == 0 => return,
                _ => {}
            }
            self.at += 1;
            if depth == 0 {
                return;
            }
        }
    }

    /// Writes a `…` for the type that `token` starts, which only the reader knows.
    fn write_untold(&mut self, token: Ahead) {
        self.is_untold = true;
        self.write_type(token, "…", Kind::Other);
    }

    /// Whether the token being written stands anywhere in a record.
    fn is_inside_record(&self) -> bool {
        self.open.iter().any(|open| open.bracket == Bracket::Record)
    }

    /// Whether the next token is a name that TypeScript writes before a type, with its `:`.
    fn at_label(&self) -> bool {
        let kind = |n: usize| self.tokens.get(self.at + n).map(|token| token.kind);
        kind(0) == Some(SyntaxKind::NAME)
            && (matches!(kind(1), Some(SyntaxKind::COLON | SyntaxKind::NAME))
                || (kind(1) == Some(SyntaxKind::QUESTION) && kind(2) == Some(SyntaxKind::COLON)))
    }

    /// Takes the name `token`, if TypeScript writes one there before a type, with its `:`.
    fn takes_label(&mut self, token: Ahead) -> bool {
        self.at -= 1;
        let is_label = self.now.is_none() && self.at_label();
        self.at += 1;
        if !is_label {
            return false;
        }
        self.changed = true;
        let next = self.tokens[self.at].kind;
        if next != SyntaxKind::NAME {
            let optional = next == SyntaxKind::QUESTION;
            self.at += 1 + usize::from(optional);
            let name = self.text_of(token);
            self.innermost().label = Some((name, optional));
        }
        true // or `readonly`, before the name
    }

    /// Whether what stands straight in a `bracket` is being written, a function's result included.
    fn is_in(&self, bracket: Bracket) -> bool {
        let mut open = self.open.iter().rev();
        open.find(|open| open.bracket != Bracket::Result)
            .is_some_and(|open| open.bracket == bracket)
    }

    /// Makes the type just written the item of a list.
    fn write_list(&mut self) {
        self.changed = true;
        let Some(item) = self.now.take() else {
            return;
        };
        self.write_question(item);
        self.pieces[item.first].before.push("List<");
        self.push(">");
        self.now = Some(Written {
            kind: Kind::Other,
            nullable: false,
            ..item
        });
    }

    /// Writes the `?` of `ty`, if it has one: nothing more follows it.
    fn write_question(&mut self, ty: Written) {
        if !ty.nullable {
            return;
        }
        if ty.kind == Kind::Function {
            self.pieces[ty.first].before.push("(");
            self.push(")?");
        } else {
            self.push("?");
        }
    }

    /// Ends each function's result being written: the function is the type now.
    fn close_results(&mut self) {
        while self.innermost().bracket == Bracket::Result {
            if let Some(result) = self.end_union() {
                self.write_question(result);
            }
            let Some(open) = self.close() else {
                return;
            };
            self.now = Some(Written {
                first: open.first,
                kind: Kind::Function,
                nullable: false,
            });
        }
    }

    /// Ends the type written since the last `,` or since what's open.
    fn end_type(&mut self) {
        self.close_results();
        let start = self.innermost().start;
        let Some(ty) = self.end_union() else {
            return;
        };
        let open = self.innermost();
        let label = open.label.take();
        let count = open.count;
        open.count += 1;
        let optional = label.is_some_and(|(_, optional)| optional);
        self.write_question(Written {
            nullable: ty.nullable || optional,
            ..ty
        });
        if self.innermost().bracket != Bracket::Record {
            return;
        }
        let first = self.innermost().first;
        let mut text = self.take_text(first);
        if start.is_some_and(|start| self.declares_since(start)) {
            self.declares = None; // one declaration at a time
            "string".clone_into(&mut text);
        }
        const NAMES: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
        let name = label.map_or(NAMES[count.min(NAMES.len() - 1)], |(name, _)| name);
        self.innermost().fields.push(format!("{text} {name}"));
    }

    fn close_paren(&mut self) {
        let next = self.tokens.get(self.at);
        if next.is_some_and(|next| next.kind == SyntaxKind::FAT_ARROW) {
            self.end_type();
            self.at += 1;
            self.push(") => ");
            let open = self.innermost();
            (open.bracket, open.count) = (Bracket::Result, 0);
            return;
        }
        self.close_group();
    }

    /// Ends the brackets around one type, which is the type itself.
    fn close_group(&mut self) {
        self.close_results();
        self.now = self.end_union();
        if let Some(open) = self.close() {
            self.pieces[open.first].text = "".into(); // parentheses around one type say nothing
        }
    }

    fn close_angle(&mut self) {
        self.end_type();
        self.push(">");
        let Some(open) = self.close() else {
            return;
        };
        self.now = open.owner;
        // With another number of them, it's a type of the program's own.
        if let (Some(owner), Some((name, args))) = (open.owner, open.meant)
            && open.count == args
        {
            self.pieces[owner.first].text = name.into();
            self.changed = true;
        }
    }

    fn close_record(&mut self, close: Ahead) {
        self.end_type();
        let Some(open) = self.close() else {
            return;
        };
        self.changed = true;
        let written = range_usize(open.from, close.end);
        self.declare(Code::S172, written, record_example(NAME, &open.fields));
        self.write_type(close, NAME, Kind::NoMember);
    }
}
