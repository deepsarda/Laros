//! Whole files (Language specification → Modules → Imports, `File`): imports, then items of the
//! file's shape, now and then one of another shape in a rough text; and flat soup.

use super::statements::Ctx;
use super::{Shape, Writer};
use crate::fuzz::words::{BINARY_OPS, KEYWORDS, NUMBERS, REFUSED_OPS, SPICE, TAGS, VALUE_NAMES};

/// How deep statements and expressions nest in an item.
const DEPTH: u32 = 4;

impl Writer<'_> {
    /// A whole file of `shape`.
    pub(super) fn file(&mut self, shape: Shape) {
        if self.rng.one_in(30) {
            self.out.push('\u{feff}');
        }
        if shape == Shape::Soup {
            self.soup();
            return;
        }
        self.comment_above(3);
        if !matches!(shape, Shape::Tokens | Shape::Config) {
            for _ in 0..self.rng.below(4) {
                self.import();
                if self.rng.one_in(12) {
                    self.text(";");
                }
                self.newline();
            }
        }
        // A file may hold its imports alone, or nothing.
        if !matches!(shape, Shape::Tokens | Shape::Config) && self.rng.one_in(40) {
            return;
        }
        // A page's file declares one page, a layout's one layout, and the config file one
        // `config` block: what follows them is code.
        let rest = match shape {
            Shape::Page | Shape::Layout => Shape::Component,
            Shape::Ordinary
            | Shape::Server
            | Shape::Component
            | Shape::Test
            | Shape::Store
            | Shape::Tokens
            | Shape::Config
            | Shape::Soup => shape,
        };
        if self.rng.one_in(4) {
            self.constant_before_a_word(DEPTH);
            self.newline();
        }
        self.item(shape);
        while !self.full() && shape != Shape::Config {
            self.newline();
            if self.rng.one_in(3) {
                self.constant_before_a_word(DEPTH);
                self.newline();
                // Rare elsewhere: only a server file has one, now and then.
                if matches!(rest, Shape::Ordinary | Shape::Server) && self.rng.one_in(2) {
                    self.server_decl();
                    continue;
                }
            } else if self.rng.one_in(2) {
                self.newline();
            }
            self.item(rest);
        }
        if self.rng.below(4) > 0 {
            self.newline();
        }
    }

    fn import(&mut self) {
        let path = self.pick(self.vocabulary(
            &["\"./todos.server\"", "\"stripe\"", "\"\"", "\"./a b\""],
            &[
                "\"./todos.server\"",
                "\"~/lib/util\"",
                "\"../card.component\"",
                "\"stripe\"",
                "\"~/db/todos\"",
                "\"./hero.png\"",
                "\"openai/resources/chat/completions\"",
            ],
        ));
        self.text("import ");
        match self.rng.below(6) {
            0 => {
                let name = if self.rng.one_in(2) {
                    self.type_name()
                } else {
                    self.value_name()
                };
                self.text(name);
            }
            1 => {
                self.text("* as ");
                let name = self.value_name();
                self.text(name);
            }
            2 => return self.text("\"leaflet/dist/leaflet.css\""),
            _ => self.import_names(),
        }
        self.text(" from ");
        self.text(path);
    }

    fn import_names(&mut self) {
        self.text("{ ");
        let count = self.rng.between(1, 3);
        self.comma_list(count, |w, _| {
            if w.rng.one_in(10) {
                return w.text("\"$t\" as translate");
            }
            let name = if w.rng.one_in(2) {
                w.value_name()
            } else {
                w.type_name()
            };
            w.text(name);
            if w.rng.one_in(6) {
                w.text(" as ");
                let alias = w.value_name();
                w.text(alias);
            }
        });
        self.close(" }");
    }

    /// One top-level item, fitting `shape`, now and then one that doesn't in a rough text.
    fn item(&mut self, shape: Shape) {
        if self.rough(12) {
            let other = *self.rng.pick(&Shape::ALL[..9]);
            return self.shaped_item(other);
        }
        self.shaped_item(shape);
    }

    fn shaped_item(&mut self, shape: Shape) {
        self.comment_above(5);
        match shape {
            Shape::Ordinary | Shape::Soup => self.ordinary_item(),
            Shape::Server => match self.rng.below(6) {
                0 | 1 => self.ordinary_item(),
                2 => self.server_decl(),
                _ => {
                    self.attributes();
                    if self.rng.one_in(3) {
                        return self.exposed_function(DEPTH);
                    }
                    let head = self.pick(&["export ", ""]);
                    self.text(head);
                    self.function(DEPTH);
                }
            },
            Shape::Component => match self.rng.below(8) {
                0 | 1 => self.ordinary_item(),
                2 => self.setup_statement(),
                _ => {
                    let head = self.pick(&["", "", "export "]);
                    if head.is_empty() {
                        self.ui_decl("component", DEPTH);
                    } else {
                        self.text(head);
                        self.function(DEPTH);
                    }
                }
            },
            Shape::Page => self.ui_decl("page", DEPTH),
            Shape::Layout => self.ui_decl("layout", DEPTH),
            Shape::Test => {
                if self.rng.one_in(4) {
                    self.ordinary_item();
                } else {
                    self.test_block();
                }
            }
            Shape::Store => self.store(DEPTH),
            Shape::Tokens => self.tokens_block(),
            Shape::Config => self.config_block(DEPTH),
        }
    }

    fn ordinary_item(&mut self) {
        let kind = self.rng.below(12);
        // Any declaration takes attributes. A component writes its own.
        if kind < 10 && self.rng.one_in(10) {
            self.allow();
        }
        // What `export` may stand before: a function, a type or a value.
        if kind <= 6 && self.rng.one_in(4) {
            self.text("export ");
        }
        match kind {
            0..=2 => self.function(DEPTH),
            3 => self.record(),
            4 => self.union(),
            5 => self.value_decl("", DEPTH),
            6 => self.newtype(),
            7 => self.interface_or_impl(DEPTH),
            8 | 9 => self.test_block(),
            10 => self.ui_decl("component", DEPTH),
            _ if self.rough(1) => {
                let word = self.pick(KEYWORDS);
                self.text(word);
                self.text(" ");
                self.expr(DEPTH);
            }
            _ => self.function(DEPTH),
        }
    }

    /// The declarations of a server file, a `db/` file and a content file that aren't code.
    fn server_decl(&mut self) {
        // `messages` ships later, so it's an error for now (Other declarations, rule 9).
        if self.rough(6) {
            return self.messages();
        }
        let decl = self.pick(&[
            "tag Catalog",
            "tag Todos(@owner UserId owner)",
            "tag Todos(@owner UserId owner, string list)",
            "session Auth.Session",
            "cookie Theme? theme",
            "@maxAge(30d, renew: 1d) session SessionData",
            "@maxAge(365d) cookie Currency currency",
            "metric Counter<CheckoutLabels> checkouts",
            "collection BlogPost from \"content/blog/*.md\" ",
        ]);
        self.text(decl);
        if decl.starts_with("collection") {
            self.record_fields();
        }
    }

    /// `messages { ... }`: each message a name, its parameters, and its text.
    fn messages(&mut self) {
        self.text("messages ");
        let count = self.rng.below(4);
        self.block(|w| {
            for i in 0..count {
                w.start_line(i == 0);
                w.comment_above(8);
                let name = w.value_name();
                w.text(name);
                w.typed_names(0);
                w.text(" =");
                w.space_or_break();
                w.plain_string(1);
            }
        });
    }

    /// A call into a package, with calls on what it gives, or the setting of a field of its object,
    /// at the top level.
    fn setup_statement(&mut self) {
        let target = self.pick(&["Chart.register", "modelSettings.cache.dir", "Chart"]);
        self.text(target);
        if self.rng.one_in(6) {
            self.index(1);
            self.text(".dir");
        }
        if self.rng.one_in(2) {
            self.text(" = ");
            self.expr(1);
            return;
        }
        self.args(1);
        for _ in 0..self.rng.below(3) {
            for _ in 0..self.rng.below(3) {
                if self.rng.one_in(4) {
                    self.index(1);
                } else {
                    self.member(&["."]);
                }
            }
            self.args(1);
        }
    }

    fn test_block(&mut self) {
        self.text("test \"");
        let name = self.pick(self.vocabulary(
            &["counts todos", "shows @{x}", "é", ""],
            &["counts todos", "keeps the list while offline", "é"],
        ));
        self.text(name);
        self.close("\"");
        self.text(" ");
        self.in_test = true;
        self.scope_block(DEPTH, Ctx::Test);
        self.in_test = false;
    }

    /// Flat soup: fragments of every mode, with spaces and line breaks between some.
    fn soup(&mut self) {
        let count = self.rng.between(1, 80);
        for _ in 0..count {
            let pool: &'static [&'static str] = match self.rng.below(7) {
                0 => SPICE,
                1 => KEYWORDS,
                2 => VALUE_NAMES,
                3 => NUMBERS,
                4 => BINARY_OPS,
                5 => REFUSED_OPS,
                _ => TAGS,
            };
            let piece = self.pick(pool);
            self.out.push_str(piece);
            match self.rng.below(6) {
                0 => self.out.push(' '),
                1 => self.newline(),
                _ => {}
            }
        }
    }
}
