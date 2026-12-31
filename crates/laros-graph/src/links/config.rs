//! The addresses in the app that the config writes: where each redirect leads, and pages like the one to sign in on
//! (API reference → 17.4 Sign-in and pages).

use laros_diagnostics::BodyPart;
use laros_hir::{
    Body, Expr, ExprId, Literal, RouteSegment, SettingRow, Stmt, StmtId, StrPart, Takes,
};
use laros_types::Ty;

use super::sites::path_of;
use super::{LinkPlace, LinkSegment, LinkSite};
use crate::body_graph::Origin;

/// The links of the config whose block is `body`, in written order. Any other body has none.
#[must_use]
pub fn links_of_config(body: &Body) -> Vec<LinkSite> {
    let mut values = Vec::new();
    paths_in(body, &body.blocks[body.root].stmts, "config", &mut values);
    let site = |value| {
        let text = StrPart::Text(text(body, value)?.into());
        let path = path_of(&[text], |_| Ty::Unknown)?;
        Some(LinkSite {
            part: BodyPart::Block,
            origin: Origin::Expr(value),
            place: LinkPlace::Redirect,
            path: path.iter().map(of_target).collect(),
        })
    };
    values.into_iter().filter_map(site).collect()
}

/// Adds the values of the settings among `stmts`, which stand in `block`, that take an address in the app.
fn paths_in(body: &Body, stmts: &[StmtId], block: &str, out: &mut Vec<ExprId>) {
    let takes_a_path = |takes: &Takes| matches!(takes, Takes::Path | Takes::Link);
    for &stmt in stmts {
        let Stmt::Setting { key, value, nested } = &body.stmts[stmt] else {
            continue;
        };
        let Some(row) = key.text().and_then(|name| SettingRow::find(block, name)) else {
            continue;
        };
        if takes_a_path(&row.takes) {
            out.extend(value);
        } else if let Takes::WithNames(each) = row.takes
            && takes_a_path(each)
        {
            out.extend(named(body, nested).map(|(_, value)| value));
        } else if let Takes::Block = row.takes {
            laros_base::maybe_grow(|| paths_in(body, nested, row.name, out));
        }
    }
}

/// The name and the value of each of `stmts`: `"/old": "/new"`.
fn named<'a>(body: &'a Body, stmts: &'a [StmtId]) -> impl Iterator<Item = (&'a str, ExprId)> {
    stmts.iter().filter_map(|&stmt| {
        let Stmt::Setting { key, value, .. } = &body.stmts[stmt] else {
            return None;
        };
        key.text().zip(*value)
    })
}

fn text(body: &Body, value: ExprId) -> Option<&str> {
    let Expr::Lit(Literal::String(text)) = &body.exprs[value] else {
        return None;
    };
    Some(text)
}

/// `part` of a redirect's target, where `[slug]` is what the old address has there.
fn of_target(part: &LinkSegment) -> LinkSegment {
    if let LinkSegment::Text(name) = part
        && let [folder @ (RouteSegment::Param(_) | RouteSegment::TheRest(_))] =
            &*RouteSegment::of_address(name.as_str())
    {
        return LinkSegment::OfOldAddress(folder.clone());
    }
    part.clone()
}

/// Where the config whose block is `body` redirects `address` to, as it's written there.
#[must_use]
pub fn target_of_redirect(body: &Body, address: &[RouteSegment]) -> Option<String> {
    let Stmt::Setting { nested, .. } = &body.stmts[body.setting(&["redirects"])?] else {
        return None;
    };
    let mut redirects = named(body, nested);
    let (_, target) = redirects.find(|(from, _)| RouteSegment::of_address(from) == address)?;
    text(body, target).map(str::to_owned)
}
