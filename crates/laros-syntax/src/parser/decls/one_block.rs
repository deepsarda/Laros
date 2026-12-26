//! The files that hold everything in one block: `app.config.lr` its settings in `config { … }`, and
//! `tokens.lr` its design tokens in `tokens { … }` (Language specification → Modules → File kinds).
//!
//! Whatever else stands at the top is one error for the file: what other tools write in their config
//! files, settings with no block around them, a helper, or a second block. So nothing here knows any of
//! those forms. What stands there is read as far as the next item the file may have, and only the names
//! that it seems to declare are kept, since the block may use them.
//!
//! In `tokens.lr` a whole declaration of Laros is read as one, like a helper. It belongs in another file,
//! and which one depends on its kind, so that error comes from the item tree (`F057`).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::S190;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::decls::attributes::after_attributes;
use crate::parser::decls::dispatch;
use crate::parser::decls::names::parse_name_def;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{KeywordPlace, read_misspelled_keyword};

/// The files that hold everything in one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    Config,
    Tokens,
}

impl Of {
    /// The word of the block.
    const fn word(self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::Tokens => "tokens",
        }
    }

    /// The declarations that may stand beside it, by their first words.
    const fn beside(self) -> &'static [&'static str] {
        match self {
            Self::Config => &["test"],
            Self::Tokens => &["theme", "test"],
        }
    }
}

/// The block of such a file, and what was read of the file so far.
pub(super) struct OneBlock {
    of: Of,
    /// Whether a block was read.
    seen: bool,
    /// Whether the file's one error is found.
    said: bool,
    /// Where something stands beside the settings, when that's the error. Which one it is depends on
    /// whether the file has a block at all.
    beside: Option<TextRange>,
}

impl OneBlock {
    /// The block of the file that `p` reads, if the file holds everything in one. A name in another
    /// letter case counts as what it was meant to be.
    pub(super) fn of_file(p: &Parser<'_>) -> Option<Self> {
        let of = match p.file().file_name().to_ascii_lowercase().as_str() {
            "app.config.lr" => Of::Config,
            "tokens.lr" => Of::Tokens,
            _ => return None,
        };
        Some(Self {
            of,
            seen: false,
            said: false,
            beside: None,
        })
    }

    /// Reports what stands beside the settings, or in place of them, once all of the file is read.
    pub(super) fn finish(self, p: &mut Parser<'_>) {
        let Some(range) = self.beside else {
            return;
        };
        if self.seen {
            p.error_at(S190::ConfigAndSomethingElse {}, range);
        } else {
            p.error_at(S190::Config {}, range);
        }
    }

    /// Reads what stands at the cursor and has no place in the file, up to what has one, as one error
    /// node. Returns whether there was any.
    pub(super) fn skip_what_stands_outside(&mut self, p: &mut Parser<'_>) -> bool {
        if !self.may_stand(p, false) {
            let from = p.checkpoint();
            read_misspelled_keyword(p, KeywordPlace::Declaration);
            self.said |= p.found_mistake_since(from);
        }
        let is_block = self.at_block(p);
        let is_second = is_block && self.seen;
        self.seen |= is_block;
        if self.may_stand(p, false) && !is_second {
            return false;
        }
        // Where the text that the error is at ends.
        let mut first = p.current_range().end();
        if !self.said {
            self.said = true;
            match self.of {
                Of::Config if is_second => p.error_here(S190::SecondConfig {}),
                Of::Config if at_config_with_a_sign(p) => first = report_sign(p),
                Of::Config => self.beside = Some(p.current_range()),
                Of::Tokens if is_second => p.error_here(S190::SecondTokens {}),
                Of::Tokens => p.error_here(S190::Tokens {}),
            }
        }
        let above = p
            .last_token_range()
            .map_or(TextSize::new(0), |token| token.end());
        let err = p.start();
        let mut open = 0_u32;
        let mut starts_line = true;
        // Whether the attributes on the line before lead to no item, so those below them don't either.
        let mut leads_nowhere = false;
        while !p.at(SyntaxKind::EOF) {
            if !starts_line && open == 0 && at_declared_name(p) {
                parse_name_def(p);
            } else {
                match p.current() {
                    SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => open += 1,
                    SyntaxKind::R_BRACE | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET => {
                        open = open.saturating_sub(1);
                    }
                    _ => {}
                }
                p.bump_unit();
            }
            starts_line = p.current_break_before();
            if !starts_line || leads_nowhere && p.at(SyntaxKind::AT) {
                continue;
            }
            if self.may_stand(p, open > 0) {
                break;
            }
            if open == 0 {
                leads_nowhere = p.at(SyntaxKind::AT);
            }
        }
        err.complete(p, SyntaxKind::ERROR);
        // Another tool's file has comments, quotes and characters that Laros has none of, like the `#`
        // of a colour or before the first word. And a string may be left open, as the `"` of a regular
        // expression is. The error at the first word stands for all of them.
        if let Some(last) = p.last_token_range() {
            p.cover(TextRange::new(above, last.end()));
            p.make_part_of_error([TextRange::new(first, last.end().max(first))]);
        }
        true
    }

    /// Whether an item that the file may have, or that has an error of its own, starts at the cursor.
    ///
    /// `in_braces` that no item has opened, an attribute is that of what they hold, as in an `env` with no
    /// `config`, and a function is a part of another tool's settings.
    fn may_stand(&self, p: &mut Parser<'_>, in_braces: bool) -> bool {
        if p.at(SyntaxKind::KW_IMPORT) {
            return p.nth(1) != SyntaxKind::L_PAREN;
        }
        if in_braces && p.at(SyntaxKind::AT) {
            return false;
        }
        let Some(n) = after_prefix(p) else {
            return false;
        };
        is_item_at(p, n, self.of.word())
            || self.of.beside().iter().any(|word| is_item_at(p, n, word))
            || self.of == Of::Tokens && !in_braces && dispatch::is_any_declaration_at(p, n)
    }

    fn at_block(&self, p: &mut Parser<'_>) -> bool {
        after_prefix(p).is_some_and(|n| is_item_at(p, n, self.of.word()))
    }
}

/// Whether the settings stand at the cursor with a sign too many: `config = {`, `config: {` or
/// `config({`.
fn at_config_with_a_sign(p: &mut Parser<'_>) -> bool {
    p.nth_text(0) == "config"
        && matches!(
            p.nth(1),
            SyntaxKind::EQ | SyntaxKind::COLON | SyntaxKind::L_PAREN
        )
        && p.nth(2) == SyntaxKind::L_BRACE
}

/// Reports that sign, and returns where it ends. The quick fix takes it out, a `(` together with its `)`.
fn report_sign(p: &mut Parser<'_>) -> TextSize {
    let sign = p.nth_range(1);
    let message = S190::ConfigWithASign {
        sign: p.quote(sign),
    };
    if p.nth(1) != SyntaxKind::L_PAREN {
        p.error_with_fix(message, sign, "");
    } else if let Some(end) = end_of_brackets(p, sign.start().into()) {
        let signs = [sign, range_usize(end - 1, end)].map(|sign| (sign, String::new()));
        p.error_with_changes(message, sign, signs);
    } else {
        p.error_at(message, sign);
    }
    sign.end()
}

/// Whether the declaration that `word` starts stands at lookahead token `n`. `config: { … }` and
/// `test = 1` are none.
fn is_item_at(p: &mut Parser<'_>, n: usize, word: &str) -> bool {
    p.nth_text(n) == word
        && dispatch::decl_word_at(p, n).is_some()
        && p.nth(n + 1) != SyntaxKind::COLON
}

/// The lookahead token behind the attributes and the `export` or the `expose` at the cursor, in either
/// order, or the cursor's own. `None` when an attribute breaks off.
fn after_prefix(p: &mut Parser<'_>) -> Option<usize> {
    let n = after_attributes(p, 0)?;
    let is_shared = matches!(p.nth(n), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE);
    after_attributes(p, n + usize::from(is_shared))
}

/// Whether the name at the cursor stands where a declaration has its own: `host` in
/// `const host = "a.dev"`, `f` in `function string f() { … }`.
fn at_declared_name(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && matches!(
            p.nth(1),
            SyntaxKind::EQ
                | SyntaxKind::COLON
                | SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACE
                | SyntaxKind::LT
        )
}
