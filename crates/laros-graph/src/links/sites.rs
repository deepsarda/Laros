//! The addresses inside the app that a body writes out (Language specification → Markup → Links).

use std::fmt;

use laros_base::{ArenaMap, Name};
use laros_diagnostics::BodyPart;
use laros_hir::visit::{BodyVisitor, walk_body, walk_element, walk_expr};
use laros_hir::{
    Attr, AttrPrefix, AttrValue, BinaryOp, Body, Element, ElementId, Expr, ExprId, Literal,
    MatchArmBody, Resolution, RouteSegment, StdId, StrPart,
};
use laros_types::{Ty, is_std, peel_pii, takes_an_address, takes_one_address};

use crate::body_graph::{Origin, TypedBody};

/// An address inside the app that's written out, like the `"/blog/@{slug}"` of `<a href="/blog/@{slug}">`. One of
/// another site isn't one, nor is a place on the same page, like `"#prices"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkSite {
    /// The one of the declaration's two bodies that it's in.
    pub part: BodyPart,
    pub origin: Origin,
    pub place: LinkPlace,
    /// What's between its `/`, up to a `?` or a `#`. Nothing for `"/"`, the start page.
    pub path: Box<[LinkSegment]>,
}

/// Where a link stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkPlace {
    /// In the `href` of an `<a>`.
    Href,
    /// In a `redirect(…)`.
    Redirect,
    /// In a `navigate(…)`.
    Navigate,
    /// Anywhere else, like an `src`, or a `Link` that's handed on.
    Other,
}

/// One part of a link's path, between two `/`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LinkSegment {
    /// It's written out: `blog`.
    Text(Name),
    /// It's one value, `@{slug}`, of this type.
    Value { ty: Ty, value: ExprId },
    /// `[slug]` in the target of a redirect: what the old address has there.
    OfOldAddress(RouteSegment),
    /// It has a value and something beside it, so it's a text that nobody knows yet: `post-@{…}`.
    Mixed(Name),
}

/// What stands for a value where a link is shown.
const VALUE: &str = "@{…}";

impl LinkSegment {
    /// What stands in front of the first value and behind the last one in the text of a [`Self::Mixed`].
    pub(super) fn around_values(text: &Name) -> (&str, &str) {
        let start = text.as_str().split(VALUE).next().unwrap_or_default();
        let end = text.as_str().rsplit(VALUE).next().unwrap_or_default();
        (start, end)
    }
}

impl fmt::Display for LinkSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(text) | Self::Mixed(text) => text.as_str(),
            Self::Value { .. } => VALUE,
            Self::OfOldAddress(folder) => return folder.fmt(f),
        })
    }
}

/// The links of the body `of`, which is the `part` of its declaration, in written order.
#[must_use]
pub fn link_sites(part: BodyPart, of: TypedBody<'_>) -> Vec<LinkSite> {
    let mut sites = Sites {
        part,
        of,
        places: ArenaMap::new(),
        found: Vec::new(),
    };
    walk_body(&mut sites, of.body);
    sites.found
}

struct Sites<'a> {
    part: BodyPart,
    of: TypedBody<'a>,
    /// Where a value stands, for each one that's in a place of its own. `None` for a text with several addresses.
    places: ArenaMap<ExprId, Option<LinkPlace>>,
    found: Vec<LinkSite>,
}

impl Sites<'_> {
    fn add(&mut self, origin: Origin, place: LinkPlace, parts: &[StrPart]) {
        let path = path_of(parts, |value| {
            let ty = self.of.types.expr_ty.get(value).cloned();
            ty.unwrap_or(Ty::Unknown)
        });
        self.found.extend(path.map(|path| LinkSite {
            part: self.part,
            origin,
            place,
            path,
        }));
    }

    /// Whether the attribute `at` of `element`, a text in quotes, is one address.
    fn is_link_in_quotes(&self, at: (ElementId, u32), element: &Element, attr: &Attr) -> bool {
        if element.is_component {
            return self.of.types.quoted_props.get(&at).is_some_and(is_link);
        }
        attr.prefix == AttrPrefix::Plain
            && takes_one_address(element.tag.as_str(), attr.name.as_str())
    }

    /// The place of what's handed to `callee`.
    fn place_in_call(&self, callee: ExprId) -> LinkPlace {
        match self.of.names.expr_resolutions.get(callee) {
            Some(&Resolution::Std(StdId::REDIRECT)) => LinkPlace::Redirect,
            Some(&Resolution::Std(StdId::NAVIGATE)) => LinkPlace::Navigate,
            _ => LinkPlace::Other,
        }
    }
}

impl BodyVisitor for Sites<'_> {
    fn visit_expr(&mut self, body: &Body, id: ExprId) {
        let place = self.places.get(id).copied();
        let place = place.unwrap_or(Some(LinkPlace::Other));
        let expr = &body.exprs[id];
        if let Some(place) = place
            && self.of.types.expr_ty.get(id).is_some_and(is_link)
        {
            if let Expr::Str { parts, .. } = expr {
                self.add(Origin::Expr(id), place, parts);
            } else if let Expr::Lit(Literal::String(text)) = expr {
                self.add(Origin::Expr(id), place, &[StrPart::Text(text.clone())]);
            }
        }
        if let Expr::Call { callee, args, .. } = expr {
            let place = self.place_in_call(*callee);
            for arg in args {
                self.places.insert(arg.value, Some(place));
            }
        }
        for choice in choices(expr) {
            self.places.insert(choice, place);
        }
        walk_expr(self, body, id);
    }

    fn visit_element(&mut self, body: &Body, id: ElementId) {
        let element = &body.elements[id];
        let tag = element.tag.as_str();
        for (at, attr) in (0..).zip(&element.attrs) {
            let name = attr.name.as_str();
            let place = match (tag, name) {
                ("a", "href") => LinkPlace::Href,
                _ => LinkPlace::Other,
            };
            match &attr.value {
                AttrValue::Value(value) => {
                    let is_several = !element.is_component
                        && takes_an_address(tag, name)
                        && !takes_one_address(tag, name);
                    self.places.insert(*value, (!is_several).then_some(place));
                }
                AttrValue::Text(text) if self.is_link_in_quotes((id, at), element, attr) => {
                    let parts = [StrPart::Text(text.clone())];
                    self.add(Origin::Attr(id, at), place, &parts);
                }
                AttrValue::TextWithHoles(parts)
                    if self.is_link_in_quotes((id, at), element, attr) =>
                {
                    self.add(Origin::Attr(id, at), place, parts);
                }
                AttrValue::Text(_)
                | AttrValue::TextWithHoles(_)
                | AttrValue::Bare
                | AttrValue::Missing => {}
            }
        }
        walk_element(self, body, id);
    }
}

fn is_link(ty: &Ty) -> bool {
    is_std(peel_pii(ty.behind_null()).0, StdId::LINK)
}

/// The values that `expr` picks one of: the sides of `next ?? "/"`, the branches of an `if` and the arms of a `match`.
fn choices(expr: &Expr) -> Vec<ExprId> {
    if let Expr::Binary { op, lhs, rhs } = expr
        && *op == BinaryOp::Nullish
    {
        vec![*lhs, *rhs]
    } else if let Expr::If {
        then_expr,
        else_expr,
        ..
    } = expr
    {
        vec![*then_expr, *else_expr]
    } else if let Expr::Match { arms, .. } = expr {
        let values = arms.iter().filter_map(|arm| match arm.body {
            MatchArmBody::Expr(value) => Some(value),
            MatchArmBody::Block(_) => None,
        });
        values.collect()
    } else {
        Vec::new()
    }
}

/// The path that `parts` write, if it leads to a place in the app. `type_of` says the type of a value in it.
pub(super) fn path_of(
    parts: &[StrPart],
    type_of: impl Fn(ExprId) -> Ty,
) -> Option<Box<[LinkSegment]>> {
    let Some(StrPart::Text(start)) = parts.first() else {
        return None;
    };
    // A browser skips the white space in front.
    let start = start.trim_start();
    if !start.starts_with('/') || start.starts_with("//") {
        return None;
    }
    let mut path = Vec::new();
    let mut segment = Written::default();
    'parts: for part in parts {
        let text = match part {
            StrPart::Text(text) => text,
            StrPart::Interp(value) => {
                segment.text.push_str(VALUE);
                segment.values.push((type_of(*value), *value));
                continue;
            }
        };
        for letter in text.chars() {
            match letter {
                '?' | '#' => break 'parts,
                '/' => path.extend(std::mem::take(&mut segment).finish()),
                letter => segment.text.push(letter),
            }
        }
    }
    path.extend(segment.finish());
    Some(path.into())
}

/// What's written between two `/`, with [`VALUE`] for each value.
#[derive(Default)]
struct Written {
    text: String,
    values: Vec<(Ty, ExprId)>,
}

impl Written {
    /// `None` where there's nothing, as behind the last `/` of `/blog/`.
    fn finish(mut self) -> Option<LinkSegment> {
        match (self.values.pop(), self.text.trim()) {
            (None, "") => None,
            (None, text) => Some(LinkSegment::Text(Name::new(&decoded(text)))),
            (Some((ty, value)), VALUE) => Some(LinkSegment::Value { ty, value }),
            (Some(_), text) => Some(LinkSegment::Mixed(Name::new(text))),
        }
    }
}

/// `text` with the character for each code like `%20`.
fn decoded(text: &str) -> String {
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let [first, behind @ ..] = rest {
        let code = match behind {
            [high, low, ..] if *first == b'%' => digit(*high).zip(digit(*low)),
            _ => None,
        };
        let byte = code.and_then(|(high, low)| u8::try_from(high * 16 + low).ok());
        bytes.push(byte.unwrap_or(*first));
        rest = if byte.is_some() { &rest[3..] } else { behind };
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
