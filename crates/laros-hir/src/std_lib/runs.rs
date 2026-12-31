//! Where each function of the library runs, and what else a call of it does: the column "Runs" of the names table,
//! with what the chapters say of from where a function may be called (API reference → The names table).
//!
//! In [`TABLE`], `List` stands for every function of a list, and a row of its own counts more: that of `time.zone`,
//! beside `time`. A function without a row is a panic, so nobody can forget one.
//!
//! What only a test has, like `clock.advance`, runs in none of the four places. Its row still says whether it does
//! something there: a `render` on a line of its own checks the page, and a `getByText` only finds an element.

use std::fmt;

use laros_base::Name;

use super::{LibraryFile, LibraryFunction, LibraryOwner, StdId, find};
use crate::body::TypeRef;
use crate::item_tree::{ItemKey, ItemKind};

/// The four places that run the code of an app (Compiler → 13. The fact engine → Runs on).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Place {
    Build,
    Server,
    BrowserPage,
    BrowserWorker,
}

impl Place {
    pub const ALL: [Self; 4] = [
        Self::Build,
        Self::Server,
        Self::BrowserPage,
        Self::BrowserWorker,
    ];
}

/// Some of the four places.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlaceSet(u8);

impl PlaceSet {
    pub const NONE: Self = Self::of(&[]);
    pub const ALL: Self = Self::of(&Place::ALL);
    /// Where the code of a server file runs.
    pub const SERVER: Self = Self::of(&[Place::Build, Place::Server]);
    pub const PAGE: Self = Self::of(&[Place::BrowserPage]);
    pub const WORKER: Self = Self::of(&[Place::BrowserWorker]);

    #[must_use]
    pub const fn of(places: &[Place]) -> Self {
        let mut set = 0;
        let mut at = 0;
        while at < places.len() {
            set |= 1 << places[at] as u8;
            at += 1;
        }
        Self(set)
    }

    #[must_use]
    pub const fn has(self, place: Place) -> bool {
        self.0 & (1 << place as u8) != 0
    }

    #[must_use]
    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl fmt::Debug for PlaceSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let places = Place::ALL.iter().filter(|place| self.has(**place));
        f.debug_set().entries(places).finish()
    }
}

/// What code can do that not every context allows, one for each question that the contexts table answers
/// (Compiler → 13. The fact engine → The contexts table, and the context check).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContextOp {
    /// Changes state, or steers something as only a handler may: `todos.refresh()`, `navigate("/")`.
    State,
    /// Loads something from another place: `http.get(…)`, `photo.text()`.
    StartRead,
    /// Starts a run of an action or a form.
    StartRun,
    /// Sends something to another place: `http.post(…)`.
    CallWrite,
    /// Only takes time: `sleep(1s)`.
    Waits,
    /// Uses the page itself: `update.reload()`.
    Dom,
    /// Asks the visitor something, which a browser only does right after a click: `push.subscribe()`.
    Asks,
    /// Shows a prompt of the browser's, which only the click itself may do: `prompt.show()`.
    ShowPrompt,
}

impl ContextOp {
    /// Whether a call that does it takes time, so the code waits for it wherever calls are waited for.
    #[must_use]
    pub fn takes_time(self) -> bool {
        matches!(self, Self::StartRead | Self::CallWrite | Self::Waits)
    }

    /// What a call of a function that does it counts as. One that takes time is waited for, unless its `Async` `is_kept`:
    /// where a live value starts, and as the value of a `mount`.
    #[must_use]
    pub fn in_a_call(self, is_kept: bool) -> Self {
        if self.takes_time() && !is_kept {
            Self::Waits
        } else {
            self
        }
    }
}

/// What else a function does beside giving a value. Every context allows it, but whoever calls the function around it may
/// have to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LibraryOp {
    /// Does something in a test, like `render(<Home />)`, which checks the page, or `clock.advance(30s)`.
    InATest,
    StartSession,
    UpdateSession,
    ClearSession,
    /// Sets the cookie in front of the dot, or removes it.
    SetCookie,
    /// Gives the key by which a service knows a save that's sent to it again.
    IdempotencyKey,
    /// `value.asOwner(reason)`, which lets a visitor have what belongs to somebody else.
    AsOwner,
    /// Tells the browser how far a run is: `report(status)`.
    Report,
    /// Writes a line to the log.
    Log,
    /// Reaches something else outside of the function, like a metric, or whoever gets a stream.
    Outside,
}

impl LibraryOp {
    /// What a call of the library's function `key` does, or reading its constant `key`.
    #[must_use]
    pub fn of(key: &ItemKey) -> Option<Self> {
        if key.kind != ItemKind::Constant {
            return Runs::of(key)?.does;
        }
        let owner = LibraryFile::at(&key.file)?.owner();
        Runs::row(name_of(owner), key.name.ident()?.as_str())?.does
    }
}

/// What a function reads that nobody gave it, and that differs from one call to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ambient {
    Clock,
    Zone,
    Random,
}

/// What the graph knows of a function of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Runs {
    pub places: PlaceSet,
    pub op: Option<ContextOp>,
    pub does: Option<LibraryOp>,
    pub reads: Option<Ambient>,
    /// Whether it [asks the visitor something](ContextOp::Asks), beside its `op`.
    pub asks: bool,
}

impl Runs {
    const fn on(places: PlaceSet) -> Self {
        Self {
            places,
            op: None,
            does: None,
            reads: None,
            asks: false,
        }
    }

    const fn asking(self) -> Self {
        Self { asks: true, ..self }
    }

    const fn doing(places: PlaceSet, op: ContextOp) -> Self {
        let op = Some(op);
        Self {
            op,
            ..Self::on(places)
        }
    }

    const fn and(self, does: LibraryOp) -> Self {
        let does = Some(does);
        Self { does, ..self }
    }

    const fn reading(reads: Ambient) -> Self {
        let reads = Some(reads);
        Self {
            reads,
            ..Self::on(PlaceSet::ALL)
        }
    }

    /// Whether a call of it sends a request to another service, from a server or from the browser: `http.get`,
    /// `http.browser.get`, `push.send`. Such a call can always fail. An `Upload` is there already when it's read.
    #[must_use]
    pub fn sends_a_request(self) -> bool {
        let goes_out = matches!(self.op, Some(ContextOp::StartRead | ContextOp::CallWrite));
        goes_out && self.places != PlaceSet::ALL
    }

    /// Whether it does that from a server. The function around it says with `@reads` or `@writes` which of the two it is.
    #[must_use]
    pub fn calls_a_service(self) -> bool {
        self.sends_a_request() && self.places == PlaceSet::SERVER
    }

    /// Those of the function `key`, however it's called or passed on. `None` for what isn't a function of the
    /// library: one of the project or a package, an attribute, a constant like `math.pi`, and `compare` of `Comparable`, where the
    /// type of the value has the function that runs.
    #[must_use]
    pub fn of(key: &ItemKey) -> Option<Self> {
        let is_a_function = key.kind == ItemKind::Function && key.container.is_none();
        let file = LibraryFile::at(&key.file).filter(|_| is_a_function)?;
        let name = key.name.ident()?.as_str();
        let owner = file.owner();
        if owner == LibraryOwner::Everywhere {
            return Self::of_name(find(name)?);
        }
        if matches!(owner, LibraryOwner::Attributes | LibraryOwner::Head) {
            return None;
        }
        let function = file.functions().iter().find(|it| it.key == *key);
        let on = function.and_then(|it| type_of_the_value(file, it));
        let owner = on.map_or(name_of(owner), Name::as_str);
        // What's called by its name alone may stand in the file of the type that it takes: `action`, in `Task.lr`.
        let alone = || Self::of_name(find(name)?);
        Some((Self::row(owner, name).or_else(alone)).unwrap_or_else(|| Self::named(owner, name)))
    }

    /// Those of a function that code calls by its name alone, like `navigate`. `None` for a name that isn't one.
    #[must_use]
    pub fn of_name(id: StdId) -> Option<Self> {
        id.is_function().then(|| Self::named(id.name(), id.name()))
    }

    fn named(owner: &str, name: &str) -> Self {
        let row = Self::row(owner, name);
        row.unwrap_or_else(|| panic!("`{name}` of `{owner}` has no row in the table of `runs.rs`"))
    }

    /// The row for `name` of `owner`, or for all of `owner`.
    pub(super) fn row(owner: &str, name: &str) -> Option<Self> {
        let full = format!("{owner}.{name}");
        let has = |names: &str, wanted: &str| names.split(' ').any(|name| name == wanted);
        let row_of = |wanted: &str| TABLE.iter().find(|(_, names)| has(names, wanted));
        let (runs, _) = row_of(&full).or_else(|| row_of(owner))?;
        Some(*runs)
    }
}

/// The name of the type of the value that `function` is called on: `List`, and `BrowserHttp` for `http.browser`.
fn type_of_the_value<'a>(file: &'a LibraryFile, function: &LibraryFunction) -> Option<&'a Name> {
    let (body, _) = file.signature(&function.key)?;
    let first = body.signature_types.params.first();
    match &body.types[*first.filter(|_| function.on_a_value)?] {
        TypeRef::Named { path, .. } => path.segments.last(),
        TypeRef::Nullable(_) | TypeRef::Function { .. } | TypeRef::Missing => None,
    }
}

fn name_of(owner: LibraryOwner) -> &'static str {
    match owner {
        LibraryOwner::Std(id) => id.name(),
        LibraryOwner::Nullable => "T?",
        LibraryOwner::Declaration(name) | LibraryOwner::Types(name) => name,
        LibraryOwner::AnyValue
        | LibraryOwner::Everywhere
        | LibraryOwner::Attributes
        | LibraryOwner::Head => "",
    }
}

const PAGE_OR_SERVER: PlaceSet = PlaceSet::SERVER.or(PlaceSet::PAGE);
const BROWSER: PlaceSet = PlaceSet::PAGE.or(PlaceSet::WORKER);

/// Each name stands once, in the row of what it is.
const TABLE: &[(Runs, &str)] = &[
    (
        Runs::on(PlaceSet::ALL),
        "Async.all Bytes Collection Currency Duration HttpResponse Instant Link List Map Money Percent PlainDate \
         PlainDateTime PlainTime Rate Result Set Size T? TimeZone Url ZonedDateTime crypto.hash crypto.hmac \
         crypto.safeEqual format html json math number panic random.seeded regex same string text todo unreachable",
    ),
    (Runs::on(PlaceSet::ALL).and(LibraryOp::Log), "log"),
    (Runs::reading(Ambient::Clock), "time"),
    (Runs::reading(Ambient::Zone), "time.zone"),
    (Runs::reading(Ambient::Random), "random"),
    (Runs::doing(PlaceSet::ALL, ContextOp::Waits), "sleep"),
    (Runs::doing(PlaceSet::ALL, ContextOp::StartRead), "Upload"),
    (
        Runs::on(PAGE_OR_SERVER),
        "Link.here Password Pii action html.render html.sanitize link meta redirect untrack",
    ),
    (
        Runs::on(PAGE_OR_SERVER).and(LibraryOp::ClearSession),
        "Session.clear",
    ),
    (
        Runs::on(PlaceSet::SERVER),
        "Async.settled Request Response Result.orUnavailable Stream.mapError crypto serverFiles",
    ),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::StartSession),
        "Session.start",
    ),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::UpdateSession),
        "Session.update",
    ),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::SetCookie),
        "Cookie",
    ),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::IdempotencyKey),
        "Idempotency",
    ),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::AsOwner),
        "T.asOwner",
    ),
    (Runs::on(PlaceSet::SERVER).and(LibraryOp::Report), "report"),
    (
        Runs::on(PlaceSet::SERVER).and(LibraryOp::Outside),
        "Counter Gauge Histogram send",
    ),
    (
        Runs::doing(PlaceSet::SERVER, ContextOp::StartRead),
        "http.get",
    ),
    (
        Runs::doing(PlaceSet::SERVER, ContextOp::CallWrite),
        "http push.send",
    ),
    // A worker's context allows the read, and no write.
    (
        Runs::doing(BROWSER, ContextOp::StartRead),
        "BrowserHttp.get",
    ),
    (Runs::doing(BROWSER, ContextOp::CallWrite), "BrowserHttp"),
    // Most of these make a live value, or shape one.
    (
        Runs::on(PlaceSet::PAGE),
        "Action.for Async.debounce Async.poll Form.optimistic Optimistic Run Stream.debounce Stream.keepLast \
         draftOf formFor sources",
    ),
    (
        Runs::doing(PlaceSet::PAGE, ContextOp::State),
        "Action.cancel Action.retry Async.refresh Async.retry BoundaryContext Draft.discard Draft.keepMine \
         Draft.takeServer Form.reset Form.retry OutboxEntry Stream.cancel Stream.refresh Stream.retry \
         navigate prefetch",
    ),
    (
        Runs::doing(PlaceSet::PAGE, ContextOp::StartRun),
        "Action.run Draft.submit Form.submit",
    ),
    (
        Runs::doing(PlaceSet::PAGE, ContextOp::Dom),
        "AppUpdate Timer",
    ),
    (Runs::doing(PlaceSet::PAGE, ContextOp::Waits), "push"),
    (
        Runs::doing(PlaceSet::PAGE, ContextOp::Waits).asking(),
        "push.subscribe",
    ),
    (
        Runs::doing(PlaceSet::PAGE, ContextOp::ShowPrompt),
        "InstallPrompt",
    ),
    (Runs::on(PlaceSet::WORKER), "WorkerValue"),
    // What only a test has. `Identity` is what `identity` and `privacy` stand for.
    (
        Runs::on(PlaceSet::NONE).and(LibraryOp::InATest),
        "BrowserTab.close BrowserTab.goBack BrowserTab.goto BrowserTab.reload Identity Locator.blur Locator.check \
         Locator.clear Locator.click Locator.dragTo Locator.fill Locator.focus Locator.hover Locator.press \
         Locator.selectOption Locator.setInputFiles Locator.tap Locator.uncheck browser clock device network render \
         request",
    ),
    (
        Runs::on(PlaceSet::NONE),
        "BrowserTab InstallPrompt.forTest Locator Password.Password Screen Upload.forTest outbox push.sent",
    ),
];
