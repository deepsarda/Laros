//! The names in a type, as Laros has them.

use std::borrow::Cow;

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::Ahead;
use crate::parser::foreign::laros_type::pieces::{Kind, Meant};
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::laros_type::{AnyValue, EXAMPLE, Lacked, UNTOLD};
use crate::parser::foreign::names::{TypeInLaros, foreign_type};

impl<'a> Writer<'a> {
    /// Writes the type that `token` names, or starts to: `pkg.Type`.
    pub(super) fn write_name(&mut self, token: Ahead) {
        let (written, after) = self.path_at(self.at - 1);
        self.at = after;
        if matches!(token.kind, SyntaxKind::KW_VOID | SyntaxKind::KW_NEVER) {
            self.write_type(token, written, Kind::NoMember);
            return;
        }
        let next = self.tokens.get(self.at);
        let takes_args = next.is_some_and(|next| next.kind == SyntaxKind::LT);
        let Some(foreign) = self.foreign_type_at(token, &written, takes_args) else {
            let kind = match &*written {
                "string" | "number" | "boolean" => Kind::OfLanguage,
                _ if takes_args || written.contains('.') => Kind::Other,
                _ => Kind::Name,
            };
            self.write_type(token, written, kind);
            return;
        };
        match foreign {
            TypeInLaros::Named {
                name,
                args,
                is_nobodys_own,
            } if args > 0 && takes_args => {
                // Whether it's meant shows at the `>`.
                self.meant = Some(Meant {
                    name,
                    args,
                    is_nobodys_own,
                    written: self.range_from(token),
                });
                self.write_type(token, written, Kind::Other);
            }
            TypeInLaros::Named { name, args: 0, .. } => self.write_instead(token, name),
            TypeInLaros::Named { name, args, .. } => {
                let examples = vec![self.example(); args].join(", ");
                self.write_instead(token, format!("{name}<{examples}>"));
            }
            TypeInLaros::Global { ty: Some(ty), .. } => self.write_instead(token, ty),
            TypeInLaros::OfDom => self.write_instead(token, format!("dom.{written}")),
            TypeInLaros::ItsArgument => {
                // The type in the `< >` is the type, as if parentheses stood around it.
                self.changed = true;
                self.mended.push(self.range_from(token));
                self.at += 1;
                self.open_paren(token);
                self.innermost().is_argument = true;
            }
            TypeInLaros::MadeOfAnother => {
                self.write_untold(token);
                self.pass_type_args();
                let whole = self.range_from(token);
                self.made_of_another.get_or_insert(whole);
            }
            TypeInLaros::AnyValue => {
                (self.changed, self.holds_anything) = (true, true);
                let example = self.example();
                let kind = if example == UNTOLD {
                    Kind::Other
                } else {
                    Kind::OfLanguage
                };
                self.write_type(token, example, kind);
                self.pass_type_args();
            }
            TypeInLaros::Global { instead, ty: None } => {
                let name = self.text_of(token).to_owned();
                self.write_lacked(token, Lacked::Global { name, instead });
            }
            TypeInLaros::OfReact => self.write_lacked(token, Lacked::OfReact),
        }
    }

    /// Writes a `…` for the type that `token` starts, which Laros has none for. An advice tells of the
    /// first one, so nothing more is wrong with that.
    fn write_lacked(&mut self, token: Ahead, lacked: Lacked) {
        self.write_untold(token);
        self.pass_type_args();
        if self.lacks.is_none() {
            self.mended.push(self.range_from(token));
            self.lacks = Some(lacked);
        }
    }

    /// The names with a `.` between them that start with token `first`, each of which may stand on a
    /// line of its own, and the token after them.
    fn path_at(&self, first: usize) -> (Cow<'a, str>, usize) {
        let mut path = Cow::Borrowed(self.text_of(self.tokens[first]));
        let mut at = first + 1;
        while let [dot, name, ..] = self.tokens[at..]
            && dot.kind == SyntaxKind::DOT
        {
            path = path + "." + self.text_of(name);
            at += 2;
        }
        (path, at)
    }

    /// What Laros has for the type `written` that starts with `token`, if it's another language's and
    /// none of the program's own.
    fn foreign_type_at(
        &self,
        token: Ahead,
        written: &str,
        takes_args: bool,
    ) -> Option<TypeInLaros> {
        if token.kind != SyntaxKind::NAME || self.own.contains(&token.start) {
            return None;
        }
        let first_arg = self.at + 1;
        let first_arg =
            (takes_args && first_arg < self.tokens.len()).then(|| self.path_at(first_arg).0);
        let foreign = foreign_type(written, first_arg.as_deref())?;
        // How many type arguments it takes shows at the `>` after them.
        (takes_args || foreign.is_meant_with(0)).then_some(foreign)
    }

    /// Writes `instead` for the type that `token` starts, whatever type arguments that has.
    fn write_instead(&mut self, token: Ahead, instead: impl Into<Cow<'a, str>>) {
        let instead = instead.into();
        let kind = match &*instead {
            "string" | "number" | "boolean" => Kind::OfLanguage,
            "Markup" => Kind::Other,
            _ if instead.contains(['.', '<']) => Kind::Other,
            _ => Kind::Name,
        };
        self.changed = true;
        self.write_type(token, instead, kind);
        self.pass_type_args();
        self.mended.push(self.range_from(token));
    }

    /// What to write for a type that only the reader knows, where a message says that it's one: an
    /// example. In a record that's to be declared, none does, so there it's left out.
    pub(super) fn example(&mut self) -> &'static str {
        if self.any == AnyValue::LeftOut || self.is_inside_record() {
            self.is_untold = true;
            return UNTOLD;
        }
        self.has_example = true;
        EXAMPLE
    }

    /// The text from `token` up to the next one to be written.
    fn range_from(&self, token: Ahead) -> TextRange {
        range_usize(token.start, self.tokens[self.at - 1].end)
    }

    /// Passes the type arguments that may stand at the next token. With none there, a `>` closes
    /// the ones that this type is in.
    fn pass_type_args(&mut self) {
        if self
            .tokens
            .get(self.at)
            .is_some_and(|next| next.kind == SyntaxKind::LT)
        {
            self.at += 1;
            self.pass_to_close();
            // A type with a mistake in it may end before its `>`.
            self.at = self.tokens.len().min(self.at + 1);
        }
    }

    /// Passes what's left of the type arguments being read, up to the `>` that closes them.
    pub(super) fn pass_to_close(&mut self) {
        let mut depth = 0usize;
        while let Some(next) = self.tokens.get(self.at) {
            match next.kind {
                SyntaxKind::LT => depth += 1,
                SyntaxKind::GT if depth == 0 => return,
                SyntaxKind::GT => depth -= 1,
                _ => {}
            }
            self.at += 1;
        }
    }

    /// Writes a `…` for the type that `token` starts, which only the reader knows.
    pub(super) fn write_untold(&mut self, token: Ahead) {
        (self.changed, self.is_untold) = (true, true);
        self.write_type(token, UNTOLD, Kind::Other);
    }
}
