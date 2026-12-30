//! Deterministic textual dump of [`Body`] for exhaustive snapshot testing.
//!
//! Every part prints the same way: a section per arena or list, written only when it
//! holds something, with one line per entry, `<prefix><index>: <entry>`, in index order.

use std::fmt::{Debug, Write as _};

use laros_base::{Arena, Name};
use laros_diagnostics::BodyNode;

use super::model::{Body, ClauseTypes, ConstraintTypes, LocalId, SignatureEntries, TypeRefId};

impl Body {
    /// Produces a complete, deterministic textual dump of the entire body: its root, type
    /// parameters, refused names, parameters, every arena, the assignments that are all a lambda
    /// does, its signature entries and its diagnostics.
    #[must_use]
    pub fn dump(&self) -> String {
        // Without `..`, so a new field doesn't compile until it's printed here.
        let Self {
            exprs,
            pats,
            stmts,
            types: all_types,
            blocks,
            elements,
            locals,
            inner,
            styles,
            params,
            fields,
            type_params,
            refused_names,
            root,
            all_that_a_lambda_does,
            signature_entries,
            signature_types: types,
            diagnostics,
        } = self;
        let mut out = String::new();
        let _ = writeln!(out, "root: b{}", root.into_raw());
        if !type_params.is_empty() {
            let tps: Vec<&str> = type_params.iter().map(Name::as_str).collect();
            let _ = writeln!(out, "type_params: <{}>", tps.join(", "));
        }
        if !refused_names.is_empty() {
            let refused: Vec<String> = refused_names.iter().map(Name::to_string).collect();
            let _ = writeln!(out, "refused_names: {}", refused.join(", "));
        }
        dump_members(&mut out, "params", self, params, &types.params);
        dump_members(&mut out, "fields", self, fields, &types.fields);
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
        dump_arena(&mut out, "locals", "l", locals);
        dump_arena(&mut out, "blocks", "b", blocks);
        dump_arena(&mut out, "stmts", "s", stmts);
        dump_arena(&mut out, "exprs", "e", exprs);
        dump_arena(&mut out, "pats", "p", pats);
        dump_arena(&mut out, "elements", "el", elements);
        dump_arena(&mut out, "types", "t", all_types);
        dump_arena(&mut out, "inner", "in", inner);
        dump_arena(&mut out, "styles", "st", styles);
        if !all_that_a_lambda_does.is_empty() {
            let all = all_that_a_lambda_does.iter();
            let all: Vec<String> = all.map(|stmt| format!("s{}", stmt.into_raw())).collect();
            let _ = writeln!(out, "all_that_a_lambda_does: {}", all.join(", "));
        }
        dump_signature_entries(&mut out, signature_entries);
        if !diagnostics.is_empty() {
            out.push_str("diagnostics:\n");
            for d in diagnostics {
                let (code, args) = (d.message.code(), d.message.args());
                let _ = writeln!(out, "  {code} at {}: {args:?}", node_label(d.node));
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
        BodyNode::ElementName(raw) => format!("el{raw}.name"),
        BodyNode::ElementEndName(raw) => format!("el{raw}.end_name"),
        BodyNode::AttrName { element, attr } => format!("el{element}.attr{attr}"),
        BodyNode::Text { element, child } => format!("el{element}.text{child}"),
        BodyNode::Local(raw) => format!("l{raw}"),
        BodyNode::Type(raw) => format!("t{raw}"),
        // A part of a type's name, after its type's label: `t3.0` is the first part of `t3`.
        BodyNode::TypeSegment { ty, segment } => format!("t{ty}.{segment}"),
        // A dotted name up to a part: `t3.0-1` is `lib.Box` of `lib.Box<string>`, and `p2.0-1`
        // is `lib.Shape` of `lib.Shape.Circle(r)`.
        BodyNode::TypePath { ty, last } => format!("t{ty}.0-{last}"),
        BodyNode::PatPath { pat, last } => format!("p{pat}.0-{last}"),
        // A name an expression writes, a part of a pattern's path, and a nested function's
        // type parameter, likewise after the label of what writes it.
        BodyNode::ExprName { expr, name } => format!("e{expr}.{name}"),
        BodyNode::HeadField(raw) => format!("e{raw}.field"),
        BodyNode::PatSegment { pat, segment } => format!("p{pat}.{segment}"),
        BodyNode::TypeParam { function, param } => format!("in{function}.{param}"),
        BodyNode::Stmt(raw) => format!("s{raw}"),
        BodyNode::StmtWord(raw) => format!("s{raw}.word"),
        BodyNode::StmtHead(raw) => format!("s{raw}.head"),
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
