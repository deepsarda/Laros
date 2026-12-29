//! What a browser makes of a piece of markup, found without the check: the markup is read here, written as a page for
//! each choice of its branches, and parsed. Then the finished tree is held against the one that's written.
//!
//! White space isn't compared. The parser moves some of it, like that of `<table><form> </form></table>`, and the
//! check leaves that alone.

use laros_hir::is_void_element;
use laros_parse_back::html::{Context, Event, NodeId, NodeKind, Tree, parse};

use crate::shown::misfits_of;
use crate::written_markup::{Piece, read_content, read_file};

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

/// Whether some choice of branches gives a page that a browser builds another way than `markup` is written. `None` if
/// it isn't markup that this can read.
pub(crate) fn differs(markup: &str) -> Option<bool> {
    Some(is_built_another_way(&read_content(markup)?))
}

/// The same for the declarations of a file, with everything written out that they use.
pub(crate) fn differs_in_file(file: &str) -> Option<bool> {
    let bodies = read_file(file)?;
    Some(bodies.iter().any(|body| is_built_another_way(body)))
}

fn is_built_another_way(pieces: &[Piece]) -> bool {
    let choices = choices(pieces);
    let mut tops = Vec::new();
    push_tops(pieces, &mut tops);
    tops.iter().any(|top| {
        (0..choices.min(CHOICES)).any(|choice| {
            let (page, written) = page(top, choice);
            let (finished, is_other) = finished(&page);
            is_other || finished != written
        })
    })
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
