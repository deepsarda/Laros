//! The names in a type, as Laros has them.

use std::borrow::Cow;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::Ahead;
use crate::parser::foreign::laros_type::AnyValue;
use crate::parser::foreign::laros_type::pieces::Kind;
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::names::{
    OfBrowser, TypeInLaros, holds_anything, laros_name_in_type, type_in_laros,
};

impl<'a> Writer<'a> {
    /// Writes the type that `token` names, or starts to: `pkg.Type`.
    pub(super) fn write_name(&mut self, token: Ahead) {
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
    pub(super) fn write_untold(&mut self, token: Ahead) {
        self.is_untold = true;
        self.write_type(token, "…", Kind::Other);
    }
}
