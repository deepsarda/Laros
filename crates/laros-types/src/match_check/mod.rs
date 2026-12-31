//! The check of every `match` in a body: that its arms take every value, that each arm can match,
//! and that a case which some arm names isn't caught with others that none names (Compiler → 11.
//! Type checking → The match check).
//!
//! It reads the types that inference gave the patterns. A `match` stays without an error where a
//! pattern has one already, or waits for what isn't known yet and so has the type `Unknown`: a
//! `JsValue` read as a type of the project, and the `Failed` of a call, which is the platform's when
//! the call can fail.

mod failed_arms;
mod lower;
mod null;
mod places;
mod print;
pub mod values;
pub mod walk;

use laros_base::ItemKey;
use laros_diagnostics::messages::T025;
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Diagnostic, Message};
use laros_hir::{Body, BodyResolution, Expr, ExprId, MatchArm, PatId};

use crate::decl::{DeclDb, can_have_a_value};
use crate::infer::{BodyTypes, CasesLeft};

pub(crate) use null::names_behind_a_null;

use lower::Lowering;
use walk::{STEPS, TooComplex, cover};

/// What the check of a body's `match`es found.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct MatchReport {
    pub diagnostics: Vec<Diagnostic>,
}

/// Checks every `match` in the body `part` of `item`.
#[must_use]
pub fn check_matches(
    db: &dyn DeclDb,
    item: &ItemKey,
    part: BodyPart,
    body: &Body,
    res: &BodyResolution,
    inferred: &BodyTypes,
) -> MatchReport {
    let mut report = MatchReport::default();
    for (id, expr) in body.exprs.iter() {
        let Expr::Match { value, arms, .. } = expr else {
            continue;
        };
        if let Some(ty) = inferred.expr_ty.get(*value) {
            let at = BodyRef {
                item: item.clone(),
                part,
            };
            let at = failed_arms::In { db, at, body, res };
            report
                .diagnostics
                .extend(failed_arms::check(&at, ty, *value, arms));
        }
        for (node, message) in check_match(db, body, inferred, (id, *value), arms) {
            let anchor = Anchor::Body {
                body: BodyRef {
                    item: item.clone(),
                    part,
                },
                node,
            };
            report.diagnostics.push(Diagnostic::new(message, anchor));
        }
    }
    report
}

/// The pattern `pat` with each one inside it, those of each side of a `|` too. The outer ones come first.
pub(crate) fn pats_in(body: &Body, pat: PatId) -> Vec<PatId> {
    let mut all = vec![pat];
    let mut at = 0;
    while let Some(&pat) = all.get(at) {
        all.extend(body.pats[pat].inside());
        at += 1;
    }
    all
}

/// The errors of the `match` `id` on `value`, each with its place.
fn check_match(
    db: &dyn DeclDb,
    body: &Body,
    inferred: &BodyTypes,
    (id, value): (ExprId, ExprId),
    arms: &[MatchArm],
) -> Vec<(BodyNode, Message)> {
    let mut lowering = Lowering::new(db, body, inferred, arms);
    let matched = inferred.expr_ty.get(value);
    let shapes = matched
        .filter(|ty| can_have_a_value(db, ty))
        .and_then(|ty| {
            let left = inferred.cases_left.get(&value);
            let matched = lowering.number(ty, left.unwrap_or(&CasesLeft::All));
            lowering.read(matched)?;
            let shapes = arms.iter().map(|arm| lowering.shape(arm.pat, matched));
            Some((matched, shapes.collect::<Option<Vec<_>>>()?))
        });
    let Some((matched, shapes)) = shapes else {
        return Vec::new();
    };
    let whole = BodyNode::Expr(id.into_raw());
    let coverage = match cover(&lowering.values, matched, &shapes, STEPS) {
        Ok(coverage) => coverage,
        Err(TooComplex) => return vec![(whole, T025::TooComplex {}.into())],
    };

    let mut errors: Vec<(BodyNode, Message)> = Vec::new();
    let pattern = |arm: usize| BodyNode::Pat(arms[arm].pat.into_raw());
    if !coverage.left_out.is_empty() {
        let (cases, example) = lowering.left_out(coverage.left_out, matched);
        errors.push((whole, T025::LeftOut { cases, example }.into()));
    }
    for arm in coverage.never_match {
        errors.push((pattern(arm), T025::NeverMatches {}.into()));
    }
    for (arm, caught) in coverage.caught {
        let (cases, example) = lowering.caught(&caught, matched);
        errors.push((pattern(arm), T025::AlsoCatches { cases, example }.into()));
    }
    errors
}
