//! What a component, a page, a layout and a store declare: state, `ref`, `mount` and `effect`,
//! and the declarations themselves (Language specification → Declarations → Values; Components,
//! pages and layouts; Stores).

use super::Writer;
use super::statements::Ctx;

impl Writer<'_> {
    /// A declaration that stands directly in a component's, a page's or a layout's body.
    pub(super) fn body_decl(&mut self, depth: u32) {
        match self.rng.below(12) {
            0..=5 => self.state(depth),
            6 => {
                let head = self.pick(&[
                    "ref dom.HTMLInputElement? ",
                    "ref dom.HTMLElement ",
                    "ref Chart? ",
                ]);
                self.text(head);
                let name = self.value_name();
                self.text(name);
            }
            7 | 8 => {
                self.value_decl("mount ", depth);
                self.cleanup(depth);
            }
            9 => {
                self.text("effect ");
                self.scope_block(depth, Ctx::Function);
                self.cleanup(depth);
            }
            _ => self.function(depth),
        }
    }

    fn cleanup(&mut self, depth: u32) {
        if self.rng.one_in(3) {
            self.cleanup_clause(depth);
        }
    }

    /// A value of a component, a page, a layout or a store.
    fn state(&mut self, depth: u32) {
        match self.rng.below(10) {
            0 => {
                self.text("source ");
                self.ty(1);
                self.text(" ");
                let name = self.value_name();
                self.text(name);
                self.text(" = sources.online()");
            }
            // A `url` field of a nullable type needs no starting value.
            1 => {
                self.text("url mut string? ");
                let name = self.value_name();
                self.text(name);
            }
            2 => self.value_decl("url mut ", depth.min(1)),
            3 => self.value_decl("local mut ", depth.min(1)),
            4 | 5 => self.value_decl("derived ", depth),
            6 | 7 => self.value_decl("mut ", depth),
            _ => self.value_decl("", depth),
        }
    }

    /// A value or a function of a store.
    pub(super) fn store_member(&mut self, depth: u32) {
        if self.rng.one_in(8) {
            self.text("@keepAtSignOut ");
            self.value_decl("local mut ", depth.min(1));
        } else if self.rng.one_in(3) {
            self.function(depth);
        } else {
            self.state(depth);
        }
    }

    pub(super) fn ui_decl(&mut self, keyword: &'static str, depth: u32) {
        if self.rng.one_in(3) {
            let attribute = self.pick(&["@shared ", "@client ", "@allow(longName, \"kept\") "]);
            self.text(attribute);
        }
        self.text(keyword);
        self.text(" ");
        let name = self.type_name();
        self.text(name);
        if keyword == "component" {
            self.type_params();
        }
        if keyword == "layout" && !self.rough(3) {
            self.text("(Markup children)");
        } else {
            self.params(depth);
        }
        self.clauses(keyword);
        self.text(" ");
        self.block(|w| w.ui_body(keyword, depth));
    }

    /// A body: `head` first and `style` last, each optional, and the statements between.
    fn ui_body(&mut self, keyword: &str, depth: u32) {
        let head = (keyword != "component" || self.rough(12)) && self.rng.one_in(2);
        if head {
            self.start_line(true);
            self.head_block(depth);
        }
        let statements = !head || self.rng.below(6) > 0;
        if statements {
            for i in 0..self.rng.between(1, 6) {
                if self.full() && i > 0 {
                    break;
                }
                self.start_line(i == 0 && !head);
                self.statement(depth, Ctx::Ui);
            }
        }
        if self.rng.one_in(3) {
            self.start_line(false);
            self.style_block(depth);
        }
    }

    pub(super) fn store(&mut self, depth: u32) {
        self.text("store ");
        let name = self.type_name();
        self.text(name);
        self.text(" ");
        self.block(|w| {
            w.start_line(true);
            w.text("mut string mode = \"light\"");
            for _ in 0..w.rng.below(4) {
                w.start_line(false);
                w.statement(depth, Ctx::Store);
            }
        });
    }
}
