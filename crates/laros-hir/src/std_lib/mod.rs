//! The standard library's names, as code writes them bare (`math`, `List`, `redirect`,
//! `<Boundary>`) (API reference → The names table; 19.1 and 19.2 for the test helpers).

mod currency;
mod keeps;
mod library;
mod runs;
mod status;
mod table;

use std::fmt;

pub use currency::CurrencyId;
pub use keeps::KeptAs;
pub(crate) use keeps::{KeptParam, is_keeping_method};
pub use library::{DataForm, LibraryFile, LibraryFunction, LibraryMarks, LibraryOwner};
pub(crate) use library::{has_mark, text_argument};
pub use runs::{Ambient, ContextOp, LibraryOp, Place, PlaceSet, Runs};
pub use status::StatusPart;

use keeps::Keeps;
use table::STD_TABLE;

/// What sort of name a standard library entry is: the names table's own kinds, and `Module`
/// for a module, which the names table lists only through its members (`math.floor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StdKind {
    /// Something you call or write: a function or a built-in (`redirect`, `Action`).
    Api,
    /// A type (`string`, `List`, `Result`).
    Type,
    /// A built-in component (`<Boundary>`, `<Image>`).
    Component,
    /// A module (`math`, `http`), including the three made from the project (`db`, `content`,
    /// `env`) and the test helpers' (`network`, `clock`).
    Module,
}

/// Where a standard library name is in scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StdVisibility {
    /// Everywhere.
    Everywhere,
    /// Only in tests: the body of a `test` block and every declaration of a `.test.lr` file
    /// (Modules → Imports, rule 14; API reference → 19.1).
    Tests,
    /// Only in the `config { … }` block, as the value of a setting (API reference → 17.
    /// Configuration, setting by setting). Anywhere else the name is free, and one that isn't
    /// declared is unknown.
    Config,
}

/// What code sees of the standard library, besides the names that are in scope everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StdScope {
    /// Nothing more.
    Code,
    /// The test helpers.
    Test,
    /// The records only a setting takes.
    Config,
}

impl StdVisibility {
    fn reaches(self, scope: StdScope) -> bool {
        match self {
            Self::Everywhere => true,
            Self::Tests => scope == StdScope::Test,
            Self::Config => scope == StdScope::Config,
        }
    }
}

/// Whether a name is in v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StdStatus {
    V1,
    /// `later` in the names table: the name is reserved, and the feature ships after v1.
    Later,
}

/// Where the spec lists a standard library name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StdSource {
    /// A row of the names table names it, with its kind.
    Row,
    /// Only rows of its members name it (`math.floor`, `Optimistic.create`).
    MemberRows,
    /// No row: a chapter defines it.
    Chapter,
}

/// One entry of the standard library table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StdEntry {
    pub(crate) name: &'static str,
    pub(crate) kind: StdKind,
    pub(crate) visibility: StdVisibility,
    pub(crate) status: StdStatus,
    pub(crate) source: StdSource,
    /// The functions it's handed that it only keeps.
    pub(crate) keeps: Keeps,
}

/// A standard library name: an index into the table, so comparing two is one integer
/// comparison.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StdId(u16);

impl StdId {
    /// The built-in `action(task, ...)`.
    pub const ACTION: Self = Self::must("action");
    /// The built-in `formFor(task, ...)`.
    pub const FORM_FOR: Self = Self::must("formFor");
    /// `redirect("/blog")`, which ends a page and sends the visitor elsewhere.
    pub const REDIRECT: Self = Self::must("redirect");
    /// `navigate("/blog")`, which goes there from a handler.
    pub const NAVIGATE: Self = Self::must("navigate");
    /// The module made from the files in `db/`.
    pub const DB: Self = Self::must("db");
    /// The module made from the project's collections.
    pub const CONTENT: Self = Self::must("content");
    /// The module made from the config file's `env` block.
    pub const ENV: Self = Self::must("env");
    /// The address of the page, which `uses Location` reads.
    pub const LOCATION: Self = Self::must("Location");
    /// What a raw route gets.
    pub const REQUEST: Self = Self::must("Request");
    /// What the cookie of the visitor's session says.
    pub const SESSION: Self = Self::must("session");
    /// The module that holds everything the browser defines.
    pub const DOM: Self = Self::must("dom");
    /// The module whose functions make texts.
    pub const FORMAT: Self = Self::must("format");
    /// The type `string`, whose facts and functions are in the library's file for it.
    pub const STRING: Self = Self::must("string");
    /// The type `number`.
    pub const NUMBER: Self = Self::must("number");
    /// The type `JsValue`.
    pub const JS_VALUE: Self = Self::must("JsValue");
    /// The interface `Live<T>`, which no code can write as a constraint.
    pub const LIVE: Self = Self::must("Live");
    /// The interface `Comparable`, whose values have an order: what `<` and `sortBy` take.
    pub const COMPARABLE: Self = Self::must("Comparable");
    /// The type `Currency`: any currency, and which one is known while the program runs.
    pub const CURRENCY: Self = Self::must("Currency");
    /// The type `Money<C>`, whose type argument is a currency.
    pub const MONEY: Self = Self::must("Money");
    /// The label `Pii<T>` of personal data.
    pub const PII: Self = Self::must("Pii");
    /// The type `Bytes`: data that isn't text, like a picture.
    pub const BYTES: Self = Self::must("Bytes");
    pub const PASSWORD: Self = Self::must("Password");
    /// The type `Upload`: a file that somebody picked.
    pub const UPLOAD: Self = Self::must("Upload");
    /// The type `Link`.
    pub const LINK: Self = Self::must("Link");
    pub const DURATION: Self = Self::must("Duration");
    pub const SIZE: Self = Self::must("Size");
    pub const PERCENT: Self = Self::must("Percent");
    pub const RATE: Self = Self::must("Rate");
    pub const INSTANT: Self = Self::must("Instant");
    pub const ZONED_DATE_TIME: Self = Self::must("ZonedDateTime");
    pub const PLAIN_DATE: Self = Self::must("PlainDate");
    pub const PLAIN_TIME: Self = Self::must("PlainTime");
    pub const PLAIN_DATE_TIME: Self = Self::must("PlainDateTime");
    /// The component `<Boundary>`, which shows its `@catch` where something in it fails.
    pub const BOUNDARY: Self = Self::must("Boundary");
    /// The record `FieldError`, whose `field:` and `itemField:` take a field's name.
    pub const FIELD_ERROR: Self = Self::must("FieldError");

    /// The entry named `name`, which must be in the table: checked when the constant using it
    /// is compiled.
    const fn must(name: &str) -> Self {
        let mut index = 0;
        while index < STD_TABLE.len() {
            if str_eq(STD_TABLE[index].name, name) {
                // The table's length is checked to fit `u16` below.
                #[allow(clippy::cast_possible_truncation)]
                return Self(index as u16);
            }
            index += 1;
        }
        panic!("no standard library entry has this name");
    }

    /// The entry named `name` of kind `kind`, wherever it's visible.
    #[must_use]
    pub fn of(name: &str, kind: StdKind) -> Option<Self> {
        find(name).filter(|id| id.kind() == kind)
    }

    fn entry(self) -> &'static StdEntry {
        &STD_TABLE[usize::from(self.0)]
    }

    /// The name, as code writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.entry().name
    }

    /// The kind of its row in the names table, which isn't always what it is: [`Self::is_type`], [`Self::is_module`].
    #[must_use]
    pub fn kind(self) -> StdKind {
        self.entry().kind
    }

    #[must_use]
    pub fn visibility(self) -> StdVisibility {
        self.entry().visibility
    }

    #[must_use]
    pub fn status(self) -> StdStatus {
        self.entry().status
    }

    #[must_use]
    pub fn source(self) -> StdSource {
        self.entry().source
    }

    /// Whether it's a function that code calls by its name alone, like `todo` and `action`.
    #[must_use]
    pub fn is_function(self) -> bool {
        self.kind() == StdKind::Api && !self.is_type() && self.status() == StdStatus::V1
    }

    /// Whether it's a type. The names table lists some of them among what's called, like `Markup` and `Request`: those
    /// that start with a capital.
    #[must_use]
    pub fn is_type(self) -> bool {
        match self.kind() {
            StdKind::Type => !self.is_module(),
            StdKind::Api => self.name().starts_with(char::is_uppercase),
            StdKind::Component | StdKind::Module => false,
        }
    }

    /// Whether it only stands in front of a dot, like `math` and `Optimistic`.
    #[must_use]
    pub fn is_module(self) -> bool {
        self.source() == StdSource::MemberRows && self.status() == StdStatus::V1
    }

    /// What it is, as an error about its name says it.
    #[must_use]
    pub fn sort(self) -> &'static str {
        match self.kind() {
            _ if self.is_type() => "a built-in type",
            StdKind::Component => "a built-in component",
            StdKind::Api => "a built-in function",
            StdKind::Type | StdKind::Module => "a module",
        }
    }

    /// Whether it's a live type, whose values change by themselves and have an owner. There are no
    /// others (Language specification → Types → Live types, rule 2).
    #[must_use]
    pub fn is_live(self) -> bool {
        const LIVE: [StdId; 5] = [
            StdId::must("Action"),
            StdId::must("Async"),
            StdId::must("Draft"),
            StdId::must("Form"),
            StdId::must("Stream"),
        ];
        LIVE.contains(&self)
    }

    /// Whether only the owner of a live value of this type may call its `function`: it steers the value, as the `run`
    /// of an `Action` does (Language specification → Types → Live types, rules 1 and 6).
    #[must_use]
    pub fn is_steered_by(self, function: &str) -> bool {
        let runs = Runs::row(self.name(), function).filter(|_| self.is_live());
        matches!(
            runs.and_then(|it| it.op),
            Some(ContextOp::State | ContextOp::StartRun)
        )
    }

    /// Whether it's a union that a `_` may end after an arm that names a case, since catching the rest is its
    /// job there: a new case of the platform comes with a major version, and `Currency` is a list from a
    /// standard (Language specification → Patterns → Name every case). What the `App` of a `RequestError`
    /// holds is a union of the project's, and isn't one.
    #[must_use]
    pub fn may_end_with_a_catch_all(self) -> bool {
        const CATCHING_THE_REST: [StdId; 8] = [
            StdId::must("BugKind"),
            StdId::must("Currency"),
            StdId::must("Denial"),
            StdId::must("FailureGroup"),
            StdId::must("Freshness"),
            StdId::must("GiveUp"),
            StdId::must("RequestError"),
            StdId::must("WaitReason"),
        ];
        CATCHING_THE_REST.contains(&self)
    }

    /// Whether `==` can compare its values, as far as this type itself goes: a `List` can hold what it
    /// can't (Language specification → Expressions → Comparison and equality, rule 4). A live value, a
    /// handle, a `Regex` and a `Markup` can't be compared. A `Field` stands for the value in it.
    #[must_use]
    pub fn has_equality(self) -> bool {
        const WITHOUT: [StdId; 15] = [
            StdId::must("AppUpdate"),
            StdId::must("BrowserTab"),
            StdId::must("Counter"),
            StdId::must("Gauge"),
            StdId::must("Histogram"),
            StdId::must("HttpResponse"),
            StdId::must("InstallPrompt"),
            StdId::must("Locator"),
            StdId::must("Markup"),
            StdId::must("Regex"),
            StdId::must("Request"),
            StdId::must("Response"),
            StdId::must("Run"),
            StdId::must("Timer"),
            StdId::must("WorkerValue"),
        ];
        !self.is_live() && !WITHOUT.contains(&self)
    }

    /// Whether its values can be written as JSON, as far as this type itself goes (Language specification →
    /// Types → How a value is written as JSON). What `==` can't compare isn't data. A password and a file can be
    /// compared, but not written.
    #[must_use]
    pub fn has_json_form(self) -> bool {
        self.has_equality() && self != Self::PASSWORD && self != Self::UPLOAD
    }

    /// Every entry, sorted by name.
    pub fn all() -> impl ExactSizeIterator<Item = Self> {
        (0..STD_TABLE.len())
            .map(|index| Self(u16::try_from(index).expect("the table's length fits u16")))
    }

    /// The functions a call of it is handed that it only keeps, to run later.
    pub(crate) fn keeps(self) -> Keeps {
        self.entry().keeps
    }
}

impl fmt::Debug for StdId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StdId")
            .field("name", &self.name())
            .field("kind", &self.kind())
            .finish()
    }
}

const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The entry named `name`, whatever its visibility.
fn find(name: &str) -> Option<StdId> {
    let index = STD_TABLE
        .binary_search_by(|entry| entry.name.cmp(name))
        .ok()?;
    u16::try_from(index).ok().map(StdId)
}

/// The standard library name `name`, when `scope` sees it.
pub(crate) fn lookup_std(name: &str, scope: StdScope) -> Option<StdId> {
    find(name).filter(|id| id.visibility().reaches(scope))
}

/// The built-in component named `name`.
pub(crate) fn lookup_std_component(name: &str) -> Option<StdId> {
    find(name).filter(|id| id.kind() == StdKind::Component)
}

/// Whether `name` is a standard library module's, made from the project or not.
pub(crate) fn is_std_module_name(name: &str) -> bool {
    find(name).is_some_and(|id| id.kind() == StdKind::Module)
}

/// Every standard library name `scope` sees, for a nearest-name suggestion.
pub(crate) fn std_names(scope: StdScope) -> impl Iterator<Item = StdId> {
    StdId::all().filter(move |id| id.visibility().reaches(scope))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_by_name_with_one_entry_per_name_and_fits_a_u16() {
        assert!(u16::try_from(STD_TABLE.len()).is_ok());
        for pair in STD_TABLE.windows(2) {
            assert!(
                pair[0].name < pair[1].name,
                "{} must come before {}",
                pair[0].name,
                pair[1].name
            );
        }
    }

    #[test]
    fn named_constants_name_their_entries() {
        assert_eq!(StdId::ACTION.name(), "action");
        assert_eq!(StdId::FORM_FOR.name(), "formFor");
        assert_eq!(StdId::DB.name(), "db");
        assert_eq!(StdId::CONTENT.name(), "content");
        assert_eq!(StdId::ENV.name(), "env");
        assert_eq!(StdId::DOM.name(), "dom");
        assert_eq!(StdId::MONEY.name(), "Money");
        assert_eq!(StdId::FIELD_ERROR.name(), "FieldError");
    }
}
