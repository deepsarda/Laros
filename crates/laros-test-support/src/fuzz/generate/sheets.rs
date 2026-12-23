//! What isn't code: `style` blocks with their CSS, design tokens, and the `config` block
//! (Language specification → Styles, and Declarations → Other declarations).

use super::Writer;
use crate::fuzz::smooth_words::{SMOOTH_CSS_VALUES, SMOOTH_TOKEN_VALUES};
use crate::fuzz::words::{CSS_PROPERTIES, CSS_SELECTORS, CSS_VALUES, TOKEN_VALUES};

impl Writer<'_> {
    pub(super) fn style_block(&mut self, depth: u32) {
        self.text("style ");
        self.block(|w| {
            for _ in 0..w.rng.between(1, 3) {
                w.newline();
                w.css_rule(depth.min(2));
            }
        });
    }

    fn css_rule(&mut self, depth: u32) {
        match self.rng.below(9) {
            0 if depth > 0 => {
                self.text("@media (max-width: 600px) ");
                self.block(|w| {
                    w.newline();
                    w.css_rule(depth - 1);
                });
            }
            1 => self.comment(),
            2 if self.rough(1) => self.text("// not a comment"),
            3 if self.rough(1) => self.text("/* nor this */"),
            _ => {
                let selector = self.pick(CSS_SELECTORS);
                self.text(selector);
                self.text(" ");
                self.block(|w| w.css_declarations(depth));
            }
        }
    }

    fn css_declarations(&mut self, depth: u32) {
        for _ in 0..self.rng.between(1, 3) {
            self.newline();
            if depth > 0 && self.rng.one_in(6) {
                self.css_rule(depth - 1);
                continue;
            }
            let property = self.pick(CSS_PROPERTIES);
            self.text(property);
            self.text(": ");
            for i in 0..self.rng.between(1, 2) {
                if i > 0 {
                    self.text(" ");
                }
                let value = self.pick(self.vocabulary(CSS_VALUES, SMOOTH_CSS_VALUES));
                self.text(value);
            }
            if !self.rough(5) {
                self.text(";");
            }
        }
    }

    /// `tokens { ... }` or `theme Dark { ... }`, groups of design tokens.
    pub(super) fn tokens_block(&mut self) {
        let head = self.pick(&["tokens ", "tokens ", "theme Dark ", "theme High "]);
        self.text(head);
        self.block(|w| {
            for i in 0..w.rng.between(1, 4) {
                w.start_line(i == 0);
                w.comment_above(8);
                w.token_group();
            }
        });
    }

    fn token_group(&mut self) {
        let group = self.pick(self.vocabulary(
            &["color", "space", "radius", "font", "shadow", "é"],
            &["color", "space", "radius", "font", "shadow"],
        ));
        self.text(group);
        self.text(" ");
        let token = |w: &mut Self| {
            let name = w.pick(w.vocabulary(
                &["sm", "md", "lg", "text", "accent", "1x"],
                &["sm", "md", "lg", "text", "accent"],
            ));
            w.text(name);
            w.text(": ");
            let value = w.pick(w.vocabulary(TOKEN_VALUES, SMOOTH_TOKEN_VALUES));
            w.text(value);
        };
        let count = self.rng.between(1, 3);
        if self.rng.one_in(3) {
            self.block(|w| {
                for i in 0..count {
                    w.start_line(i == 0);
                    token(w);
                }
            });
        } else {
            self.text("{ ");
            self.comma_list(count, |w, _| token(w));
            self.close(" }");
        }
    }

    pub(super) fn config_block(&mut self, depth: u32) {
        self.text("config ");
        self.block(|w| w.config_entries(depth));
    }

    /// The entries of a `config` block, each on its own line.
    pub(super) fn config_entries(&mut self, depth: u32) {
        for i in 0..self.rng.between(1, 4) {
            self.start_line(i == 0);
            self.comment_above(8);
            match self.rng.below(6) {
                0 => self.text("name: \"shop\""),
                1 => self.text("target: Static"),
                2 => {
                    self.text("redirects ");
                    self.block(|w| {
                        w.newline();
                        w.text("\"/old-blog/[slug]\": \"/blog/[slug]\"");
                    });
                }
                3 => self.config_env(depth),
                4 => {
                    self.text("security ");
                    self.block(|w| {
                        w.newline();
                        let name = w.value_name();
                        w.text(name);
                        w.text(": ");
                        w.expr(depth.min(1));
                    });
                }
                _ => {
                    let name = self.value_name();
                    self.text(name);
                    self.text(": ");
                    self.expr(depth.min(1));
                }
            }
        }
    }

    /// The `env` block: the environment variables the app reads.
    fn config_env(&mut self, depth: u32) {
        self.text("env ");
        self.block(|w| {
            for i in 0..w.rng.between(1, 3) {
                w.start_line(i == 0);
                match w.rng.below(4) {
                    0 => w.text("@masked string stripeKey"),
                    1 => w.text("public string siteName"),
                    2 => w.text("string? sentryDsn"),
                    _ => {
                        w.text("number retries = ");
                        w.expr(depth.min(1));
                    }
                }
            }
        });
    }
}
