//! The lint `keyInSource`: a text with the shape of a live key of a well-known service (API reference → 20.3
//! Diagnostics, Lints).

use laros_diagnostics::messages::L003;
use laros_diagnostics::{Anchor, Arg, BodyNode, BodyRef, Diagnostic, ItemPart};
use laros_hir::{AttrValue, Body, Expr, Literal, StrPart};

/// The shapes, as data: how a key begins, how many letters and digits follow at least, and what it is.
const SHAPES: &[(&str, usize, &str)] = &[
    ("sk_live_", 8, "a live Stripe key"),
    ("rk_live_", 8, "a live Stripe key"),
    ("AKIA", 16, "an AWS access key"),
    ("ghp_", 36, "a GitHub token"),
    ("github_pat_", 22, "a GitHub token"),
];

/// What the key in `text` is, if it has one.
fn key_in(text: &str) -> Option<&'static str> {
    if let Some((_, block)) = text.split_once("-----BEGIN ")
        && block
            .split_once("-----")
            .is_some_and(|(kind, _)| kind.ends_with("PRIVATE KEY"))
    {
        return Some("a private key");
    }
    let is_of_a_key = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let found = SHAPES.iter().find(|&&(start, length, _)| {
        text.match_indices(start).any(|(at, _)| {
            let rest = &text[at + start.len()..];
            !text[..at].ends_with(is_of_a_key)
                && rest.chars().take_while(|&c| is_of_a_key(c)).count() >= length
        })
    });
    found.map(|&(_, _, key)| key)
}

/// A warning for each text of `body` that has a key in it: a text in code, and the text of an attribute.
#[must_use]
pub fn keys_in_source(body: &Body, body_ref: &BodyRef) -> Vec<Diagnostic> {
    let in_parts = |parts: &[StrPart]| {
        parts.iter().find_map(|part| {
            let StrPart::Text(text) = part else {
                return None;
            };
            key_in(text)
        })
    };
    let in_code = body.exprs.iter().filter_map(|(id, expr)| {
        let key = if let Expr::Lit(Literal::String(text)) = expr {
            key_in(text)
        } else if let Expr::Str { parts, .. } = expr {
            in_parts(parts)
        } else {
            None
        };
        Some((key?, BodyNode::Expr(id.into_raw())))
    });
    let in_tags = body.elements.iter().flat_map(|(id, element)| {
        element.attrs.iter().filter_map(move |attr| {
            let key = match &attr.value {
                AttrValue::Text(text) => key_in(text),
                AttrValue::TextWithHoles(parts) => in_parts(parts),
                AttrValue::Bare | AttrValue::Value(_) | AttrValue::Missing => None,
            };
            Some((key?, BodyNode::Element(id.into_raw())))
        })
    });
    let found = in_code.chain(in_tags).map(|(key, node)| {
        let anchor = Anchor::Body {
            body: body_ref.clone(),
            node,
        };
        let allow_on = Anchor::Item {
            item: body_ref.item.clone(),
            part: ItemPart::Name,
        };
        let key = Arg::Text(key.into());
        Diagnostic::new(L003 { key }, anchor).with_allow_on(allow_on)
    });
    found.collect()
}
