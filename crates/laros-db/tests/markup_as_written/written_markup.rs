//! Reads the markup that the tests write: elements, text, values, `@if`, `@for`, `@match` and `<Boundary>`. A component,
//! a function and a constant whose text is at hand are written out where they're used, with what they're handed in it.

use std::collections::BTreeMap;

use laros_hir::is_void_element;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Piece {
    Element {
        name: String,
        /// The quoted ones, as they're written.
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

/// The content of a component.
pub(crate) fn read_content(markup: &str) -> Option<Vec<Piece>> {
    let bodies = BTreeMap::new();
    Reader {
        rest: markup,
        bodies: &bodies,
        named: BTreeMap::new(),
        depth: 0,
    }
    .all()
}

/// What each component and each function of `file` shows, with everything written out that it uses. Each declaration
/// begins at the start of a line, and ends with a `}` there.
pub(crate) fn read_file(file: &str) -> Option<Vec<Vec<Piece>>> {
    let bodies: BTreeMap<&str, Declared<'_>> = file.split("\n}\n").filter_map(declared).collect();
    bodies
        .values()
        .map(|body| {
            let unknown = body.markup_params();
            let named = unknown.map(|name| (name, vec![Piece::Placeholder]));
            body.shown(&bodies, named.collect(), 0)
        })
        .collect()
}

/// How often a body is written out inside itself.
const DEPTH: usize = 3;

struct Declared<'t> {
    params: &'t str,
    markup: &'t str,
}

/// The last declaration in `text`, which goes up to the end of its body.
fn declared(text: &str) -> Option<(&str, Declared<'_>)> {
    let is_start = |at: usize| at == 0 || text[..at].ends_with('\n');
    let kinds = ["component ", "function Markup "];
    let starts = kinds.iter().flat_map(|kind| {
        let of_kind = text.match_indices(kind).filter(|&(at, _)| is_start(at));
        of_kind.map(|(at, kind)| (at, at + kind.len()))
    });
    let (_, start) = starts.max()?;
    let (header, markup) = text[start..].split_once("{\n")?;
    let (name, params) = header.split_once('(').unwrap_or((header.trim_end(), ""));
    Some((name, Declared { params, markup }))
}

impl<'t> Declared<'t> {
    /// Its parameters that take markup, or a function that gives some.
    fn markup_params(&self) -> impl Iterator<Item = &'t str> {
        let params = self.params.trim_end_matches([' ', ')']).split(", ");
        params
            .filter(|param| param.contains("Markup"))
            .filter_map(|param| param.split(" = ").next()?.split(' ').next_back())
    }

    fn shown(
        &self,
        bodies: &BTreeMap<&'t str, Declared<'t>>,
        named: Named<'t>,
        depth: usize,
    ) -> Option<Vec<Piece>> {
        if depth > DEPTH {
            return Some(Vec::new());
        }
        Reader {
            rest: self.markup,
            bodies,
            named,
            depth,
        }
        .all()
    }
}

/// The constants, the local functions and the parameters that hold markup.
type Named<'t> = BTreeMap<&'t str, Vec<Piece>>;

struct Reader<'t, 'b> {
    rest: &'t str,
    bodies: &'b BTreeMap<&'t str, Declared<'t>>,
    named: Named<'t>,
    /// How many bodies this one is in.
    depth: usize,
}

impl<'t> Reader<'t, '_> {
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

    /// A name, and what's behind it stays.
    fn name(&mut self) -> &'t str {
        let is_in_name = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-');
        let end = self.rest.find(|ch| !is_in_name(ch));
        let (name, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        name
    }

    /// Markup where code stands, up to a `}` or the end.
    fn lines(&mut self) -> Option<Vec<Piece>> {
        let mut pieces = Vec::new();
        loop {
            self.rest = self.rest.trim_start_matches([' ', '\n', ';']);
            if self.rest.is_empty() || self.rest.starts_with('}') {
                return Some(pieces);
            }
            let is_branch = ["if (", "for (", "match ("].map(|word| self.rest.starts_with(word));
            // A `derived` one shows the same.
            let _ = self.eat("derived ");
            if self.eat("Markup ").is_some() {
                let name = self.until(" = ")?;
                let value = self.value()?;
                self.named.insert(name, vec![value]);
            } else if self.eat("function Markup ").is_some() {
                let name = self.until("(")?;
                self.until(")")?;
                let shown = self.block()?;
                self.named.insert(name, shown);
            } else if is_branch.contains(&true) {
                pieces.push(self.branch()?);
            } else {
                // What a function gives back is what it shows.
                let _ = self.eat("return ");
                pieces.push(self.value()?);
            }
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
        } else if self.eat("catch (").is_some() {
            self.until(")")?;
            Some(Piece::Branch(vec![self.block()?]))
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

    /// A value that may be markup: an element, a name, a call, a function that gives markup, an `if`, or two with a
    /// `??`.
    fn value(&mut self) -> Option<Piece> {
        let value = if self.rest.starts_with('<') {
            self.element()?
        } else if self.eat("\"").is_some() {
            self.until("\"")?;
            Piece::Text
        } else if self.eat("(").is_some() {
            self.until(") => ")?;
            self.value()?
        } else if self.eat("if (").is_some() {
            self.until(") ")?;
            let when_true = self.value()?;
            self.eat(" else ")?;
            Piece::Branch(vec![vec![when_true], vec![self.value()?]])
        } else {
            let name = self.name();
            if name.is_empty() {
                return None;
            }
            let arguments = if self.eat("(").is_some() {
                Some(self.arguments()?)
            } else {
                None
            };
            self.what_shows(name, arguments.unwrap_or_default())?
        };
        if self.eat(" ?? ").is_some() {
            let default = self.value()?;
            return Some(Piece::Branch(vec![vec![value], vec![default]]));
        }
        Some(value)
    }

    fn arguments(&mut self) -> Option<Vec<Piece>> {
        let mut arguments = Vec::new();
        while self.eat(")").is_none() {
            arguments.push(self.value()?);
            let _ = self.eat(", ");
        }
        Some(arguments)
    }

    fn what_shows(&self, name: &str, arguments: Vec<Piece>) -> Option<Piece> {
        if let Some(markup) = self.named.get(name) {
            return Some(Piece::Branch(vec![markup.clone()]));
        }
        if let Some(function) = self.bodies.get(name) {
            let params = function.params.trim_end_matches([' ', ')']).split(", ");
            let names = params.filter_map(|param| param.split(' ').next_back());
            let named = names.zip(arguments.into_iter().map(|piece| vec![piece]));
            let shown = function.shown(self.bodies, named.collect(), self.depth + 1)?;
            return Some(Piece::Branch(vec![shown]));
        }
        Some(match name {
            "children" | "html" => Piece::Placeholder,
            "nothing" | "null" => Piece::Branch(vec![Vec::new()]),
            _ => Piece::Text,
        })
    }

    fn element(&mut self) -> Option<Piece> {
        self.eat("<")?;
        let name = self.name();
        if name.is_empty() {
            return None;
        }
        let mut attrs = String::new();
        let mut handed = Named::new();
        let closes_itself = loop {
            self.rest = self.rest.trim_start_matches([' ', '\n']);
            if self.eat("/>").is_some() {
                break true;
            } else if self.eat(">").is_some() {
                break false;
            }
            let attr = self.name_of_an_attribute()?;
            if self.eat("=\"").is_some() {
                attrs += &format!(" {attr}=\"{}\"", self.until("\"")?);
            } else if self.eat("=@{").is_some() {
                // A handler, or a value of any kind. Only markup matters.
                let is_handler = attr.starts_with("on:");
                if is_handler {
                    self.until("}")?;
                } else {
                    handed.insert(attr, vec![self.value()?]);
                    self.eat("}")?;
                }
            } else {
                attrs += &format!(" {attr}");
            }
        };
        let mut children = if closes_itself || is_void_element(name) {
            Vec::new()
        } else {
            self.content(name)?
        };
        let name = match name {
            "Modal" => "dialog",
            "Image" => "img",
            _ => name,
        };
        if !name.starts_with(char::is_uppercase) {
            let name = name.to_owned();
            return Some(Piece::Element {
                name,
                attrs,
                children,
            });
        }
        if name == "Boundary" {
            return Some(Piece::Branch(vec![children]));
        }
        let Some(body) = self.bodies.get(name) else {
            // What `infer` says of a component's tag isn't known here, only that it's one.
            return children.is_empty().then_some(Piece::Placeholder);
        };
        let of_a_slot = |param: &str| {
            let name = format!(" {param}");
            move |piece: &Piece| matches!(piece, Piece::Element { name: tag, attrs, .. } if tag == "slot" && *attrs == name)
        };
        for param in body.markup_params() {
            let slot = children.iter().position(of_a_slot(param));
            if let Some(slot) = slot
                && let Piece::Element { children, .. } = children.remove(slot)
            {
                handed.insert(param, children);
            }
        }
        // One that's left off is `null`.
        for param in body.markup_params() {
            handed.entry(param).or_default();
        }
        if !children.is_empty() {
            handed.insert("children", children);
        }
        let shown = body.shown(self.bodies, handed, self.depth + 1)?;
        Some(Piece::Branch(vec![shown]))
    }

    fn name_of_an_attribute(&mut self) -> Option<&'t str> {
        let end = self.rest.find(['=', ' ', '>', '/', '\n'])?;
        let (name, rest) = self.rest.split_at(end);
        self.rest = rest;
        (!name.is_empty()).then_some(name)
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
                pieces.push(self.value()?);
                self.eat("}")?;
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
