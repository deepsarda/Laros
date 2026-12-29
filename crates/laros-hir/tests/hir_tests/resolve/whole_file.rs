//! A file resolved whole: every declaration's signature body and block body, an `impl`'s
//! functions after it. What it finds is read as a person reads the file, by line and column, so a
//! test can hold every error of a file and every name in it, and an error reported twice, or by
//! a second body, shows.

use std::fmt::Write as _;

use laros_base::TextRange;
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, Code, Message,
    messages::{F007, F034},
};
use laros_hir::{
    BodyOwner, BodySourceMap, Expr, ItemKind, Pat, Resolution, TypeRef, classify_file_kind,
    lower_item_tree,
};
use laros_syntax::{SyntaxNode, parse_file};

use crate::alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
    resolve_signature_alone,
};
use crate::{NamedPlaces, fp, said, shown_errors, syntax_range};

/// One error: its code, its place as `line:column`, the text it's at, its message and its fix.
/// A place the message names is printed as `line:column` too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) code: Code,
    pub(crate) at: String,
    pub(crate) text: String,
    pub(crate) message: String,
    pub(crate) fix: String,
}

impl Found {
    /// One that says `message`, for a test that gives the rest.
    pub(crate) fn saying(message: impl Into<Message>) -> Self {
        let (code, message, fix) = said(message);
        Self {
            code,
            message,
            fix,
            at: String::new(),
            text: String::new(),
        }
    }
}

/// What resolving a file finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WholeFile {
    /// Every error, its syntax's included, by its place.
    pub(crate) errors: Vec<Found>,
    /// Every name the file writes in code, by its place, and what it resolves to:
    /// `3:12 other = local 2:26`.
    pub(crate) names: Vec<String>,
}

/// The source maps of a file's bodies, which place the nodes a message names.
struct Maps {
    src: String,
    root: SyntaxNode,
    maps: Vec<(BodyRef, BodySourceMap)>,
}

impl Maps {
    fn range(&self, body: &BodyRef, node: BodyNode) -> TextRange {
        let (_, map) = self
            .maps
            .iter()
            .find(|(of, _)| of == body)
            .unwrap_or_else(|| panic!("no body {body:?}"));
        map.node_range(&self.root, node)
            .unwrap_or_else(|| panic!("{node:?} places nowhere in {}", self.src))
    }

    /// Where `anchor` starts, as [`Self::line_col`] writes it.
    fn start_of(&self, anchor: &Anchor) -> String {
        let Anchor::Body { body, node } = anchor else {
            panic!("a place outside every body: {anchor:?}");
        };
        self.line_col(self.range(body, *node).start().into())
    }

    /// `line:column` of the byte `offset`, both counted from 1.
    fn line_col(&self, offset: usize) -> String {
        let before = &self.src[..offset];
        let line = before.matches('\n').count() + 1;
        let start = before.rfind('\n').map_or(0, |at| at + 1);
        format!("{line}:{}", before[start..].chars().count() + 1)
    }
}

/// Resolves the file `src` at `path`, whose kind its path decides, and which has no error of its
/// lowering or its top-level names.
pub(crate) fn resolve_whole_file(path: &str, src: &str) -> WholeFile {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    let kind = classify_file_kind(&path).kind;
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) =
        resolve_scope_among(&path, kind, &tree, std::slice::from_ref(&path), |_| None);
    assert_eq!(scope_errors, [], "{src}");

    let mut maps = Maps {
        src: src.to_owned(),
        root: parsed.syntax(),
        maps: Vec::new(),
    };
    let mut resolved = Vec::new();
    for item in tree.all_items() {
        let decl = map.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
        let owner = BodyOwner::cast(decl).expect("a declaration");
        for part in [BodyPart::Signature, BodyPart::Block] {
            let (body, body_map) = match part {
                BodyPart::Signature => lower_signature_alone(&owner),
                BodyPart::Block => lower_body_alone(&owner),
            };
            assert_eq!(body.diagnostics, [], "{src}");
            let resolution = match part {
                BodyPart::Signature => resolve_signature_alone(&item.key, kind, &body, &scope),
                BodyPart::Block => resolve_body_alone(&item.key, kind, &body, &scope),
            };
            assert!(resolution.shadowed_std_modules.is_empty(), "{src}");
            assert!(resolution.member_resolutions.is_empty(), "{src}");
            let at = BodyRef {
                item: item.key.clone(),
                part,
            };
            maps.maps.push((at.clone(), body_map));
            resolved.push((at, body, resolution));
        }
    }

    let shown = shown_errors(&parsed);
    let syntax_errors = shown.iter().map(|d| {
        let range = syntax_range(d);
        let found = Found {
            code: d.code(),
            at: maps.line_col(range.start().into()),
            text: src[range].to_owned(),
            message: d.message.text(&parsed),
            fix: d.message.help(&parsed),
        };
        (range, found)
    });
    let mut errors: Vec<(TextRange, Found)> = syntax_errors.collect();
    let mut names: Vec<(TextRange, String)> = Vec::new();
    for (at, body, resolution) in &resolved {
        for d in &resolution.diagnostics {
            let Anchor::Body { body, node } = &d.anchor else {
                panic!("an error outside every body: {d:?}");
            };
            assert_eq!(body, at, "{src}");
            let range = maps.range(body, *node);
            let (message, fix) = NamedPlaces::print(&d.message, &|at| maps.start_of(at));
            let found = Found {
                code: d.code(),
                at: maps.line_col(range.start().into()),
                text: src[range].to_owned(),
                message,
                fix,
            };
            errors.push((range, found));
        }
        let mut add = |node: BodyNode, written: String, found: &Resolution| {
            let range = maps.range(at, node);
            let place = maps.line_col(range.start().into());
            let found = match found {
                Resolution::Local(id) => {
                    let local = maps.range(at, BodyNode::Local(id.into_raw()));
                    format!("local {}", maps.line_col(local.start().into()))
                }
                Resolution::Item(key) => {
                    let laros_hir::ItemName::Ident(name) = &key.name else {
                        panic!("a name of an item with none: {key:?}");
                    };
                    format!("{} {name}", item_word(key.kind))
                }
                Resolution::TypeParam(name) => format!("type parameter {name}"),
                Resolution::SelfType => String::from("the type that implements it"),
                Resolution::Std(id) => format!("std {}", id.name()),
                Resolution::Currency(id) => format!("currency {}", id.name()),
                Resolution::CaseWaiting => String::from("a case, by the value's type"),
                Resolution::FieldWaiting => String::from("a field, by the record around it"),
                Resolution::Unknown => String::from("unknown"),
                Resolution::External(_) => panic!("an import in a file with none"),
            };
            let mut line = String::new();
            write!(line, "{place} {written} = {found}").unwrap();
            names.push((range, line));
        };
        for (id, found) in resolution.type_resolutions.iter() {
            let TypeRef::Named { path, .. } = &body.types[id] else {
                panic!("a type with no name resolved in {src}");
            };
            add(BodyNode::Type(id.into_raw()), dotted(path), found);
        }
        for (id, found) in resolution.expr_resolutions.iter() {
            let written = if let Expr::Path(path) = &body.exprs[id] {
                dotted(path)
            } else {
                panic!("{:?} resolved in {src}", body.exprs[id]);
            };
            add(BodyNode::Expr(id.into_raw()), written, found);
        }
        for (id, found) in resolution.pat_resolutions.iter() {
            let written = match &body.pats[id] {
                Pat::Case { path, .. } => dotted(path),
                Pat::Bind(local) | Pat::Typed { local, .. } => body.locals[*local].name.to_string(),
                pat @ (Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null | Pat::Or(_)) => {
                    panic!("{pat:?} resolved in {src}")
                }
            };
            add(BodyNode::Pat(id.into_raw()), written, found);
        }
        for (id, found) in resolution.element_resolutions.iter() {
            let written = format!("<{}>", body.elements[id].tag);
            add(BodyNode::Element(id.into_raw()), written, found);
        }
    }
    errors.sort_by_key(|(range, _)| (range.start(), range.end()));
    names.sort_by_key(|(range, _)| (range.start(), range.end()));
    WholeFile {
        errors: errors.into_iter().map(|(_, found)| found).collect(),
        names: names.into_iter().map(|(_, name)| name).collect(),
    }
}

fn dotted(path: &laros_hir::Path) -> String {
    let segments: Vec<String> = path.segments.iter().map(ToString::to_string).collect();
    segments.join(".")
}

fn item_word(kind: ItemKind) -> String {
    format!("{kind:?}").to_lowercase()
}

/// `F007` at `at`: nothing declares `name`.
pub(crate) fn not_declared(at: &str, name: &str) -> Found {
    Found {
        at: String::from(at),
        text: String::from(name),
        ..Found::saying(F007::Unknown { name })
    }
}

/// `F007` at `at`: nothing declares `name`, and it may be a text without its quotes.
pub(crate) fn maybe_a_text(at: &str, name: &str) -> Found {
    Found {
        at: String::from(at),
        text: String::from(name),
        ..Found::saying(F007::UnknownOrAText { name })
    }
}

/// `F007` at `at`, in the config: it makes nothing, so `name` can only come from a package.
pub(crate) fn from_a_package(at: &str, name: &str) -> Found {
    Found {
        at: String::from(at),
        text: String::from(name),
        ..Found::saying(F007::FromAPackage { name })
    }
}

/// `F034` at `at`, the type written `text`: no type is named `name`, and `near` is the nearest
/// one.
pub(crate) fn no_type_named(at: &str, text: &str, name: &str, near: Option<&str>) -> Found {
    Found {
        at: String::from(at),
        text: String::from(text),
        ..Found::saying(match near {
            Some(near) => Message::from(F034::Near { name, near }),
            None if name.starts_with(|c: char| c.is_ascii_lowercase()) => {
                let right = name[..1].to_uppercase() + &name[1..];
                Message::from(F034::UnknownInLowercase { name, right })
            }
            None => Message::from(F034::Unknown { name }),
        })
    }
}
