//! What the arms of a `match` have to cover, what they give their names, and which patterns a type can't have
//! (Language specification → Patterns).

mod arms_as_they_are_shown;
mod arms_never_reached;
mod cases_by_their_name_alone;
mod details_of_states;
mod every_case_covered;
mod every_case_named;
mod in_defaults;
mod labeled_values;
mod live_values;
mod names_of_patterns;
mod null_inside_a_case;
mod one_statement_in_an_arm;
mod records_without_fields;
mod the_type_of_the_matched_value;
pub(crate) mod what_a_pattern_keeps;
mod wrong_patterns;

use laros_diagnostics::messages::{T012, T025};

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, types_of_all_expressions, wrong_errors,
};

/// The declarations of the design's examples, and one more of each kind.
const TYPES: &str = "\
record User { string name; string username }
record Admin { string name; List<string> permissions }
record Guest { string? nickname }
record Note { string title }
union Account = type User | type Admin
union Actor = type Account | type Guest
union Plan = Free | Pro | Team
union Shape = Circle(number radius) | Rect(number width, number height)
union Width = number | Auto
union TitleError = Empty | TooLong(number max)
union SaveError = Full | Stale
union NoteError = type TitleError | type SaveError
union Door = Open(boolean wide, Plan plan) | Closed
union Setting = Amount(number amount) | Label(string text)
union Loaded<T> = Got(T item) | Missed
union Reply = type Loaded<User> | Silent
function void save(string title) { log.info(\"seen\", title: title) }
function void open(Note note) { log.info(\"seen\", title: note.title) }
function void warn(string message) { log.warn(\"seen\", message: message) }
";

const FUNCTION: &str = "function void show(
  Plan plan, Plan? choice, Shape shape, Account who, Actor actor, NoteError problem, Width width, User author,
  Door door, Setting setting, Loaded<User> loaded, string? text, string word, number count, boolean ready,
  Duration pause, Currency currency, Weekday day,
  Result<string, TitleError> checked, Result<Note, NoteError> saved, Result<string, Note> kept, User? invited,
  Reply reply,
)";

const LIVE_TYPES: &str = "\
record Post { string title }
record Report { number total }
record Progress { number done }
union GetError = NotFound | Gone
union PostError = NotFound
union PaymentState = Pending | Paid | Failed(string reason)
";

const COMPONENT: &str = "component Card(
  Async<Post, GetError> post, Async<Post, PostError> found, Async<List<Post>> posts, Async<void>? status, Async<string?> me,
  Async<PaymentState> paying, Async<Report, never, Progress> report, Stream<string> answer, WaitReason waiting,
  FieldCheck? check, OutboxState queued,
)";

/// Where a row's statements stand.
#[derive(Debug, Clone, Copy)]
enum In {
    /// A function that has a value of each kind.
    Function,
    /// A component that has a live value of each kind.
    Component,
}

impl In {
    fn source(self, body: &str) -> String {
        match self {
            Self::Function => format!("{TYPES}{FUNCTION} {{\n{body}\n}}\n"),
            Self::Component => format!("{LIVE_TYPES}{COMPONENT} {{\n{body}\n}}\n"),
        }
    }

    fn program(self, source: &str) -> Program<'_> {
        let (path, item) = match self {
            Self::Function => ("lib/a.lr", "show"),
            Self::Component => ("components/card.component.lr", "Card"),
        };
        Program {
            path,
            item,
            source,
            beside: &[],
        }
    }
}

/// Checks that the front end and the checker find nothing wrong with any of these statements.
fn assert_right(place: In, rows: &[&str]) {
    let mut wrong = Vec::new();
    for body in rows {
        if let Err(errors) = types_of_all_expressions(place.program(&place.source(body))) {
            wrong.push(format!("{body}\n  is right, and has:\n{errors}"));
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

/// Checks wrong statements, with one error for each `«…»`, in the order in which they begin.
fn assert_errors(place: In, rows: Vec<(&str, Vec<Says>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (body, says) in rows {
        if let Some(difference) = wrong_errors(place.program(&place.source(body)), &says) {
            wrong.push(format!("{body}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

fn left_out(cases: &'static str, example: &'static str) -> Says {
    T025::LeftOut { cases, example }.into()
}

fn also_catches(cases: &'static str, example: &'static str) -> Says {
    T025::AlsoCatches { cases, example }.into()
}

fn never_matches() -> Says {
    T025::NeverMatches {}.into()
}

fn not_a_case(target: &'static str, found: &'static str) -> Says {
    T012::NotMember { target, found }.into()
}
