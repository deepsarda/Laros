//! The writer for a type that's no text of a file any more: name resolution has a type's names and
//! what they hold. It gives them here token by token, so what it says to write is what the parser
//! says.

use std::collections::BTreeSet;

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::ahead::Ahead;
use crate::parser::foreign::laros_type::writer::Writer;
use crate::parser::foreign::laros_type::{AnyValue, LEFT_OUT, UNTOLD};

/// A type, token by token.
#[derive(Debug, Default)]
pub struct TypeTokens {
    text: String,
    tokens: Vec<Ahead>,
    /// Where a type of the program's own starts.
    own: BTreeSet<usize>,
}

/// A type as Laros writes it.
#[derive(Debug)]
pub struct WrittenOut {
    /// It without a `?` of its own.
    bare: String,
    is_function: bool,
    is_nullable: bool,
    /// Whether an example stands in it for a type that only the reader knows.
    pub has_example: bool,
    /// Whether it has [a part that was left out](TypeTokens::push_left_out).
    pub lacks_a_part: bool,
    /// Where the types stand, by the places that [`TypeTokens::push_name`] gave, that it writes as
    /// Laros's or leaves out: nothing more is wrong with them.
    pub mended: Vec<TextRange>,
}

impl TypeTokens {
    /// Adds the name of a type, by the parts between its dots, and returns its place. `is_own`
    /// where the program declares or imports it, whatever another language has by that name.
    pub fn push_name<'a>(
        &mut self,
        parts: impl IntoIterator<Item = &'a str>,
        is_own: bool,
    ) -> usize {
        let start = self.text.len();
        for part in parts {
            if self.text.len() > start {
                self.push(SyntaxKind::DOT, ".");
            }
            let kind = match part {
                "never" => SyntaxKind::KW_NEVER,
                "void" => SyntaxKind::KW_VOID,
                _ => SyntaxKind::NAME,
            };
            self.push(kind, part);
        }
        if is_own {
            self.own.insert(start);
        }
        start
    }

    /// Adds the `<` before a type's arguments.
    pub fn open_args(&mut self) {
        self.push(SyntaxKind::LT, "<");
    }

    /// Adds the `>` after a type's arguments.
    pub fn close_args(&mut self) {
        self.push(SyntaxKind::GT, ">");
    }

    /// Adds the `(` around a type, or before a function's parameters.
    pub fn open_paren(&mut self) {
        self.push(SyntaxKind::L_PAREN, "(");
    }

    pub fn close_paren(&mut self) {
        self.push(SyntaxKind::R_PAREN, ")");
    }

    pub fn push_comma(&mut self) {
        self.push(SyntaxKind::COMMA, ",");
    }

    /// Adds the `=>` before a function's result.
    pub fn push_arrow(&mut self) {
        self.push(SyntaxKind::FAT_ARROW, "=>");
    }

    pub fn push_question(&mut self) {
        self.push(SyntaxKind::QUESTION, "?");
    }

    /// Adds a part that isn't there to be read, since it has an error of its own.
    pub fn push_left_out(&mut self) {
        self.push(LEFT_OUT, UNTOLD);
    }

    fn push(&mut self, kind: SyntaxKind, text: &str) {
        let start = self.text.len();
        self.text.push_str(text);
        self.tokens.push(Ahead {
            kind,
            start,
            end: self.text.len(),
            break_before: false,
        });
    }

    /// The type as Laros writes it.
    #[must_use]
    pub fn in_laros(self) -> WrittenOut {
        let mut writer = Writer::new(&self.text, self.tokens, AnyValue::AsExample, &[], self.own);
        writer.write();
        let mended = std::mem::take(&mut writer.mended);
        let (has_example, lacks_a_part) = (writer.has_example, writer.lacks_a_part);
        let ty = writer.finish(&self.text);
        WrittenOut {
            bare: ty.bare,
            is_function: ty.is_function,
            is_nullable: ty.is_nullable,
            has_example,
            lacks_a_part,
            mended,
        }
    }
}

impl WrittenOut {
    /// The type, where a `?` follows it or not. A type takes one `?`, and the one of
    /// `(number) => string?` is its result's, so a function's own stands after parentheses.
    #[must_use]
    pub fn text(self, before_question: bool) -> String {
        let has_question = self.is_nullable && !before_question;
        let bare = if self.is_function && (has_question || before_question) {
            format!("({})", self.bare)
        } else {
            self.bare
        };
        if has_question { bare + "?" } else { bare }
    }
}
