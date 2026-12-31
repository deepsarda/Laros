//! A summary as text: a line for each fact.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::time::Duration;

use laros_base::ItemKey;

use crate::facts::{
    BrowserInput, ConstValue, DataRef, Elem, ElemSet, Exclusion, Input, Knowing, Need, Op, Raised,
    RunsOnSeed, Slot, StateRef, TagRef, Term, TermRoot,
};
use crate::summary::Summary;

use super::name_of;

/// Writes out what the callers of the declaration `item` know of it, and of each function of a store. A fact that holds
/// nothing is `none`.
#[must_use]
pub fn print_summary(item: &ItemKey, summary: &Summary) -> String {
    let mut out = facts_of(&name_of(item), summary);
    for (name, function) in &summary.functions {
        out += &facts_of(&format!("{}.{name}", name_of(item)), function);
    }
    out
}

fn facts_of(name: &str, summary: &Summary) -> String {
    let Summary {
        own_context,
        facts,
        functions: _,
    } = summary;
    let does = &facts.does;
    let rows = [
        (
            "own_context",
            own_context.iter().map(|it| format!("{it:?}")).collect(),
        ),
        ("key", texts(&facts.key.direct, input)),
        ("runs_on", excluded(&facts.runs_on)),
        ("does.ops", texts(&does.ops, op)),
        ("does.in_request", texts(&does.in_request, op)),
        ("does.ctx_ops", texts(&does.ctx_ops, op)),
        ("does.raises", texts(&does.raises, raised)),
        ("does.fails", texts(&does.fails, |it| format!("{it:?}"))),
        ("needs", texts(&facts.needs, need)),
        ("knows", texts(&facts.knows, knowing)),
    ];
    let mut out = format!("summary({name})\n");
    for (fact, texts) in rows {
        let texts: Vec<String> = texts;
        let texts = if texts.is_empty() {
            "none".to_owned()
        } else {
            texts.join(", ")
        };
        // A `String` takes everything.
        let _ = writeln!(out, "  {fact:<15}  {texts}");
    }
    out
}

/// Each element as text. One that came only through code whose type isn't known has a `?` behind it.
pub(crate) fn texts<E: Ord>(set: &ElemSet<E>, text: impl Fn(&E) -> String) -> Vec<String> {
    let texts = set.iter().map(|(elem, via_unknown)| {
        let text = match elem {
            Elem::Own(elem) => text(elem),
            Elem::Slot(slot) => self::slot(slot),
        };
        if via_unknown { text + "?" } else { text }
    });
    texts.collect()
}

fn slot(slot: &Slot) -> String {
    match slot {
        Slot::Callback(param) => format!("Callback({param})"),
        Slot::Method { constraint, method } => {
            format!("Method({constraint}, {})", name_of(method))
        }
        Slot::Markup(param) => format!("Markup({param})"),
    }
}

pub(crate) fn input(input: &Input) -> String {
    match input {
        Input::Url(name) => format!("Url({name})"),
        Input::Path => "Url(Location.path)".to_owned(),
        Input::Presence => "Presence".to_owned(),
        Input::Admission(of) => format!("Admission({})", of.name()),
        Input::Identity(of) => format!("Identity({})", of.name()),
        Input::Provided(of) => format!("Provided({})", of.name()),
        Input::Zone => "Zone".to_owned(),
        Input::Data(data) => {
            let fresh = data.fresh.map(|time| format!(", fresh {}", duration(time)));
            data_as("Data", data, &fresh.unwrap_or_default())
        }
        Input::Environment => "Environment".to_owned(),
        Input::Request => "Request".to_owned(),
        Input::State(of) => format!("State({})", state(of)),
        Input::Saved(of) => format!("Saved({})", state(of)),
        Input::Browser(BrowserInput::Value(of)) => format!("Browser({})", state(of)),
        Input::Browser(BrowserInput::Ambient(of)) => format!("Browser({of:?})"),
        Input::Browser(BrowserInput::Answer) => "Browser(answer)".to_owned(),
        Input::Browser(BrowserInput::Hash) => "Browser(Location.hash)".to_owned(),
        Input::Ambient(of) => format!("{of:?}"),
    }
}

fn state(of: &StateRef) -> String {
    match of {
        StateRef::Local(local) => format!("{local:?}"),
        StateRef::StoreField(store, field) => format!("{}.{field}", name_of(store)),
    }
}

/// `Read(Todos, [Param(0)])`, with `what` for the `Read` and `more` at its end.
fn data_as(what: &str, data: &DataRef, more: &str) -> String {
    let tag = match &data.tag {
        TagRef::Untagged => "no tag".to_owned(),
        TagRef::Tag(tag) => name_of(tag),
        TagRef::Destination(name) => name.to_string(),
    };
    let args: Vec<String> = data.args.iter().map(term).collect();
    format!("{what}({tag}, [{}]{more})", args.join(", "))
}

pub(crate) fn term(term: &Term) -> String {
    let mut text = match term.root() {
        TermRoot::Param(param) => format!("Param({param})"),
        TermRoot::Provided(of) => of.name().to_owned(),
        TermRoot::Const(ConstValue::Text(text)) => format!("{text:?}"),
        TermRoot::Const(ConstValue::Number(bits)) => f64::from_bits(*bits).to_string(),
        TermRoot::Const(ConstValue::Boolean(value)) => value.to_string(),
        TermRoot::Const(ConstValue::Case(of, case)) => format!("{}.{case}", of.name()),
        TermRoot::Any => "Any".to_owned(),
    };
    for field in term.path() {
        let _ = write!(text, ".{field}");
    }
    text
}

/// `time` as it's written in the code: `10m`.
fn duration(time: Duration) -> String {
    let all = time.as_millis();
    let units = [
        ("d", 86_400_000),
        ("h", 3_600_000),
        ("m", 60_000),
        ("s", 1000),
    ];
    let fits = units
        .into_iter()
        .find(|(_, unit)| all >= *unit && all.is_multiple_of(*unit));
    let (unit, length) = fits.unwrap_or(("ms", 1));
    format!("{}{unit}", all / length)
}

/// The places where it can't run, then what rules them out.
fn excluded(set: &ElemSet<Exclusion>) -> Vec<String> {
    let all = set.iter().filter_map(|(elem, _)| match elem {
        Elem::Own(exclusion) => Some(exclusion),
        Elem::Slot(_) => None,
    });
    let all: Vec<&Exclusion> = all.collect();
    let places: BTreeSet<_> = all.iter().map(|it| it.place).collect();
    let reasons: BTreeSet<_> = all.iter().map(|it| &it.because).collect();
    if all.is_empty() {
        return Vec::new();
    }
    let places: Vec<String> = places.iter().map(|it| format!("{it:?}")).collect();
    let reasons: Vec<String> = reasons.into_iter().map(reason).collect();
    vec![format!(
        "excludes {}: {}",
        places.join(", "),
        reasons.join(", ")
    )]
}

fn reason(seed: &RunsOnSeed) -> String {
    match seed {
        RunsOnSeed::SecretEnv(name) => format!("SecretEnv({name})"),
        RunsOnSeed::Api(of) => format!("Api({})", of.as_str()),
        RunsOnSeed::Package(of) => format!("Package({})", name_of(of)),
        RunsOnSeed::ServerFile
        | RunsOnSeed::DbCall
        | RunsOnSeed::NodeImport
        | RunsOnSeed::Http
        | RunsOnSeed::ClientFile
        | RunsOnSeed::WorkerFile
        | RunsOnSeed::Dom
        | RunsOnSeed::HttpBrowser
        | RunsOnSeed::Store
        | RunsOnSeed::Analytics => format!("{seed:?}"),
    }
}

fn op(op: &Op) -> String {
    match op {
        Op::Read(data) => data_as("Read", data, ""),
        Op::Write(data) => data_as("Write", data, ""),
        Op::Cookie(of) => format!("Cookie({})", name_of(of)),
        Op::Reports(of) => format!("Reports({})", of.name()),
        Op::InContext(op) => format!("{op:?}"),
        Op::Session(_)
        | Op::Outside
        | Op::AsOwner
        | Op::IdempotencyKey
        | Op::RateLimit
        | Op::CountsByAddress => format!("{op:?}"),
    }
}

fn raised(raised: &Raised) -> String {
    match raised {
        Raised::App(of) => format!("App({})", of.name()),
        Raised::Platform => "Platform".to_owned(),
    }
}

fn need(need: &Need) -> String {
    let (Need::Provider(of) | Need::Store(of)) = need;
    let what = if matches!(need, Need::Store(_)) {
        "Store"
    } else {
        "Provider"
    };
    format!("{what}({})", of.name())
}

fn knowing(knowing: &Knowing) -> String {
    match knowing {
        Knowing::Identity(of) => format!("Identity({})", of.name()),
        Knowing::CookieVia(of) => format!("CookieVia({})", of.name()),
        Knowing::Session => "Session".to_owned(),
    }
}
