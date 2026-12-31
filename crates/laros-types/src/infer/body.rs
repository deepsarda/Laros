//! Where type checking a declaration begins: [`infer_body`].

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::BodyPart;
use laros_hir::{Body, BodyKinds, BodyResolution, Container};

use crate::decl::{DeclDb, ItemSignatureKind};
use crate::fits::{as_stream_ty, std_adt_named};
use crate::ty::Ty;

use super::InferCtx;
use super::db::{InferDb, TrackingInferDb};
use super::narrow::NarrowLifetime;
use super::result::InferenceResult;

/// One of a declaration's two bodies, as the front end read it.
#[derive(Debug, Clone, Copy)]
pub struct ReadBody<'a> {
    pub body: &'a Body,
    pub resolution: &'a BodyResolution,
    pub kinds: &'a BodyKinds,
}

/// Runs bidirectional type inference for the two bodies of one declaration and returns a position-free,
/// deterministic [`InferenceResult`] containing zero [`Ty::Var`]s. A signature without code has no body to read.
///
/// Compile-time firewall: receives a [`ReadBody`] ONLY for `item` itself.
/// Every cross-item read goes through [`TrackingInferDb`], which records `compiled_against`.
#[must_use]
pub fn infer_body(
    raw_db: &dyn InferDb,
    item: &ItemKey,
    block: ReadBody<'_>,
    signature: Option<ReadBody<'_>>,
) -> InferenceResult {
    let db = TrackingInferDb::new(raw_db);
    let body = block.body;

    let sig = db.signature(item);
    let (expected_ret, sig_params, is_component) = match &sig.kind {
        ItemSignatureKind::Function(fn_sig) => (
            Some(fn_sig.return_ty.clone()),
            fn_sig.params.as_slice(),
            false,
        ),
        ItemSignatureKind::Component(c)
        | ItemSignatureKind::Page(c)
        | ItemSignatureKind::Layout(c) => (None, c.params.as_slice(), true),
        ItemSignatureKind::Tag { params } => (None, params.as_slice(), false),
        ItemSignatureKind::Constant { ty } => (Some(ty.clone()), &[][..], false),
        ItemSignatureKind::Record { .. }
        | ItemSignatureKind::Union { .. }
        | ItemSignatureKind::Newtype
        | ItemSignatureKind::Interface { .. }
        | ItemSignatureKind::Collection
        | ItemSignatureKind::Impl { .. }
        | ItemSignatureKind::Cookie { .. }
        | ItemSignatureKind::Metric { .. }
        | ItemSignatureKind::Session { .. }
        | ItemSignatureKind::Store
        | ItemSignatureKind::Config { .. }
        | ItemSignatureKind::Tokens
        | ItemSignatureKind::Theme
        | ItemSignatureKind::Test
        | ItemSignatureKind::Setup
        | ItemSignatureKind::Missing => (None, &[][..], false),
    };

    // The body of a function that sends chunks is checked as if it returned a `Result<void, E>`
    // (Types → Streams, rule 5).
    let sends = expected_ret
        .as_ref()
        .filter(|_| item.kind == ItemKind::Function)
        .and_then(as_stream_ty);
    let failing = sends.map(|(_, error)| std_adt_named("Result", [Ty::Void, error.clone()]));

    let self_ty = item.first_impl().and_then(|of| {
        if let ItemSignatureKind::Impl { target, .. } = &db.signature(&of).kind {
            Some(target.clone()).filter(|target| !target.is_unknown())
        } else {
            None
        }
    });

    let in_component = is_component || matches!(item.kind, ItemKind::Store);
    let param_types = |body: &Body| {
        let types = sig_params.iter().map(|param| param.ty.clone());
        let types = types.chain(std::iter::repeat(Ty::Unknown));
        body.params.iter().copied().zip(types).collect()
    };

    let signature = signature.map(|signature| {
        let params = param_types(signature.body);
        let part = BodyPart::Signature;
        let mut ctx = InferCtx::new(&db, item, part, signature, self_ty.clone(), params);
        ctx.check_signature();
        let (types, _, diagnostics) = ctx.into_result();
        (types, diagnostics)
    });
    let (signature, mut diagnostics) = signature.unwrap_or_default();

    let mut ctx = InferCtx::new(
        &db,
        item,
        BodyPart::Block,
        block,
        self_ty,
        param_types(body),
    );
    ctx.scope.sends = sends.map(|(chunk, _)| chunk.clone());
    if let ItemSignatureKind::Function(function) = &sig.kind {
        ctx.scope.reports = function.reports.first().cloned();
        ctx.note_what_the_caller_owns(function);
    }
    ctx.scope.expected_ret = failing.or(expected_ret);
    ctx.scope.in_component = in_component;
    if is_component {
        for &prop in &body.params {
            ctx.local_lifetime.insert(prop, NarrowLifetime::Reactive);
        }
    }

    // Only infer executable/value bodies (type declarations and bodyless interface methods have
    // no runtime body).
    match item.kind {
        ItemKind::Function if matches!(item.container, Some(Container::Interface(_))) => {}
        ItemKind::Function | ItemKind::Constant => {
            let ret_expected = ctx.scope.expected_ret.clone();
            let ret_expected = ret_expected.filter(|_| ctx.scope.sends.is_none());
            let block_ty = ctx.check_block(body.root, ret_expected.as_ref());
            if let Some(ret) = ret_expected
                && !ctx.check_end(body.root, &block_ty, &ret)
                && item.kind == ItemKind::Function
            {
                ctx.emit_item_missing_return(&ret);
            }
        }
        ItemKind::Component
        | ItemKind::Page
        | ItemKind::Layout
        | ItemKind::Store
        | ItemKind::Config
        | ItemKind::Test => {
            let _ = ctx.check_block(body.root, None);
        }
        ItemKind::Setup => {
            ctx.check_setup_block(body.root);
        }
        ItemKind::Record
        | ItemKind::Union
        | ItemKind::Newtype
        | ItemKind::Interface
        | ItemKind::Impl
        | ItemKind::Collection
        | ItemKind::Tag
        | ItemKind::Session
        | ItemKind::Cookie
        | ItemKind::Metric
        | ItemKind::Tokens
        | ItemKind::Theme => {}
    }

    ctx.check_written_keys();
    ctx.check_named_functions();
    ctx.check_marks();

    let (block, catch_blocks, of_block) = ctx.into_result();
    diagnostics.extend(of_block);
    InferenceResult {
        block,
        signature,
        catch_blocks,
        compiled_against: db.into_compiled_against(),
        diagnostics,
    }
}
