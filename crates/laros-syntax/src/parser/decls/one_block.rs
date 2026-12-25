//! The files that hold everything in one block: `app.config.lr` its settings in `config { … }`, and
//! `tokens.lr` its design tokens in `tokens { … }` (Language specification → Modules → File kinds).
//!
//! Whatever else stands at the top is one error for the file: what other tools write in their config
//! files, settings with no block around them, a helper, or a second block. So nothing here knows any of
//! those forms. What stands there is read as far as the next item the file may have, and only the names
//! that it seems to declare are kept, since the block may use them.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::decls::dispatch;
use crate::parser::decls::names::parse_name_def;
use crate::parser::stmt::{KeywordPlace, read_misspelled_keyword};
use crate::parser::{Parser, note};

/// The block of such a file, and what was read of the file so far.
pub(super) struct OneBlock {
    word: &'static str,
    /// The declarations that may stand beside it, by their first words.
    beside: &'static [&'static str],
    /// What it holds.
    holds: NoteId,
    /// What to write in place of what stands outside it.
    write_like: NoteId,
    /// What to do with a second one.
    put_in_first: NoteId,
    seen: bool,
    said: bool,
}

impl OneBlock {
    /// The block of the file that `p` reads, if the file holds everything in one.
    pub(super) fn of_file(p: &Parser<'_>) -> Option<Self> {
        let (word, beside, [holds, write_like, put_in_first]) = match p.file().file_name() {
            "app.config.lr" => (
                "config",
                &["test"][..],
                [
                    NoteId::SettingsInConfig,
                    NoteId::WriteSettingsLike,
                    NoteId::PutSettingsInTheFirst,
                ],
            ),
            "tokens.lr" => (
                "tokens",
                &["theme", "test"][..],
                [
                    NoteId::TokensInTokens,
                    NoteId::WriteTokensLike,
                    NoteId::PutTokensInTheFirst,
                ],
            ),
            _ => return None,
        };
        Some(Self {
            word,
            beside,
            holds,
            write_like,
            put_in_first,
            seen: false,
            said: false,
        })
    }

    /// Reads what stands at the cursor and has no place in the file, up to what has one, as one error
    /// node. Returns whether there was any.
    pub(super) fn skip_what_stands_outside(&mut self, p: &mut Parser<'_>) -> bool {
        if !self.may_stand(p) {
            let from = p.checkpoint();
            read_misspelled_keyword(p, KeywordPlace::Declaration);
            self.said |= p.found_mistake_since(from);
        }
        let is_block = self.at_block(p);
        let is_second = is_block && self.seen;
        self.seen |= is_block;
        if self.may_stand(p) && !is_second {
            return false;
        }
        if !self.said {
            self.said = true;
            let fix = if is_second {
                self.put_in_first
            } else {
                self.write_like
            };
            let args = [note(self.holds), Arg::Text(self.word.into()), note(fix)];
            p.error_here(Code::S190, args);
        }
        let above = p
            .last_token_range()
            .map_or(TextSize::new(0), |token| token.end());
        let first = p.current_range().end();
        let err = p.start();
        let mut open = 0_u32;
        let mut starts_line = true;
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
            // In braces, an attribute is that of what they hold, as in an `env` with no `config`.
            if starts_line && self.may_stand(p) && (open == 0 || !p.at(SyntaxKind::AT)) {
                break;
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

    /// Whether an item that the file may have starts at the cursor.
    fn may_stand(&self, p: &mut Parser<'_>) -> bool {
        match p.current() {
            SyntaxKind::AT => true, // the attributes of an item, which has its own error
            SyntaxKind::KW_IMPORT => p.nth(1) != SyntaxKind::L_PAREN,
            _ => self.at_block(p) || self.beside.iter().any(|word| at_item(p, word)),
        }
    }

    fn at_block(&self, p: &mut Parser<'_>) -> bool {
        at_item(p, self.word)
    }
}

/// Whether the declaration that `word` starts stands at the cursor, after an `export` too, which has its
/// own error. `config: { … }` and `test = 1` are none.
fn at_item(p: &mut Parser<'_>, word: &str) -> bool {
    let n = usize::from(p.at(SyntaxKind::KW_EXPORT) || p.at(SyntaxKind::KW_EXPOSE));
    p.nth_text(n) == word
        && dispatch::decl_word_at(p, n).is_some()
        && p.nth(n + 1) != SyntaxKind::COLON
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
