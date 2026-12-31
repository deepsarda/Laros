//! Each name of the standard library (API reference → The names table) that a parameter has as its type: either it's a
//! type there, or it has one error. A new name fails here until it's in one of the lists.

use laros_diagnostics::messages::{F034, S035, S102, T001, T002};
use laros_diagnostics::{Arg, Message};
use laros_hir::StdId;

use crate::marked_rows::{Around, assert_one_error_each, assert_rows};

const LIBRARY: &str = "lib/a.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "ui/a.component.lr";
const TEST: &str = "tests/a.test.lr";

/// Types that are written by their names alone.
#[rustfmt::skip]
pub(crate) const TYPES: [&str; 98] = [
    "AfterSubmit", "AppUpdate", "BoundaryContext", "BugKind", "Bytes", "Caching", "Conflict", "Currency",
    "CurrencyMismatch", "DateStyle", "DateUnit", "DecodeError", "Denial", "Dimensions", "Duration", "DurationStyle",
    "ElementBox", "ErrorRef", "FailureGroup", "FallbackPlace", "FieldCheck", "FieldError", "FileAsset", "Freshness",
    "GiveUp", "Gone", "HashAlgorithm", "HtmlProfile", "HttpError", "HttpMethod", "HttpResponse", "ImageAsset",
    "ImageLoading", "InstallPrompt", "InstallState", "InstallSteps", "Instant", "JsError", "JsValue", "Json",
    "Link", "LinkRel", "ListEnd", "ListKind", "Location", "LogLevel", "MarkdownText", "Markup", "MoneyDisplay",
    "NormalForm", "NotFound", "Notation", "Numeric", "Outbox", "OutboxEntry", "OutboxState", "PageWait", "Panic",
    "Password", "Percent", "Place", "PlainDate", "PlainDateTime", "PlainTime", "PushNotification", "PushRefusal",
    "PushStatus", "PushSubscription", "PushUrgency", "Rate", "RateKey", "RedirectStatus", "Regex", "RegexMatch",
    "Request", "Response", "Rounding", "Run", "SafeHtml", "ScrollPosition", "Size", "TimeStyle", "TimeZone",
    "Timer", "Unprocessable", "Upload", "UploadProgress", "Url", "VercelPlan", "WaitFor", "WaitReason",
    "WaitingRuns", "Weekday", "ZonedDateTime", "boolean", "never", "number", "string",
];

/// Types that only a test knows.
const TYPES_IN_A_TEST: [&str; 5] = ["AriaRole", "BrowserTab", "Locator", "Screen", "SentPush"];

/// Only the config knows these, and writes them as values.
const OF_THE_CONFIG: [&str; 3] = ["Allow", "Breaker", "Destination"];

#[rustfmt::skip]
pub(crate) const COMPONENTS: [&str; 8] = [
    "Boundary", "Document", "FollowBottom", "Image", "Markdown", "Modal", "VirtualList", "Window",
];

const INTERFACES: [&str; 2] = ["Comparable", "Live"];

#[rustfmt::skip]
pub(crate) const FUNCTIONS: [&str; 22] = [
    "action", "draftOf", "formFor", "hreflang", "latest", "link", "messages", "meta", "navigate", "panic",
    "prefetch", "redirect", "regex", "render", "report", "request", "same", "send", "sleep", "todo", "unreachable",
    "untrack",
];

#[rustfmt::skip]
const MODULES: [&str; 26] = [
    "browser", "clock", "content", "crypto", "db", "device", "dom", "env", "format", "html", "http", "identity",
    "json", "log", "math", "network", "outbox", "privacy", "push", "random", "serverFiles", "session", "sources",
    "t", "text", "time",
];

/// Types that take others in `< >`: the file where a value of one may be, how many it takes, and how it's written.
pub(crate) const TYPES_WITH_OTHERS: [(&str, &str, &str, &[&str]); 21] = [
    (
        COMPONENT,
        "Action",
        "2 to 4 types",
        &["<string, string>", "<void, number, NotFound, string>"],
    ),
    (
        COMPONENT,
        "Async",
        "1 to 3 types",
        &["<string>", "<string, NotFound>", "<string, never, number>"],
    ),
    (SERVER, "Counter", "1 type", &["<void>"]),
    (COMPONENT, "Draft", "1 type", &["<Note>"]),
    (COMPONENT, "DraftConflict", "1 type", &["<Note>"]),
    (COMPONENT, "FieldName", "1 type", &["<Note>"]),
    (
        COMPONENT,
        "Form",
        "2 to 3 types",
        &["<Note, void>", "<Note, void, NotFound>"],
    ),
    (SERVER, "Gauge", "2 types", &["<void, number>"]),
    (SERVER, "Histogram", "2 types", &["<void, Duration>"]),
    (LIBRARY, "List", "1 type", &["<string>"]),
    (LIBRARY, "Map", "2 types", &["<string, number>"]),
    (LIBRARY, "MapEntry", "2 types", &["<string, number>"]),
    (LIBRARY, "Money", "1 type", &["<Inr>", "<Currency>"]),
    (SERVER, "Owned", "1 type", &["<string>"]),
    (LIBRARY, "Pii", "1 type", &["<string>"]),
    (TEST, "RequestError", "1 type", &["<never>"]),
    (LIBRARY, "Result", "2 types", &["<string, NotFound>"]),
    (LIBRARY, "Set", "1 type", &["<string>"]),
    (
        COMPONENT,
        "Stream",
        "1 to 2 types",
        &["<string>", "<string, NotFound>"],
    ),
    (COMPONENT, "WorkerValue", "1 type", &["<Json>"]),
    // Only a component's prop has it: see the test below.
    (COMPONENT, "Field", "1 type", &[]),
];

/// Those that ship later.
const LATER: [&str; 2] = ["Component", "Locale"];

/// Names that only stand in front of a dot, as in `Optimistic.create(item)` and `Idempotency.key`.
pub(crate) const IN_FRONT_OF_A_DOT: [&str; 2] = ["Idempotency", "Optimistic"];

fn in_file(path: &str) -> Around<'_> {
    Around {
        path,
        above: "record Note { string title }\n",
        beside: &[],
    }
}

/// Asserts that a parameter in the file at `path` can have each of `types`.
#[track_caller]
fn assert_types(path: &str, types: &[String]) {
    let rows: Vec<String> = types
        .iter()
        .map(|ty| format!("function void show({ty} value) {{}}"))
        .collect();
    assert_rows(
        in_file(path),
        rows.iter().map(|row| (row.as_str(), vec![])).collect(),
    );
}

/// Asserts that a parameter in the file at `path` has only the error `says` of its name, for each of `names`.
#[track_caller]
fn assert_no_types(path: &str, names: &[&'static str], says: impl Fn(&'static str) -> Message) {
    let rows: Vec<(String, Message)> = names
        .iter()
        .map(|&name| {
            (
                format!("function void show(«{name}» value) {{}}"),
                says(name),
            )
        })
        .collect();
    assert_one_error_each(in_file(path), &rows);
}

fn no_type(name: &'static str, kind: &'static str) -> Message {
    T002::AnythingElse { name, kind }.into()
}

/// The error of a name that isn't known here, where no type is called nearly that.
fn unknown(name: &'static str) -> Message {
    let mut letters = name.chars();
    let first = letters.next().expect("a name");
    if first.is_uppercase() {
        return F034::Unknown { name }.into();
    }
    let right = format!("{}{}", first.to_uppercase(), letters.as_str());
    F034::UnknownInLowercase { name, right }.into()
}

#[test]
fn each_name_of_the_library_is_in_one_of_these_lists() {
    let with_others = TYPES_WITH_OTHERS.map(|(_, name, ..)| name);
    let lists: [&[&str]; 11] = [
        &TYPES,
        &with_others,
        &TYPES_IN_A_TEST,
        &OF_THE_CONFIG,
        &COMPONENTS,
        &INTERFACES,
        &LATER,
        &IN_FRONT_OF_A_DOT,
        &FUNCTIONS,
        &MODULES,
        &["void"],
    ];
    let mut listed = lists.concat();
    listed.sort_unstable();
    let mut names: Vec<&str> = StdId::all().map(StdId::name).collect();
    names.sort_unstable();
    assert_eq!(listed, names);
}

#[test]
fn a_type_is_written_by_its_name() {
    assert_types(LIBRARY, &TYPES.map(str::to_owned));
}

#[test]
fn a_type_that_takes_others_needs_them() {
    for (path, name, expected, right) in TYPES_WITH_OTHERS {
        let found = Arg::Count(0);
        assert_no_types(path, &[name], |name| {
            T001::Range {
                name,
                expected,
                found: found.clone(),
            }
            .into()
        });
        let right: Vec<String> = right
            .iter()
            .map(|others| format!("{name}{others}"))
            .collect();
        assert_types(path, &right);
    }
}

/// "A `Field` is passed down as a prop and nothing else" (API reference → 11.1 Forms).
#[test]
fn a_field_is_only_the_type_of_a_prop() {
    let rows = vec![
        (
            "component Title(Field<string> field) { <input field=@{field} /> }",
            vec![],
        ),
        (
            "function void show(«Field<string>» field) {}",
            vec![T001::FieldIsAProp {}.into()],
        ),
    ];
    assert_rows(in_file(COMPONENT), rows);
}

#[test]
fn a_type_of_the_tests_is_known_only_there() {
    assert_types(TEST, &TYPES_IN_A_TEST.map(str::to_owned));
    assert_no_types(LIBRARY, &TYPES_IN_A_TEST, |name| match name {
        // Two of its seven letters are others.
        "Locator" => {
            let near = "Location";
            F034::Near { name, near }.into()
        }
        _ => unknown(name),
    });
}

#[test]
fn a_type_of_the_config_isnt_known_in_code() {
    assert_no_types(LIBRARY, &OF_THE_CONFIG, unknown);
}

/// `Optimistic` and `Idempotency` are no types, so none is misspelled there.
#[test]
fn a_module_is_no_advice_for_a_misspelled_type() {
    assert_no_types(LIBRARY, &["Optimistik", "Idempotencey"], unknown);
}

#[test]
fn a_component_an_interface_and_a_name_in_front_of_a_dot_are_no_types() {
    assert_no_types(LIBRARY, &COMPONENTS, |name| {
        no_type(name, "a built-in component")
    });
    assert_no_types(LIBRARY, &INTERFACES, |name| T002::Interface { name }.into());
    assert_no_types(LIBRARY, &IN_FRONT_OF_A_DOT, |name| {
        no_type(name, "a module")
    });
}

/// "`void` isn't a type that a variable, a field or a parameter can have" (Language specification → Types → Writing
/// types, rule 4).
#[test]
fn a_parameter_isnt_void() {
    assert_no_types(LIBRARY, &["void"], |_| S102 { name: "value" }.into());
}

#[test]
fn a_type_that_ships_later_has_an_error_that_says_so() {
    assert_no_types(LIBRARY, &LATER, |name| match name {
        "Component" => S035::Component {}.into(),
        _ => S035::Type { name }.into(),
    });
}

/// A function and a module start with a small letter, and no type does but the language's own. Where the same name with
/// a capital letter is a type, that's the advice.
#[test]
fn a_function_and_a_module_are_no_types() {
    let has_a_type = |name: &str| match name {
        "action" => Some("Action"),
        "json" => Some("Json"),
        "link" => Some("Link"),
        "outbox" => Some("Outbox"),
        "panic" => Some("Panic"),
        "regex" => Some("Regex"),
        "request" => Some("Request"),
        _ => None,
    };
    let says = |name| match has_a_type(name) {
        Some(near) => F034::Near { name, near }.into(),
        None => unknown(name),
    };
    assert_no_types(TEST, &FUNCTIONS, says);
    assert_no_types(TEST, &MODULES, says);
}

/// `markup` for `Markup`, as well as `duration` for `Duration`. Only `async` and `notFound` are words of the language.
#[test]
fn each_type_is_the_advice_for_its_name_with_a_small_letter() {
    let with_others = TYPES_WITH_OTHERS.map(|(_, name, ..)| name);
    let names = [&TYPES[..], &with_others].concat();
    let of_the_library = names.into_iter().filter(|name| {
        name.starts_with(char::is_uppercase) && !["Async", "NotFound"].contains(name)
    });
    let rows: Vec<(String, Message)> = of_the_library
        .map(|near| {
            let name = format!("{}{}", near[..1].to_lowercase(), &near[1..]);
            let row = format!("function void show(«{name}» value) {{}}");
            (row, F034::Near { name, near }.into())
        })
        .collect();
    assert_one_error_each(in_file(LIBRARY), &rows);
}
