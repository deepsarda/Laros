//! What's worked out for one body: its graph.

use std::sync::Arc;

use laros_base::TextRange;
use laros_graph::body_graph::{ItemGraph, Origin, TypedBody, graph_of};
use laros_graph::print::print_graph;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::Db;
use crate::inputs::ItemId;
use crate::laros_file as laros;
use crate::queries::hir::{body, body_resolution, body_source_map, kind_of_file, laros_file_at};
use crate::queries::types::{DbDecl, infer};

/// How much of a node's code its graph shows.
const MOST_CODE: usize = 50;

/// The nodes and links of the block of `item`.
///
/// Firewall: it comes out equal after a comment, and after a change of a text in the markup, or of a literal that no call
/// is given.
#[salsa::tracked(returns(clone))]
pub fn body_graph<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<ItemGraph> {
    let key = item.key(db);
    let of = TypedBody {
        body: &body(db, item),
        names: &body_resolution(db, item),
        types: &infer(db, item).block,
    };
    Arc::new(graph_of(&DbDecl { db }, key, kind_of_file(db, key), of))
}

/// The graph of `item` as text, with the code of each node and link.
#[must_use]
pub fn printed_graph<'db>(db: &'db dyn Db, item: ItemId<'db>) -> String {
    let key = item.key(db);
    let file = laros_file_at(db, &key.file);
    let tree = file.map(|file| laros::parse(db, file).syntax());
    let places = body_source_map(db, item);
    let code = |origin: Origin| {
        let written = tree.as_ref().and_then(|tree| {
            let place = places.node_range(tree, origin.anchor())?;
            written_at(tree, origin, place)
        });
        written.map_or_else(String::new, |written| on_one_line(&written))
    };
    print_graph(key, &body_graph(db, item), code)
}

/// The code of `origin`, which an error about it would mark at `place`: of an element its opening tag with the first
/// attribute, and of an attribute its value too.
fn written_at(tree: &SyntaxNode, origin: Origin, place: TextRange) -> Option<String> {
    let there = tree.covering_element(place);
    let is_attribute = |node: &SyntaxNode| node.kind() == SyntaxKind::TAG_ATTRIBUTE;
    let mut around = there.parent().into_iter().flat_map(|it| it.ancestors());
    match origin {
        Origin::Expr(_) | Origin::Stmt(_) | Origin::Local(_) => Some(there.to_string()),
        Origin::Attr(..) => Some(around.find(is_attribute)?.to_string()),
        Origin::Element(_) => {
            // A tag that closes itself is as long as its element.
            let element = there
                .into_node()?
                .ancestors()
                .find_map(ast::Element::cast)?;
            let tag = element.start_tag()?;
            let mut attributes = tag.tag_attributes().map(|it| it.syntax().to_string());
            let mut parts = vec![format!("<{}", tag.name_token()?.text())];
            parts.extend(attributes.next());
            parts.extend(attributes.next().map(|_| "…".to_owned()));
            let closes_itself = tag.syntax().to_string().ends_with("/>");
            let end = if closes_itself { " />" } else { ">" };
            Some(parts.join(" ") + end)
        }
    }
}

/// The first line of `code`, without the brace that it ends in, and cut where it's long.
fn on_one_line(code: &str) -> String {
    let line = code.trim().lines().next().unwrap_or_default();
    let line = line.trim_end_matches('{').trim_end();
    if line.chars().count() <= MOST_CODE {
        return line.to_owned();
    }
    let start: String = line.chars().take(MOST_CODE - 1).collect();
    format!("{}…", start.trim_end())
}
