//! What a browser makes of a piece of markup, found without the check: the markup is read here, written as a page for
//! each choice of its branches, and parsed. Then the finished tree is held against the one that's written.
//!
//! White space isn't compared. The parser moves some of it, like that of `<table><form> </form></table>`, and the
//! check leaves that alone.

use laros_hir::is_void_element;
use laros_parse_back::html::{Context, Event, NodeId, NodeKind, Tree, parse};

use crate::shown::misfits_of;

/// The elements that only SVG has, of those that the tests write.
const SVG: &[&str] = &[
    "svg",
    "g",
    "circle",
    "rect",
    "path",
    "foreignObject",
    "image",
    "defs",
];

/// The elements that take after the one around them.
const EITHER: &[&str] = &["a", "title"];

/// How many choices are tried of markup with many branches.
const CHOICES: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Element {
        name: String,
        /// As they're written.
        attrs: String,
        children: Vec<Piece>,
    },
    Text,
    Space,
    /// Markup that isn't written here. A comment stands in its place, as in the pages that Laros writes.
    Placeholder,
    /// What each branch shows. A page has one of them.
    Branch(Vec<Vec<Piece>>),
}

/// Whether some choice of branches gives a page that a browser builds another way than `markup` is written. `None` if
/// it isn't markup that this can read.
pub(crate) fn differs(markup: &str) -> Option<bool> {
    let pieces = Reader { rest: markup }.all()?;
    let choices = choices(&pieces);
    let mut tops = Vec::new();
    push_tops(&pieces, &mut tops);
    Some(tops.iter().any(|top| {
        (0..choices.min(CHOICES)).any(|choice| {
            let (page, written) = page(top, choice);
            let (finished, is_other) = finished(&page);
            is_other || finished != written
        })
    }))
}

/// How many pages the pieces can become.
fn choices(pieces: &[Piece]) -> usize {
    let each = pieces.iter().map(|piece| match piece {
        Piece::Element { children, .. } => choices(children),
        Piece::Text | Piece::Space | Piece::Placeholder => 1,
        Piece::Branch(options) => {
            let inside = options.iter().map(|option| choices(option));
            inside.fold(options.len(), usize::saturating_mul)
        }
    });
    each.fold(1, usize::saturating_mul)
}

/// What a component shows at its top. Each of them is a page of its own here, in the elements it needs around it.
fn push_tops<'p>(pieces: &'p [Piece], tops: &mut Vec<&'p Piece>) {
    for piece in pieces {
        match piece {
            Piece::Branch(options) => options.iter().for_each(|option| push_tops(option, tops)),
            Piece::Element { .. } | Piece::Text | Piece::Space | Piece::Placeholder => {
                tops.push(piece)
            }
        }
    }
}

fn needed_around(top: &Piece) -> &'static [&'static str] {
    let Piece::Element { name, .. } = top else {
        return &[];
    };
    match name.as_str() {
        "tr" => &["table", "tbody"],
        "td" | "th" => &["table", "tbody", "tr"],
        "tbody" | "thead" | "tfoot" | "caption" | "colgroup" => &["table"],
        "col" => &["table", "colgroup"],
        _ if needs_svg(top) => &["svg"],
        _ => &[],
    }
}

fn needs_svg(piece: &Piece) -> bool {
    match piece {
        Piece::Element { name, children, .. } => {
            let name = name.as_str();
            let is_either = EITHER.contains(&name);
            name != "svg" && (SVG.contains(&name) || is_either && children.iter().any(needs_svg))
        }
        Piece::Branch(options) => options.iter().flatten().any(needs_svg),
        Piece::Text | Piece::Space | Piece::Placeholder => false,
    }
}

/// The page of the choice with this number, and its tree as it's written.
fn page(top: &Piece, choice: usize) -> (String, String) {
    let mut printer = Printer {
        page: String::new(),
        written: String::new(),
        choice,
    };
    let around = needed_around(top);
    for name in around {
        printer.page += &format!("<{name}>");
        printer.written += &opened(name, SVG.contains(name));
    }
    printer.piece(top);
    for name in around.iter().rev() {
        printer.page += &format!("</{name}>");
        printer.written += ")";
    }
    (printer.page, printer.written)
}

struct Printer {
    page: String,
    written: String,
    /// The choices that are left, as one number: the next branch takes its remainder.
    choice: usize,
}

impl Printer {
    fn piece(&mut self, piece: &Piece) {
        match piece {
            Piece::Element {
                name,
                attrs,
                children,
            } => {
                self.page += &format!("<{name}{attrs}>");
                self.written += &opened(name, SVG.contains(&name.as_str()));
                children.iter().for_each(|child| self.piece(child));
                if !is_void_element(name) {
                    self.page += &format!("</{name}>");
                }
                self.written += ")";
            }
            Piece::Text => {
                self.page += "x";
                self.written += "x";
            }
            Piece::Space => self.page += " ",
            Piece::Placeholder => {
                self.page += "<!---->";
                self.written += "*";
            }
            Piece::Branch(options) => {
                let chosen = &options[self.choice % options.len()];
                self.choice /= options.len();
                chosen.iter().for_each(|piece| self.piece(piece));
            }
        }
    }
}

fn opened(name: &str, is_svg: bool) -> String {
    let kind = if is_svg && !EITHER.contains(&name) {
        "svg "
    } else {
        ""
    };
    format!("({kind}{name} ")
}

/// The tree that a browser builds of `page`, and whether an element of it became something else than an element that
/// holds what's written in it.
fn finished(page: &str) -> (String, bool) {
    let mut is_other = false;
    let mut filled: Vec<NodeId> = Vec::new();
    let tree = parse(page, Context::Html("body"), |_, event| match event {
        Event::ShadowRoot(_) => is_other = true,
        Event::Filled(node) => filled.push(node),
        Event::Placed { .. } | Event::Text { .. } => {}
    });
    let mut out = String::new();
    let [root] = tree.children(Tree::DOCUMENT) else {
        panic!("one root: {tree:?}");
    };
    print_children(&tree, *root, &mut out);
    let holds_something = |&node: &NodeId| {
        let mut inside = String::new();
        print_children(&tree, node, &mut inside);
        !inside.is_empty()
    };
    (out, is_other || filled.iter().any(holds_something))
}

fn print_children(tree: &Tree, node: NodeId, out: &mut String) {
    for &child in tree.children(node) {
        match tree.kind(child) {
            NodeKind::Element(element) => {
                *out += &opened(element.name(), element.is_svg());
                print_children(tree, child, out);
                *out += ")";
            }
            NodeKind::Text(text) => out.extend(text.chars().filter(|ch| !ch.is_ascii_whitespace())),
            NodeKind::Comment(_) => *out += "*",
            NodeKind::Document => {}
        }
    }
}

/// Reads the markup that the tests write: elements, text, `@{x}`, `@{children}`, `@if`, `@for` and `@match`.
struct Reader<'t> {
    rest: &'t str,
}

impl<'t> Reader<'t> {
    fn all(mut self) -> Option<Vec<Piece>> {
        let pieces = self.lines()?;
        self.rest.is_empty().then_some(pieces)
    }

    fn eat(&mut self, text: &str) -> Option<()> {
        self.rest = self.rest.strip_prefix(text)?;
        Some(())
    }

    /// Everything before `end`, which is read too.
    fn until(&mut self, end: &str) -> Option<&'t str> {
        let (before, rest) = self.rest.split_once(end)?;
        self.rest = rest;
        Some(before)
    }

    /// Markup where code stands, up to a `}` or the end.
    fn lines(&mut self) -> Option<Vec<Piece>> {
        let mut pieces = Vec::new();
        loop {
            self.rest = self.rest.trim_start_matches([' ', '\n', ';']);
            if self.rest.is_empty() || self.rest.starts_with('}') {
                return Some(pieces);
            }
            let is_tag = self.rest.starts_with('<');
            pieces.push(if is_tag {
                self.element()?
            } else {
                self.branch()?
            });
        }
    }

    /// `{ … }`, with the space before it.
    fn block(&mut self) -> Option<Vec<Piece>> {
        self.rest = self.rest.trim_start();
        self.eat("{")?;
        let pieces = self.lines()?;
        self.eat("}")?;
        Some(pieces)
    }

    /// From behind the `@`, which only content has.
    fn branch(&mut self) -> Option<Piece> {
        if self.eat("if (").is_some() {
            self.until(")")?;
            let mut options = vec![self.block()?];
            let has_else = self.rest.trim_start().strip_prefix("else");
            if let Some(rest) = has_else {
                self.rest = rest.trim_start();
                if self.rest.starts_with("if (") {
                    options.push(vec![self.branch()?]);
                } else {
                    options.push(self.block()?);
                }
            } else {
                options.push(Vec::new());
            }
            Some(Piece::Branch(options))
        } else if self.eat("for (").is_some() {
            self.until(")")?;
            let row = self.block()?;
            let twice = [row.clone(), row.clone()].concat();
            Some(Piece::Branch(vec![Vec::new(), row, twice]))
        } else {
            self.eat("match (")?;
            self.until(")")?;
            self.rest = self.rest.trim_start();
            self.eat("{")?;
            let mut arms = Vec::new();
            loop {
                self.rest = self.rest.trim_start_matches([' ', '\n', ';']);
                if self.eat("}").is_some() {
                    return Some(Piece::Branch(arms));
                }
                self.until("=>")?;
                self.rest = self.rest.trim_start();
                let is_tag = self.rest.starts_with('<');
                arms.push(if is_tag {
                    vec![self.element()?]
                } else {
                    self.block()?
                });
            }
        }
    }

    fn element(&mut self) -> Option<Piece> {
        self.eat("<")?;
        let tag = self.until(">")?;
        let (tag, closes_itself) = match tag.strip_suffix('/') {
            Some(tag) => (tag.trim_end(), true),
            None => (tag, false),
        };
        let name = tag.split(' ').next()?;
        if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric()) {
            return None;
        }
        let children = if closes_itself || is_void_element(name) {
            Vec::new()
        } else {
            self.content(name)?
        };
        // What `infer` says of a component's tag isn't known here, only that it's one.
        if name.starts_with(char::is_uppercase) {
            return children.is_empty().then_some(Piece::Placeholder);
        }
        Some(Piece::Element {
            name: name.to_owned(),
            attrs: tag[name.len()..].to_owned(),
            children,
        })
    }

    /// The content of an element, and its closing tag.
    fn content(&mut self, name: &str) -> Option<Vec<Piece>> {
        let mut pieces = Vec::new();
        loop {
            if self.eat("</").is_some() {
                return (self.until(">")? == name).then_some(pieces);
            }
            if self.rest.starts_with('<') {
                pieces.push(self.element()?);
            } else if self.eat("@{").is_some() {
                let value = self.until("}")?;
                let is_markup = matches!(value, "children" | "html");
                pieces.push(if is_markup {
                    Piece::Placeholder
                } else {
                    Piece::Text
                });
            } else if self.eat("@").is_some() {
                pieces.push(self.branch()?);
            } else {
                let end = self.rest.find(['<', '@', '{', '}'])?;
                let (text, rest) = self.rest.split_at(end);
                if text.is_empty() {
                    return None;
                }
                self.rest = rest;
                let is_blank = text.chars().all(|ch| ch.is_ascii_whitespace());
                pieces.push(if is_blank { Piece::Space } else { Piece::Text });
            }
        }
    }
}

/// A mistake, its misfits, and the correct markup that looks most like it. Each markup is the content of a component.
pub(crate) type Row<'t> = (&'t str, &'t [&'t str], &'t str);

/// Checks the misfits of each mistake, that the correct markup has none, and that a browser says the same of both.
pub(crate) fn assert_rows(rows: &[Row<'_>]) {
    let mut wrong = String::new();
    for &(mistake, expected, _) in rows {
        let found = misfits_of(mistake);
        if found != expected {
            wrong += &format!("{mistake}\n  has {found:#?},\n  not {expected:#?}\n");
        }
        if differs(mistake) != Some(true) {
            wrong += &format!("{mistake}\n  is built as it's written\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
    assert_fits(rows.iter().map(|&(_, _, right)| right));
}

/// Checks that none of the markups has a misfit, and that a browser builds each as it's written.
pub(crate) fn assert_fits<'t>(rows: impl IntoIterator<Item = &'t str>) {
    let mut wrong = String::new();
    for right in rows {
        let found = misfits_of(right);
        if !found.is_empty() {
            wrong += &format!("{right}\n  has {found:#?}\n");
        }
        if differs(right) != Some(false) {
            wrong += &format!("{right}\n  is built another way than it's written\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}
