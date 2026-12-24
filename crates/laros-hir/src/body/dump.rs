//! Deterministic textual dump of [`Body`] for exhaustive snapshot testing.
//!
//! Every part prints the same way: a section per arena or list, written only when it
//! holds something, with one line per entry, `<prefix><index>: <entry>`, in index order.

use std::fmt::{Debug, Write as _};

use laros_base::{Arena, Name};
use laros_diagnostics::BodyNode;

use super::model::{
    Body, ClauseTypes, ConstraintTypes, LocalId, ParamsOf, SignatureEntries, TypeRefId,
};

impl Body {
    /// Produces a complete, deterministic textual dump of the entire body: its root, type
    /// parameters, refused names, lost parameters, types without a value, corrected values,
    /// parameters, every arena, its signature entries and its diagnostics.
    #[must_use]
    pub fn dump(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "root: b{}", self.root.into_raw());
        if !self.type_params.is_empty() {
            let tps: Vec<&str> = self.type_params.iter().map(Name::as_str).collect();
            let _ = writeln!(out, "type_params: <{}>", tps.join(", "));
        }
        if !self.refused_names.is_empty() {
            let refused: Vec<String> = self.refused_names.iter().map(Name::to_string).collect();
            let _ = writeln!(out, "refused_names: {}", refused.join(", "));
        }
        for (inner, names) in &self.refused_params {
            let refused: Vec<String> = names.iter().map(Name::to_string).collect();
            let _ = writeln!(
                out,
                "refused_params: in{} ({})",
                inner.into_raw(),
                refused.join(", ")
            );
        }
        for (of, places) in &self.lost_params {
            // The declaration's own, `lost_params: 0`; a function's or a lambda's inside it,
            // `lost_params: in0 (0, 2)`; a union member's, `lost_params: member 1 (0)`.
            let places: Vec<String> = places.iter().map(usize::to_string).collect();
            let places = places.join(", ");
            let line = match of {
                ParamsOf::Declaration => places,
                ParamsOf::Member(n) => format!("member {n} ({places})"),
                ParamsOf::Inner(inner) => format!("in{} ({places})", inner.into_raw()),
            };
            let _ = writeln!(out, "lost_params: {line}");
        }
        if !self.valueless_types.is_empty() {
            let valueless: Vec<TypeRefId> = self.valueless_types.iter().copied().collect();
            let _ = writeln!(out, "valueless_types: {}", type_list(&valueless));
        }
        if !self.corrected_values.is_empty() {
            let corrected = self.corrected_values.iter();
            let corrected: Vec<String> = corrected.map(|e| format!("e{}", e.into_raw())).collect();
            let _ = writeln!(out, "corrected_values: {}", corrected.join(", "));
        }
        let types = &self.signature_types;
        dump_members(&mut out, "params", self, &self.params, &types.params);
        dump_members(&mut out, "fields", self, &self.fields, &types.fields);
        if let Some(ty) = types.returns {
            let _ = writeln!(out, "returns: t{}", ty.into_raw());
        }
        for clause in &types.clauses {
            let (word, written) = match clause {
                ClauseTypes::Requires(types) => ("Requires", type_list(types)),
                ClauseTypes::Uses(types) => ("Uses", type_list(types)),
                ClauseTypes::Reports(types) => ("Reports", type_list(types)),
                ClauseTypes::Where(constraints) => {
                    let constraints: Vec<String> = constraints
                        .iter()
                        .map(|ConstraintTypes { param, interface }| {
                            format!("t{} is t{}", param.into_raw(), interface.into_raw())
                        })
                        .collect();
                    ("Where", constraints.join(", "))
                }
            };
            let _ = writeln!(out, "clause {word}: {written}");
        }
        for member in &types.members {
            // A member written as a type, `member t0`; a case, with its fields, `member (r: t1)`.
            let fields: Vec<String> = member
                .fields
                .iter()
                .map(|(name, ty)| format!("{name}: t{}", ty.into_raw()))
                .collect();
            let line = match member.ty {
                Some(ty) if fields.is_empty() => format!("member t{}", ty.into_raw()),
                Some(ty) => format!("member t{} ({})", ty.into_raw(), fields.join(", ")),
                None => format!("member ({})", fields.join(", ")),
            };
            let _ = writeln!(out, "{line}");
        }
        if let Some(ty) = types.interface {
            let _ = writeln!(out, "interface: t{}", ty.into_raw());
        }
        if let Some(ty) = types.declared {
            let _ = writeln!(out, "declared: t{}", ty.into_raw());
        }
        if !types.env.is_empty() {
            let _ = writeln!(out, "env: {}", type_list(&types.env));
        }
        dump_arena(&mut out, "locals", "l", &self.locals);
        dump_arena(&mut out, "blocks", "b", &self.blocks);
        dump_arena(&mut out, "stmts", "s", &self.stmts);
        dump_arena(&mut out, "exprs", "e", &self.exprs);
        dump_arena(&mut out, "pats", "p", &self.pats);
        dump_arena(&mut out, "elements", "el", &self.elements);
        dump_arena(&mut out, "types", "t", &self.types);
        dump_arena(&mut out, "inner", "in", &self.inner);
        dump_arena(&mut out, "styles", "st", &self.styles);
        dump_signature_entries(&mut out, &self.signature_entries);
        if !self.diagnostics.is_empty() {
            out.push_str("diagnostics:\n");
            for d in &self.diagnostics {
                let _ = writeln!(out, "  {} at {}: {:?}", d.code, node_label(d.node), d.args);
            }
        }
        out
    }
}

/// A body's parameters or fields, each with its type when the body holds it (a signature
/// body does; a block body's are its signature body's).
fn dump_members(
    out: &mut String,
    section: &str,
    body: &Body,
    locals: &[LocalId],
    types: &[TypeRefId],
) {
    if locals.is_empty() {
        return;
    }
    let _ = writeln!(out, "{section}:");
    for (n, &local) in locals.iter().enumerate() {
        let ty = types
            .get(n)
            .map_or_else(String::new, |ty| format!(": t{}", ty.into_raw()));
        let _ = writeln!(
            out,
            "  l{} ({}){ty}",
            local.into_raw(),
            body.locals[local].name
        );
    }
}

fn type_list(types: &[TypeRefId]) -> String {
    let types: Vec<String> = types
        .iter()
        .map(|ty| format!("t{}", ty.into_raw()))
        .collect();
    types.join(", ")
}

/// A body node as its arena's lines name it: `e3` for the expression at index 3.
fn node_label(node: BodyNode) -> String {
    match node {
        BodyNode::Expr(raw) => format!("e{raw}"),
        BodyNode::Pat(raw) => format!("p{raw}"),
        BodyNode::Element(raw) => format!("el{raw}"),
        BodyNode::Local(raw) => format!("l{raw}"),
        BodyNode::Type(raw) => format!("t{raw}"),
        // A part of a dotted type, after its type's label: `t3.0` is the first part of `t3`.
        BodyNode::TypeSegment { ty, segment } => format!("t{ty}.{segment}"),
        // A dotted name up to a part: `t3.0-1` is `lib.Box` of `lib.Box<string>`, and `p2.0-1`
        // is `lib.Shape` of `lib.Shape.Circle(r)`.
        BodyNode::TypePath { ty, last } => format!("t{ty}.0-{last}"),
        BodyNode::PatPath { pat, last } => format!("p{pat}.0-{last}"),
        // A name an expression writes, a part of a pattern's path, and a nested function's
        // type parameter, likewise after the label of what writes it.
        BodyNode::ExprName { expr, name } => format!("e{expr}.{name}"),
        BodyNode::PatSegment { pat, segment } => format!("p{pat}.{segment}"),
        BodyNode::TypeParam { function, param } => format!("ib{function}.{param}"),
        BodyNode::Stmt(raw) => format!("s{raw}"),
    }
}

fn dump_arena<T: Debug>(out: &mut String, section: &str, prefix: &str, arena: &Arena<T>) {
    if arena.is_empty() {
        return;
    }
    let _ = writeln!(out, "{section}:");
    for (id, entry) in arena.iter() {
        let _ = writeln!(out, "  {prefix}{}: {entry:?}", id.into_raw());
    }
}

fn dump_signature_entries(out: &mut String, entries: &SignatureEntries) {
    if entries.is_empty() {
        return;
    }
    out.push_str("signature_entries:\n");
    dump_list(out, "attr_args", &entries.attr_args);
    dump_list(out, "param_attr_args", &entries.param_attr_args);
    dump_list(out, "field_attr_args", &entries.field_attr_args);
    dump_list(out, "union_attr_args", &entries.union_attr_args);
    dump_list(out, "env_attr_args", &entries.env_attr_args);
    dump_list(out, "param_defaults", &entries.param_defaults);
    dump_list(out, "field_defaults", &entries.field_defaults);
}

fn dump_list<T: Debug>(out: &mut String, name: &str, list: &[T]) {
    for entry in list {
        let _ = writeln!(out, "  {name}: {entry:?}");
    }
}
