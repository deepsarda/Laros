//! Pattern name resolution, including or-patterns (Patterns → Pattern forms, rule 3: every
//! alternative must bind the same names).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;
use laros_diagnostics::{Arg, NoteId, messages::F011};

use crate::body::{Body, LocalId, Pat, PatId};

use super::ctx::ResolveCtx;
use super::lookup::Namespace;
use super::member::MemberAt;
use super::{Resolution, ResolveAnchor};

impl ResolveCtx<'_> {
    pub(super) fn resolve_pat(&mut self, pat_id: PatId) {
        laros_base::maybe_grow(|| self.resolve_pat_inner(pat_id));
    }

    fn resolve_pat_inner(&mut self, pat_id: PatId) {
        match &self.body.pats[pat_id] {
            Pat::Bind(local) => {
                self.declare_local(*local);
                self.out
                    .pat_resolutions
                    .insert(pat_id, Resolution::Local(*local));
            }
            Pat::Typed { ty, local } => {
                self.resolve_type_ref(*ty);
                self.declare_local(*local);
                self.out
                    .pat_resolutions
                    .insert(pat_id, Resolution::Local(*local));
            }
            Pat::Case { path, args } => {
                if let Some(first) = path.segments.first() {
                    let namespace = Namespace::CasePattern {
                        qualified: path.segments.len() > 1,
                    };
                    let res = self.resolve_global(first, namespace, ResolveAnchor::Pat(pat_id));
                    let res = self.check_path_members(res, &path.segments, |segment| MemberAt {
                        name: ResolveAnchor::PatSegment {
                            pat: pat_id,
                            segment,
                        },
                        dotted: ResolveAnchor::PatPath {
                            pat: pat_id,
                            last: segment,
                        },
                    });
                    self.out.pat_resolutions.insert(pat_id, res);
                }
                for &a in args {
                    self.resolve_pat(a);
                }
            }
            Pat::Or(alternatives) => self.resolve_or_pat(alternatives),
            // It may have bound a name.
            Pat::Missing => self.scopes.lose_a_name(),
            Pat::Wildcard | Pat::Lit(_) | Pat::Null => {}
        }
    }

    /// Each alternative binds in a frame of its own, so `Circle(r) | Square(r)` binds one `r`:
    /// a name an earlier alternative bound is the same variable (no `F005` between them, and a
    /// shadowed outer name is reported once). A duplicate inside one alternative, like
    /// `Pair(x, x)`, is still `F005`. Every alternative after the first must bind the names the
    /// first binds, or it's `F011`; one with a name lost to an error may bind any.
    fn resolve_or_pat(&mut self, alternatives: &[PatId]) {
        let body = self.body;
        let mut merged: BTreeMap<Name, LocalId> = BTreeMap::new();
        let mut bound_so_far: BTreeSet<Name> = BTreeSet::new();
        // What the first alternative binds, and whether it lost a name.
        let mut first: Option<(BTreeSet<Name>, bool)> = None;
        let mut any_lost = false;
        let mut refused: Vec<Name> = Vec::new();

        for &alternative in alternatives {
            let ((), declared) =
                self.in_or_alternative(bound_so_far.clone(), |ctx| ctx.resolve_pat(alternative));
            // The arm sees the binding of the alternative that bound a name first; when that one
            // was a redeclaration (`F005`), it sees what the name meant before, as it would
            // after any other redeclaration, and the name stays refused there.
            for (name, local) in declared.names {
                if !bound_so_far.contains(&name) {
                    merged.entry(name).or_insert(local);
                }
            }

            let binds = bound_names(body, alternative);
            let lost = declared.lost_a_name;
            match &first {
                None => first = Some((binds.clone(), lost)),
                Some((first, first_lost)) if *first != binds && !first_lost && !lost => {
                    let message = F011 {
                        these: names_list(&binds),
                        those: names_list(first),
                    };
                    self.report(message, ResolveAnchor::Pat(alternative));
                }
                Some(_) => {}
            }
            any_lost |= lost;
            refused.extend(declared.refused);
            bound_so_far.extend(binds);
        }
        if any_lost {
            self.scopes.lose_a_name();
        }

        self.scopes.refuse(&refused);
        for local in merged.into_values() {
            self.bring_into_scope(local);
        }
    }
}

/// The names `pat_id` binds (wildcards and names error recovery lost excluded). A nested
/// or-pattern binds what its first alternative binds: its other alternatives are checked
/// against that one where it stands.
fn bound_names(body: &Body, pat_id: PatId) -> BTreeSet<Name> {
    let mut names = BTreeSet::new();
    collect_bound_names(body, pat_id, &mut names);
    names
}

fn collect_bound_names(body: &Body, pat_id: PatId, names: &mut BTreeSet<Name>) {
    laros_base::maybe_grow(|| match &body.pats[pat_id] {
        Pat::Bind(local) | Pat::Typed { local, .. } => {
            let name = &body.locals[*local].name;
            if !name.is_missing() && name.as_str() != "_" {
                names.insert(name.clone());
            }
        }
        Pat::Case { args, .. } => {
            for &arg in args {
                collect_bound_names(body, arg, names);
            }
        }
        Pat::Or(alternatives) => {
            if let Some(&first) = alternatives.first() {
                collect_bound_names(body, first, names);
            }
        }
        Pat::Missing | Pat::Wildcard | Pat::Lit(_) | Pat::Null => {}
    });
}

/// `names` as the catalogue's list of names.
fn names_list(names: &BTreeSet<Name>) -> Arg {
    Arg::names(NoteId::Names, names.iter().cloned())
}
