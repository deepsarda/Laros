//! What's written on a function: its marks about data, like `@reads(Todos(owner: owner))` and `@fresh(10m)`, and its
//! clauses (Compiler → 13. The fact engine → Key). For a function of `db/` that's all that a caller goes by, whatever its block does.

use std::time::Duration;

use laros_base::{ItemKey, Name};
use laros_hir::{
    Ambient, Body, BodyResolution, Expr, ExprId, FileKind, Resolution, classify_file_kind,
};
use laros_types::{DeclDb, ItemSignatureKind};

use super::does::{DenialKind, Failure, Op};
use super::fails::{OF_A_READ, OF_A_WRITE, unknown};
use super::key::{ConstValue, DataRef, Input, TagRef, Term, TermRoot};
use super::knows::{known_by_clauses, needed_by_clauses};
use super::set::{Elem, ElemSet};
use super::{Facts, Key, Knowing, Need};

/// What stands in front of a function and counts for its callers, beside what its block does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    ops: ElemSet<Op>,
    /// What an answer of a function in `db/` depends on. Nothing that only its block reads is in there.
    key: Option<Key>,
    /// How long `@fresh` lets an answer be held.
    fresh: Option<Duration>,
    /// What its clauses say about who is signed in.
    pub knows: ElemSet<Knowing>,
    /// How a call of it can fail, whatever its block does: that of a function in `db/`, above all.
    pub(super) fails: ElemSet<Failure>,
    /// The values behind its `requires` that can turn a caller away.
    needs: ElemSet<Need>,
}

impl Written {
    /// What's written on `item`. `reads_a_cookie` says it of the block of a provider.
    #[must_use]
    pub fn of(db: &dyn DeclDb, item: &ItemKey, reads_a_cookie: &dyn Fn(&ItemKey) -> bool) -> Self {
        let marks = Marks::on(db, item);
        let mut ops = Vec::new();
        let mut key = None;
        let mut fails = ElemSet::default();
        if is_of_db(item) {
            let clock = marks.reads_clock.then_some(Input::Ambient(Ambient::Clock));
            let data = marks.reads.iter().cloned().map(Input::Data);
            let direct = data.chain(clock).map(own).collect();
            key = Some(Key {
                direct,
                ..Key::default()
            });
            ops.extend(marks.ops());
            // One without a mark has none that's known.
            fails = match (marks.writes.is_empty(), marks.reads.is_empty()) {
                (false, _) => known(OF_A_WRITE),
                (true, false) => known(OF_A_READ),
                (true, true) => unknown(),
            };
        }
        // A provider that can't answer fails whoever needs its value.
        let signature = db.signature(item);
        let (requires, uses) = signature.requires_and_uses();
        if !requires.is_empty() || !uses.is_empty() {
            fails.join(&unknown());
        }
        if marks.has_rate_limit {
            ops.push(Op::RateLimit);
            // It counts each call, also one from the server.
            fails.join(&known(&[Failure::Denied(DenialKind::Limited)]));
        }
        ops.extend(marks.counts_by_address.then_some(Op::CountsByAddress));
        Self {
            ops: ops.into_iter().map(own).collect(),
            key,
            fresh: marks.fresh,
            knows: known_by_clauses(db, item, reads_a_cookie),
            fails,
            needs: needed_by_clauses(db, item),
        }
    }

    /// Puts it on `facts`, which are those of the function's block.
    pub fn put_on(&self, facts: &mut Facts) {
        // What a function of `db/` says about data is all that counts, whatever the ones say that it calls.
        if self.key.is_some() {
            facts.does.ops = without_data(&facts.does.ops);
            facts.does.in_request = without_data(&facts.does.in_request);
        }
        facts.does.ops.join(&self.ops);
        facts.does.in_request.join(&self.ops);
        facts.knows.join(&self.knows);
        facts.does.fails.join(&self.fails);
        facts.needs.join(&self.needs);
        if let Some(key) = &self.key {
            facts.key = key.clone();
        }
        // The limit of the function that's called is the one that counts, whatever the ones that it calls say.
        if let Some(fresh) = self.fresh {
            facts.key.direct = facts.key.direct.map(|input| {
                if let Input::Data(data) = input {
                    let fresh = Some(fresh);
                    Input::Data(DataRef {
                        fresh,
                        ..data.clone()
                    })
                } else {
                    input.clone()
                }
            });
        }
    }
}

/// What of `ops` isn't about data: a function of `db/` may also wait, for example.
fn without_data(ops: &ElemSet<Op>) -> ElemSet<Op> {
    let is_data = |op: &Elem<Op>| matches!(op, Elem::Own(Op::Read(_) | Op::Write(_)));
    let others = ops.iter().filter(|(op, _)| !is_data(op));
    others.map(|(op, bit)| (op.clone(), bit)).collect()
}

fn known(fails: &[Failure]) -> ElemSet<Failure> {
    fails.iter().copied().map(own).collect()
}

const fn own<E>(elem: E) -> (Elem<E>, bool) {
    (Elem::Own(elem), false)
}

/// Whether `item` is a function in `db/`, which reaches the database.
pub(crate) fn is_of_db(item: &ItemKey) -> bool {
    classify_file_kind(&item.file).kind == FileKind::Database
}

/// The marks in front of a function, by its own parameters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// The tags of its `@reads`, sorted. One without any has the untagged one.
    pub(crate) reads: Vec<DataRef>,
    pub(crate) writes: Vec<DataRef>,
    fresh: Option<Duration>,
    /// Whether `@clock` says that it reads the time.
    reads_clock: bool,
    has_rate_limit: bool,
    counts_by_address: bool,
}

impl Marks {
    /// What a call of the function does with the data.
    pub(crate) fn ops(&self) -> impl Iterator<Item = Op> {
        let reads = self.reads.iter().cloned().map(Op::Read);
        reads.chain(self.writes.iter().cloned().map(Op::Write))
    }

    pub(crate) fn on(db: &dyn DeclDb, item: &ItemKey) -> Self {
        let (body, names) = (db.signature_body(item), db.signature_resolution(item));
        let mut written = Self::default();
        for attribute in &body.signature_entries.attr_args {
            let mut args = attribute.args.iter().flatten().map(|arg| arg.value);
            match attribute.attr.as_str() {
                // One without parentheses has its error, and says nothing about the tags.
                "reads" | "writes" if attribute.args.is_none() => {}
                "reads" => written.reads.extend(tags(db, (&body, &names), args)),
                "writes" => written.writes.extend(tags(db, (&body, &names), args)),
                "fresh" => {
                    if let Some(Expr::Lit(held)) = args.next().map(|arg| &body.exprs[arg]) {
                        written.fresh = held.duration();
                    }
                }
                "clock" => written.reads_clock = true,
                "rateLimit" => {
                    written.has_rate_limit = true;
                    let mut args = attribute.args.iter().flatten();
                    written.counts_by_address |= args.any(|arg| {
                        let name = arg.name.as_ref().map(Name::as_str);
                        name == Some("by") && is_the_address(&body.exprs[arg.value])
                    });
                }
                _ => {}
            }
        }
        for data in [&mut written.reads, &mut written.writes] {
            data.sort();
            data.dedup();
        }
        written
    }
}

/// Whether `value` is the `Ip` of `by: Ip`.
fn is_the_address(value: &Expr) -> bool {
    matches!(value, Expr::Path(path) if path.segments.last().is_some_and(|it| it.as_str() == "Ip"))
}

fn tags(
    db: &dyn DeclDb,
    code: (&Body, &BodyResolution),
    named: impl Iterator<Item = ExprId>,
) -> Vec<DataRef> {
    let mut named = named.peekable();
    if named.peek().is_none() {
        return vec![DataRef {
            tag: TagRef::Untagged,
            args: Box::default(),
            fresh: None,
        }];
    }
    named.filter_map(|tag| data_of(db, code, tag)).collect()
}

/// `Todos(owner: owner)`, `Todos` for the todos of everybody, or `weather` for another service.
fn data_of(
    db: &dyn DeclDb,
    code @ (body, names): (&Body, &BodyResolution),
    tag: ExprId,
) -> Option<DataRef> {
    let (named, given) = if let Expr::Call { callee, args, .. } = &body.exprs[tag] {
        (*callee, args.as_slice())
    } else {
        (tag, &[][..])
    };
    let (tag, args) = match (names.expr_resolutions.get(named), &body.exprs[named]) {
        (Some(Resolution::Item(tag)), _) => {
            let signature = db.signature(tag);
            let ItemSignatureKind::Tag { params } = &signature.kind else {
                return None;
            };
            let args = (0..).zip(params).map(|(index, param)| {
                let by_name = |name: &Name| *name == param.name;
                let mut given = (0..).zip(given);
                let value = given.find(|(at, arg)| arg.name.as_ref().map_or(*at == index, by_name));
                value.map_or_else(Term::any, |(_, arg)| term_of(code, arg.value))
            });
            (TagRef::Tag(tag.clone()), args.collect())
        }
        // Name lookup leaves the name of a destination to the config file.
        (None, Expr::Path(path)) => {
            let service = path.segments.last()?.clone();
            (TagRef::Destination(service), Box::default())
        }
        _ => return None,
    };
    let fresh = None;
    Some(DataRef { tag, args, fresh })
}

/// What `value` says about a tag's argument: a parameter of the function or a field of it, or a value that's written out.
fn term_of((body, names): (&Body, &BodyResolution), value: ExprId) -> Term {
    let mut fields = Vec::new();
    let mut at = value;
    while let Expr::Field { base, name, .. } = &body.exprs[at] {
        fields.push(name.clone());
        at = *base;
    }
    fields.reverse();
    let root = match (&body.exprs[at], names.expr_resolutions.get(at)) {
        (Expr::Path(_), Some(Resolution::Local(local))) => {
            let mut params = (0..).zip(&body.params);
            let param = params.find(|(_, param)| *param == local);
            param.map(|(index, _)| TermRoot::Param(index))
        }
        (Expr::Lit(literal), _) => ConstValue::of(literal).map(TermRoot::Const),
        _ => None,
    };
    root.map_or_else(Term::any, |root| Term::new(root, fields))
}
