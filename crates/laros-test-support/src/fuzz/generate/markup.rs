//! Tags, markup text, insertions and markup's control flow (Language specification → Markup).

use super::Writer;
use super::statements::{Arms, Ctx};
use crate::fuzz::smooth_words::{SMOOTH_ATTRS, SMOOTH_TAGS, SMOOTH_TEXT_WORDS};
use crate::fuzz::words::{ATTRS, TAGS, TEXT_WORDS, VOID_TAGS};

impl Writer<'_> {
    /// An element: a void one, a self-closing component, or a tag with content and its closing
    /// tag, now and then the wrong one in a rough text. In an index it's a name.
    pub(super) fn element(&mut self, depth: u32) {
        if self.in_index {
            let name = self.value_name();
            return self.text(name);
        }
        if depth == 0 || self.overfull() || self.rng.one_in(5) {
            let void = self.rng.one_in(2);
            let tag = if void {
                self.pick(VOID_TAGS)
            } else {
                self.pick(&["Card", "Card", "div", "is-land", "Theme"])
            };
            self.text("<");
            self.text(tag);
            self.attrs(tag, 0);
            // A void tag may close itself too, and so may any other.
            let closed_by_itself = !void || self.rng.one_in(4);
            self.close(if closed_by_itself { " />" } else { ">" });
            return;
        }
        let tag = self.pick(self.vocabulary(TAGS, SMOOTH_TAGS));
        self.text("<");
        self.text(tag);
        self.attrs(tag, depth);
        self.close(">");
        if self.rng.one_in(3) {
            self.indent += 1;
            self.newline();
            self.content(depth - 1);
            self.indent -= 1;
            self.newline();
        } else {
            self.content(depth - 1);
        }
        if tag == "Boundary" && self.rng.below(4) > 0 {
            self.content_before_a_catch(depth - 1);
            self.catch_block(depth - 1);
        }
        let closing = if self.rough(20) { self.pick(TAGS) } else { tag };
        self.close("</");
        self.text(closing);
        self.close(">");
    }

    /// Attributes of a tag, each name once. An `<img>` always has its `alt`.
    fn attrs(&mut self, tag: &str, depth: u32) {
        let mut written: Vec<&str> = Vec::new();
        if tag == "img" && !self.rough(6) {
            self.text(" alt=\"\"");
            written.push("alt");
        }
        for _ in 0..self.rng.below(4) {
            if self.rng.one_in(6) {
                // A hole in a quoted value, or a value that's one hole.
                let name = self.pick(&["data-label", "aria-current"]);
                if written.contains(&name) {
                    continue;
                }
                written.push(name);
                self.text(" ");
                self.text(name);
                if self.rng.one_in(2) {
                    self.text("=\"a ");
                    for _ in 0..self.rng.between(1, 2) {
                        self.on_one_line(|w| w.insertion(depth));
                        if !self.is_on_one_line() && self.rng.one_in(3) {
                            // A value in quotes may span lines.
                            self.newline();
                        }
                    }
                    self.close("\"");
                } else {
                    self.text("=");
                    self.insertion(depth);
                }
                continue;
            }
            let attr = self.pick(self.vocabulary(ATTRS, SMOOTH_ATTRS));
            let name = attr.split_once('=').map_or(attr, |(name, _)| name);
            if written.contains(&name) && !self.rough(4) {
                continue;
            }
            written.push(name);
            if !self.is_on_one_line() && self.rng.one_in(10) {
                self.indent += 1;
                self.newline();
                self.indent -= 1;
            } else {
                self.text(" ");
            }
            self.text(attr);
        }
        if !self.is_on_one_line() && self.rng.one_in(20) {
            self.newline();
        }
    }

    /// `@{ value }`, now and then with constants before the value.
    fn insertion(&mut self, depth: u32) {
        self.text("@{");
        if self.rng.one_in(8) {
            for i in 0..self.rng.between(1, 2) {
                self.start_line(i == 0);
                self.value_decl("", depth.min(1));
            }
            self.start_line(false);
            if self.rng.one_in(4) {
                let name = self.type_name();
                self.text(name);
                self.operators(depth.min(1));
            } else {
                self.value_statement(depth.min(1));
            }
            self.newline();
        } else {
            self.expr(depth.min(2));
        }
        self.close("}");
    }

    /// Markup content: text, elements, insertions, control flow and comments.
    pub(super) fn content(&mut self, depth: u32) {
        for _ in 0..self.rng.below(5) {
            if self.full() {
                break;
            }
            match self.rng.below(12) {
                0..=3 => {
                    let word = self.pick(self.vocabulary(TEXT_WORDS, SMOOTH_TEXT_WORDS));
                    self.text(word);
                    if self.rng.one_in(2) {
                        self.text(" ");
                    }
                }
                4 | 5 => self.element(depth),
                6 => self.insertion(depth),
                7..=9 if depth > 0 => self.markup_control(depth - 1),
                10 => self.comment(),
                _ => self.newline(),
            }
        }
    }

    /// `@if`, `@for` or `@match`: a block of code, or arms, inside markup.
    pub(super) fn markup_control(&mut self, depth: u32) {
        match self.rng.below(4) {
            0 | 1 => {
                self.text("@if ");
                self.condition(depth.min(2));
                self.statement_block(depth, Ctx::Branch);
                while self.rng.one_in(4) {
                    self.space_or_line_before_else();
                    self.markup_else();
                    // Rough code writes an `@` here now and then, which is refused and read past.
                    let head = if self.rough(4) { "@if " } else { "if " };
                    self.text(head);
                    self.condition(depth.min(2));
                    self.statement_block(depth, Ctx::Branch);
                }
                if self.rng.one_in(2) {
                    self.space_or_line_before_else();
                    self.markup_else();
                    self.statement_block(depth, Ctx::Branch);
                }
            }
            2 => {
                self.text("@for ");
                self.for_header(depth.min(1), true);
                self.statement_block(depth, Ctx::Branch);
            }
            _ => {
                self.text("@");
                self.match_expr(depth.min(2), Arms::Markup);
            }
        }
    }

    fn markup_else(&mut self) {
        let word = if self.rough(4) { "@else " } else { "else " };
        self.text(word);
    }

    /// The last child before a `@catch`: any kind, straight before it.
    fn content_before_a_catch(&mut self, depth: u32) {
        match self.rng.below(5) {
            0 => self.markup_control(depth),
            1 => self.element(depth),
            2 => {
                self.text("@{");
                self.value_before_a_word(depth);
                self.close("}");
            }
            3 => {
                let word = self.pick(self.vocabulary(TEXT_WORDS, SMOOTH_TEXT_WORDS));
                self.text(word);
            }
            _ => {}
        }
    }

    /// `@catch (err, ctx) { ... }`, the last child of a `<Boundary>`.
    fn catch_block(&mut self, depth: u32) {
        let head = self.pick(&[
            "@catch (err, ctx) ",
            "@catch (err, ctx) ",
            "@catch(e, _ctx) ",
        ]);
        self.text(head);
        self.statement_block(depth, Ctx::Branch);
    }

    /// `head { title: "..." }`, its fields with commas or on lines.
    pub(super) fn head_block(&mut self, depth: u32) {
        self.text("head ");
        let count = self.rng.between(1, 3);
        let field = |w: &mut Self| {
            if w.rng.one_in(6) {
                let tag = w.pick(&["meta", "link", "script"]);
                w.text(tag);
                return w.args(depth.min(1));
            }
            let field = w.pick(&["title", "description", "image", "canonical", "lang"]);
            w.text(field);
            w.text(": ");
            w.expr(depth.min(1));
        };
        if self.rng.one_in(2) {
            self.fields_block(count, field);
        } else {
            self.text("{ ");
            self.comma_list(count, |w, _| field(w));
            self.close(" }");
        }
    }
}
