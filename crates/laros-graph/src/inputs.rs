//! The inputs that an answer can depend on, with their properties, and which of them each kind of answer covers
//! (Compiler → 15. The page plan → The inputs, as data; The graph → Inputs and keys → The inputs, and Pages: copies
//! and the two answers → What each fill covers).
//!
//! A rule reads an input's properties, and never which one it is.

/// The thirteen kinds of input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InputKind {
    /// Source, content and the config file.
    Build,
    /// A path parameter, or the first value of a `url` field.
    Url,
    /// Whether the browser holds the cookie of a session.
    Presence,
    /// Whether a provider let the visitor in.
    Admission,
    /// The value of a provider that knows who is signed in.
    Identity,
    /// The value of any other provider.
    Provided,
    /// The visitor's time zone, in server code.
    Zone,
    /// What `db` and `http` give.
    Data,
    /// A variable that only a server has.
    Environment,
    /// A header, or a server's clock.
    Request,
    /// A `mut`, a status, and what else changes on the page.
    State,
    /// What a `local` field, a draft or a form has kept.
    Saved,
    /// A source, and what else only the browser has.
    Browser,
}

/// Whether a server knows the first value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServerKnows {
    Yes,
    /// Only for a request that carried it.
    IfSent,
    /// It has something to show until the browser puts its own value there.
    StandIn,
    No,
}

/// Who has the same value, from the most visitors to the fewest. Of two inputs that a server knows, the later one here
/// is the finer one (The graph → Hover, laros inspect and the build report → Where a key came from).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SharedBy {
    Everyone,
    OneUrl,
    OneValueOfAGroup,
    OneZone,
    SameArguments,
    Presence,
    Admitted,
    /// Or one organization.
    OneUser,
    Nobody,
    /// Or one tab, for a form and most drafts.
    OneDevice,
    OneTab,
}

/// An answer that holds the HTML of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FillKind {
    /// A held copy that a server answers with. It puts the parts with data in as it serves the page.
    ServerCopy,
    /// A held copy that a CDN answers with alone.
    CdnCopy,
    /// The answer to a hole's `GET`, which a cache may hold.
    HoleGet,
    /// What a page shows without a network.
    Shell,
    /// A page that the build makes.
    Prebuilt,
    /// What a server makes for one request.
    OneRequest,
}

/// Whether an input has one value for every visitor that an answer serves, for as long as it's kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Coverage {
    No,
    /// Only for the first value, and the browser goes on from there.
    StartOnly,
    /// Only for the values that the answer is made for: those that a hole's address passes, or those that a page lists.
    /// On `Static`, a `url` field has its default there, and the browser goes on from it.
    Listed,
    Yes,
}

/// What the plan asks of an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InputProps {
    pub server_knows: ServerKnows,
    pub changes_in_browser: bool,
    pub shared_by: SharedBy,
    /// In the order of [`FillKind`].
    covered: [Coverage; 6],
}

impl InputProps {
    /// Whether `fill` covers it. What the browser fills covers every input, since it's made for one tab.
    #[must_use]
    pub fn covered_by(&self, fill: FillKind) -> Coverage {
        self.covered[fill as usize]
    }
}

impl InputKind {
    #[must_use]
    pub fn props(self) -> &'static InputProps {
        &INPUTS[self as usize]
    }
}

/// One row for each input, in the order of [`InputKind`].
#[rustfmt::skip]
pub static INPUTS: [InputProps; 13] = {
    use Coverage::{Listed, StartOnly as Start, Yes};
    use SharedBy::{Admitted, Everyone, Nobody, OneDevice, OneTab, OneUrl, OneUser, OneValueOfAGroup, OneZone, SameArguments};
    use ServerKnows::{IfSent, StandIn};
    const NO: Coverage = Coverage::No;
    const KNOWN: ServerKnows = ServerKnows::Yes;
    const fn row(
        server_knows: ServerKnows,
        changes_in_browser: bool,
        shared_by: SharedBy,
        covered: [Coverage; 6],
    ) -> InputProps {
        InputProps { server_knows, changes_in_browser, shared_by, covered }
    }
    [
        //  a server knows it, it changes in the browser, shared by  [server copy, CDN's, hole, shell, prebuilt, request]
        row(KNOWN,           false, Everyone,           [Yes,   Yes,   Yes,    Yes,   Yes,    Yes]),   // Build
        row(KNOWN,           false, OneUrl,             [Yes,   Yes,   Listed, NO,    Listed, Yes]),   // Url
        row(KNOWN,           false, SharedBy::Presence, [Yes,   Yes,   NO,     Yes,   Yes,    Yes]),   // Presence
        row(KNOWN,           false, Admitted,           [NO,    NO,    NO,     NO,    NO,     Yes]),   // Admission
        row(KNOWN,           false, OneUser,            [NO,    NO,    NO,     NO,    NO,     Yes]),   // Identity
        row(KNOWN,           false, OneValueOfAGroup,   [NO,    NO,    NO,     NO,    NO,     Yes]),   // Provided
        row(IfSent,          false, OneZone,            [NO,    NO,    NO,     NO,    NO,     Yes]),   // Zone
        row(KNOWN,           false, SameArguments,      [NO,    Yes,   Yes,    NO,    Yes,    Yes]),   // Data
        row(KNOWN,           false, Everyone,           [NO,    Yes,   Yes,    NO,    Yes,    Yes]),   // Environment
        row(KNOWN,           false, Nobody,             [NO,    NO,    NO,     NO,    NO,     Yes]),   // Request
        row(KNOWN,           true,  OneTab,             [Start, Start, Start,  Start, Start,  Start]), // State
        row(StandIn,         true,  OneDevice,          [Start, Start, Start,  Start, Start,  Start]), // Saved
        row(ServerKnows::No, true,  OneTab,             [NO,    NO,    NO,     NO,    NO,     NO]),    // Browser
    ]
};
