//! A grammar-aware generator of Laros text: files of every kind, the snippets the parser's test
//! entries take, and flat token soup.
//!
//! Each piece is written from the productions of the Language specification (code, tags, markup
//! text, strings with holes, `style` blocks, design tokens, config). **A smooth text is well
//! formed: it parses with no error**, and `laros-syntax`'s `random_inputs` holds the parser to
//! that. So a form the grammar refuses is only ever written by a rough text ([`Writer::rough`]
//! and the rough half of each vocabulary). A smooth text is no working program: its names and
//! types are drawn at random.
//!
//! A rough text is the same text roughened: forms out of their place, spice scattered between
//! the pieces, closers dropped, and often the text cut short, so it ends inside an opening, a
//! comment or a string.
//!
//! Every choice is drawn from the [`Rng`] it's given, so a text is a pure function of its seed.

mod decls;
mod exprs;
mod few_tokens;
mod items;
mod markup;
mod sheets;
mod statements;
mod strings;
mod type_lists;
mod ui_decls;
mod words_after;
mod writer;

pub use self::few_tokens::few_tokens;
use self::statements::{Arms, Ctx};
use self::writer::Writer;
use super::Rng;
pub use super::smooth_words::{CONTEXTUAL_WORDS, OF_OTHER_LANGUAGES, TEST_WORDS};

/// What a generated file holds, which follows the kind its path gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// `*.lr`: types, functions, constants, tests.
    Ordinary,
    /// `*.server.lr`: exposed and exported functions with attributes.
    Server,
    /// `*.component.lr`: components with markup and styles.
    Component,
    /// `page.lr`: a page, with a head.
    Page,
    /// `layout.lr`: a layout around its children.
    Layout,
    /// `*.test.lr`: tests.
    Test,
    /// `*.store.lr`: a store.
    Store,
    /// `tokens.lr`: design tokens and themes.
    Tokens,
    /// `app.config.lr`: the config block.
    Config,
    /// Random fragments of every mode in a row, with no grammar at all.
    Soup,
}

impl Shape {
    /// Every shape.
    pub const ALL: [Self; 10] = [
        Self::Ordinary,
        Self::Server,
        Self::Component,
        Self::Page,
        Self::Layout,
        Self::Test,
        Self::Store,
        Self::Tokens,
        Self::Config,
        Self::Soup,
    ];
}

/// What the parser's test-only entry points take: a part of a file, not a whole one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Snippet {
    /// A body's statements.
    Body,
    /// Markup content, between an element's tags.
    Content,
    /// The entries of a `config` block.
    Config,
    /// The arms of a `match`.
    MatchArms,
}

/// How rough a generated text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roughness {
    /// How often, per thousand pieces, a piece of spice follows a piece.
    pub spice_per_mille: usize,
    /// How often, per thousand closers, a closer is left out.
    pub drop_per_mille: usize,
    /// Whether the text is cut short at the end.
    pub cut: bool,
}

impl Roughness {
    /// Well formed and whole: a text that parses with no error.
    pub const SMOOTH: Self = Self {
        spice_per_mille: 0,
        drop_per_mille: 0,
        cut: false,
    };

    /// A random roughness: three texts in ten smooth and whole, the rest spiced, some heavily,
    /// and about half of those cut short.
    pub fn random(rng: &mut Rng) -> Self {
        let (spice_per_mille, drop_per_mille) = match rng.below(10) {
            0..=2 => return Self::SMOOTH,
            3..=5 => (20, 10),
            6..=8 => (80, 40),
            _ => (250, 120),
        };
        Self {
            spice_per_mille,
            drop_per_mille,
            cut: rng.one_in(2),
        }
    }

    /// Whether nothing roughens the text: it's written from the grammar's own forms only.
    #[must_use]
    pub const fn is_smooth(self) -> bool {
        self.spice_per_mille == 0 && self.drop_per_mille == 0
    }
}

/// A file of `shape`, as rough as `roughness`.
pub fn source(rng: &mut Rng, shape: Shape, roughness: Roughness) -> String {
    let mut writer = Writer::new(rng, roughness);
    writer.file(shape);
    let text = writer.out;
    finish(rng, text, roughness)
}

/// A `snippet`, as rough as `roughness`.
pub fn snippet(rng: &mut Rng, snippet: Snippet, roughness: Roughness) -> String {
    let mut writer = Writer::new(rng, roughness);
    match snippet {
        Snippet::Body => {
            let ctx = *writer.rng.pick(&[Ctx::Function, Ctx::Ui]);
            writer.statements(4, ctx);
        }
        Snippet::Content => writer.content(4),
        Snippet::Config => writer.config_entries(3),
        Snippet::MatchArms => {
            let arms = *writer
                .rng
                .pick(&[Arms::Values, Arms::Statements, Arms::Markup]);
            writer.match_arms(3, arms);
        }
    }
    let text = writer.out;
    finish(rng, text, roughness)
}

fn finish(rng: &mut Rng, text: String, roughness: Roughness) -> String {
    if roughness.cut {
        cut_short(rng, &text)
    } else {
        text
    }
}

/// `text` cut short: at a random character boundary, or just after an opening (a tag's, a
/// string's, a comment's, a hole's or a bracket), so it ends inside it.
fn cut_short(rng: &mut Rng, text: &str) -> String {
    const OPENERS: &[&str] = &[
        "<", "</", "\"", "\"\"\"", "<!--", "@{", "${", "(", "{", "[", "@", "url(", "\\", "=",
    ];
    if rng.one_in(2) {
        let ends: Vec<usize> = OPENERS
            .iter()
            .flat_map(|opener| text.match_indices(opener).map(|(at, o)| at + o.len()))
            .collect();
        if !ends.is_empty() {
            let mut end = ends[rng.below(ends.len())];
            for _ in 0..rng.below(3) {
                end += text[end..].chars().next().map_or(0, char::len_utf8);
            }
            return text[..end].to_owned();
        }
    }
    let end = rng.char_boundary(text);
    text[..end].to_owned()
}
