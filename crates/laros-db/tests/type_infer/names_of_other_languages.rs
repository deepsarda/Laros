//! A member called as in another language, like `names.push("Ravi")`, has one error, which says what Laros
//! has instead: the word is in the column "Replaces" of its member's row (API reference → How to read an
//! entry). Whether the two agree is tested in `hir_tests`.

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::messages::T014;
use laros_diagnostics::words::{MemberWord, member_word};
use laros_diagnostics::{Message, NoSource};
use laros_hir::{LibraryFile, LibraryOwner};

use crate::RenderedDiag;
use crate::lost_parts::{errors_of_all_stages, unmarked};

/// A server file, since only there code has a cookie.
const PATH: &str = "lib/a.server.lr";
/// The forms, drafts and live values are in a component.
const COMPONENT: &str = "ui/a.component.lr";
const IN_A_COMPONENT: [&str; 8] = [
    "Action",
    "Draft",
    "FailedFacts",
    "FailedRun",
    "Field",
    "Form",
    "PendingFacts",
    "Stream",
];
/// The name of the cookie in the rows of `Cookie`, which is no name in code, so an error says what the code says.
const COOKIE: &str = "city";

/// What Laros has for the words of a row.
enum Laros {
    Called(&'static str),
    /// Nothing with a name: the sentence that says so, and the right code.
    Instead(&'static str, &'static str),
    /// Two names, for two things that the word stands for: a sentence for each, and the right code for each.
    Either([&'static str; 2], [&'static str; 2]),
    /// A name for each part, and the right code for the one that the line is after.
    Parts(&'static str),
}

use Laros::{Called, Either, Instead, Parts};

const IN_STATUS: &str = "Use a `match` on its `status` to get what came out, with the cases `Done(value)` and `Failed(e)`";
const NO_COPY: &str = "Each variable has a value of its own, so leave this out";
const IN_TEXT: &str = "Put it in a text, for example: `\"@{value}\"`";
const IS_ITS_VALUE: &str = "The field itself gives its value, for example: `form.email`";
const ALREADY_SENDS: &str = "A stream sends its own updates, so leave this out";
const ONLY_A_STREAM: &str = "Only a stream keeps what arrived before it failed. The last value that loaded is in `previous`";
const ONLY_A_STREAM_OF_A_RUN: &str =
    "Only a stream keeps what arrived before it failed, so leave this out";
const NOTHING_REPORTED: &str =
    "It's there for a stream, and for a function that says how far it is with `reports`";
const A_DIGEST: &str =
    "`crypto.hash(text)` makes a digest, and `crypto.hmac(text, key: secret)` signs one";
const FIXED: &str = "Write `text.fixed` instead, for example: `text.fixed(n, places: 2)`";
const NOT_NEEDED: &str =
    "`map` and `filter` work on the list itself and give a new one, so leave this out";

const BY_ITS_ORDER: &str = "To sort by the items' own order, write `.sorted()`";
const BY_A_FUNCTION: &str =
    "With a function that says which of two comes first, write `.sortedWith(…)`";
const EVERY_ONE: &str =
    "To change every one, as with a `g`, write for example: `.replaceAll(\" \", with: \"-\")`";
const ONLY_THE_FIRST: &str =
    "To change only the first one, write for example: `.replaceFirst(\" \", with: \"-\")`";
const AS_PEOPLE_DO: &str = "Write `text.compare(a, b)`, which gives the order that people expect";
const LIKE_A_DIE: &str = "Write `random.whole(1, 6)`. Both ends can come up";

const BACK_IN_TIME: &str = "To go back in time, write a `-`, for example: `time.now() - 30d`";
const RIGHT_NOW: &str = "To get the current time, write `time.now()`";

const IN_THE_MARKUP: &str =
    "Put a `SafeHtml` into the markup, for example: `<div>@{post.body}</div>`";
const TO_ANOTHER_PAGE: &str =
    "To go to another page, use `navigate`, for example: `navigate(\"/settings\")`";
const ON_THE_SERVER: &str = "Declare the cookie in a server file, for example: `cookie Currency currency`. The server reads and sets it";
const A_PICKED_FILE: &str =
    "A picked file is an `Upload`, so read it with `upload.text()` or `upload.bytes()`";
const ASKS_TOO: &str = "Use `push.subscribe()`, which asks for the permission too";
const GOES_THERE: &str = "<button on:click=@{() => navigate(\"/settings\")}>Settings</button>";

/// The type, its words, what Laros has for them, and a line that has one of them for `WORD`. The same line
/// is right with the name that Laros has. A word with an ` =` is a field that only an assignment is left out of, so the
/// line has the field's name itself.
type Row = (&'static str, &'static [&'static str], Laros, &'static str);

#[rustfmt::skip]
const ROWS: &[Row] = &[
    ("Action", &["value", "error"], Instead(IN_STATUS, "<div>@match (save.status) { Done(value) => <p>@{value}</p>; Failed(e) => <p>Try again</p>; null | Pending => nothing }</div>"), "<p>@{«save.WORD»}</p>"),
    ("Cookie", &["get"], Called("value"), "log.info(\"v\", v: «city.WORD»)"),
    ("Cookie", &["delete", "remove"], Called("clear"), "«city.WORD»()"),
    ("Draft", &["isDirty"], Called("edited"), "<button disabled=@{«draft.WORD»}>Save</button>"),
    ("FailedFacts", &["partial"], Instead(ONLY_A_STREAM, "<div>@match (note) { Failed(e, f) => <p>@{f.previous ?? \"\"}</p>; Pending | Done => nothing }</div>"), "<div>@match (note) { Failed(e, f) => <p>@{«f.WORD»}</p>; Pending | Done => nothing }</div>"),
    ("FailedRun", &["partial"], Instead(ONLY_A_STREAM_OF_A_RUN, "<div>@match (save.status) { Failed(e, f) => <p>@{f.input}</p>; null | Pending | Done => nothing }</div>"), "<div>@match (save.status) { Failed(e, f) => <p>@{«f.WORD»}</p>; null | Pending | Done => nothing }</div>"),
    ("Field", &["error"], Called("check"), "if («email.WORD» is Invalid) { <p>Look again</p> }"),
    ("Field", &["isDirty"], Called("edited"), "<button disabled=@{«form.email.WORD»}>Save</button>"),
    ("Field", &["value"], Instead(IS_ITS_VALUE, "<p>@{form.email}</p>"), "<p>@{«form.email.WORD»}</p>"),
    ("Form", &["isDirty"], Called("edited"), "<button disabled=@{«form.WORD»}>Save</button>"),
    ("Form", &["value", "error"], Instead(IN_STATUS, "<div>@match (form.status) { Done(value) => <p>Saved</p>; Failed(e) => <p>Try again</p>; null | Pending => nothing }</div>"), "<p>@{«form.WORD»}</p>"),
    ("Instant", &["now"], Instead(RIGHT_NOW, "log.info(\"v\", v: time.now())"), "log.info(\"v\", v: «Instant.WORD»())"),
    ("Instant", &["subtract"], Instead(BACK_IN_TIME, "log.info(\"v\", v: time.now() - 30d)"), "log.info(\"v\", v: «time.now().WORD»(30d))"),
    ("Link", &["path"], Called("text"), "log.info(\"v\", v: «Link.parse(word).orBug(\"it's ours\").WORD»)"),
    ("List", &["len", "size"], Called("length"), "log.info(\"v\", v: «names.WORD»)"),
    ("List", &["push"], Called("append"), "«names.WORD»(\"Ravi\")"),
    ("List", &["concat"], Called("appendedAll"), "log.info(\"v\", v: «names.WORD»(given))"),
    ("List", &["unshift"], Called("prepend"), "«names.WORD»(\"Ravi\")"),
    ("List", &["splice"], Called("insert"), "«names.WORD»(\"Ravi\", at: 0)"),
    ("List", &["toSorted"], Either([BY_ITS_ORDER, BY_A_FUNCTION], ["log.info(\"v\", v: names.sorted())", "log.info(\"v\", v: names.sortedWith((string a, string b) => b.compare(a)))"]), "log.info(\"v\", v: «names.WORD»((string a, string b) => b.compare(a)))"),
    ("List", &["includes", "contains"], Called("has"), "log.info(\"v\", v: «names.WORD»(\"Ravi\"))"),
    ("List", &["findIndex"], Called("indexWhere"), "log.info(\"v\", v: «names.WORD»((string n) => n == \"Ravi\"))"),
    ("List", &["some"], Called("any"), "log.info(\"v\", v: «names.WORD»((string n) => n == \"Ravi\"))"),
    ("List", &["every"], Called("all"), "log.info(\"v\", v: «names.WORD»((string n) => n == \"Ravi\"))"),
    ("List", &["iter", "collect"], Instead(NOT_NEEDED, "log.info(\"v\", v: names)"), "log.info(\"v\", v: «names.WORD»())"),
    ("List", &["slice"], Parts("log.info(\"v\", v: names.skip(2).take(3))"), "log.info(\"v\", v: «names.WORD»(2, 5))"),
    ("List", &["groupBy"], Called("groupedBy"), "log.info(\"v\", v: «names.WORD»((string n) => n.length))"),
    ("List", &["clone"], Instead(NO_COPY, "names = given"), "names = «given.WORD»()"),
    ("Map", &["len", "size"], Called("length"), "log.info(\"v\", v: «ages.WORD»)"),
    ("Map", &["delete"], Called("remove"), "«ages.WORD»(\"Ravi\")"),
    ("Map", &["containsKey"], Called("has"), "log.info(\"v\", v: «ages.WORD»(\"Ravi\"))"),
    ("Map", &["fromEntries"], Called("from"), "ages = «Map.WORD»(ages.entries)"),
    ("Map", &["get"], Instead("Write the key in `[ ]`, for example: `ages[\"Meera\"]`", "log.info(\"v\", v: ages[\"Ravi\"])"), "log.info(\"v\", v: «ages.WORD»(\"Ravi\"))"),
    ("Map", &["clone"], Instead(NO_COPY, "ages = counted"), "ages = «counted.WORD»()"),
    ("Set", &["len", "size"], Called("length"), "log.info(\"v\", v: «tags.WORD»)"),
    ("Set", &["delete"], Called("remove"), "«tags.WORD»(\"tea\")"),
    ("Set", &["contains"], Called("has"), "log.info(\"v\", v: «tags.WORD»(\"tea\"))"),
    ("Set", &["clone"], Instead(NO_COPY, "tags = seen"), "tags = «seen.WORD»()"),
    ("PendingFacts", &["partial"], Instead(NOTHING_REPORTED, "<div>@match (note) { Pending(p) => <p class:slow=@{p.slow}>Loading</p>; Done | Failed => nothing }</div>"), "<div>@match (note) { Pending(p) => <p>@{«p.WORD»}</p>; Done | Failed => nothing }</div>"),
    ("PlainDate", &["dayOfWeek"], Called("weekday"), "if («PlainDate(\"2027-01-01\").WORD» is Sunday) {}"),
    ("PlainDate", &["subtract"], Called("minus"), "log.info(\"v\", v: «PlainDate(\"2027-01-01\").WORD»(days: 1))"),
    ("PlainDateTime", &["dayOfWeek"], Called("weekday"), "if («PlainDateTime(\"2027-01-01T09:00\").WORD» is Sunday) {}"),
    ("Result", &["unwrap", "expect"], Called("orBug"), "log.info(\"v\", v: «saved.WORD»(\"it's saved\"))"),
    ("Result", &["clone"], Instead(NO_COPY, "again = saved"), "again = «saved.WORD»()"),
    ("crypto", &["createHash"], Called("hash"), "log.info(\"v\", v: «crypto.WORD»(word).toHex())"),
    ("crypto", &["createHmac"], Called("hmac"), "log.info(\"v\", v: «crypto.WORD»(word, key: \"key\").toHex())"),
    ("crypto", &["getRandomValues"], Instead("Write `random.bytes(16)`, with the number of bytes you need", "log.info(\"v\", v: random.bytes(16).toHex())"), "log.info(\"v\", v: «crypto.WORD»(16))"),
    ("crypto", &["randomUUID"], Instead("Write `random.uuid()`", "log.info(\"v\", v: random.uuid())"), "log.info(\"v\", v: «crypto.WORD»())"),
    ("crypto", &["subtle"], Instead(A_DIGEST, "log.info(\"v\", v: crypto.hash(word).toHex())"), "log.info(\"v\", v: «crypto.WORD».digest(\"SHA-256\", word))"),
    ("crypto", &["timingSafeEqual"], Called("safeEqual"), "log.info(\"v\", v: «crypto.WORD»(word, \"tea\"))"),
    ("dom.Document", &["cookie"], Instead(ON_THE_SERVER, "<button on:click=@{() => log.info(\"v\", v: dom.document.title)}>a</button>"), "<button on:click=@{() => log.info(\"v\", v: «dom.document.WORD»)}>a</button>"),
    ("dom.Document", &["location ="], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => { «dom.document.location» = \"/settings\" }}>a</button>"),
    ("dom.Document", &["write", "writeln"], Instead(IN_THE_MARKUP, "<div>@{body}</div>"), "<button on:click=@{() => «dom.document.WORD»(\"<b>a</b>\")}>a</button>"),
    ("dom.Element", &["insertAdjacentHTML"], Instead(IN_THE_MARKUP, "<div>@{body}</div>"), "function void draw(dom.Element box) { «box.WORD»(\"beforeend\", \"<b>a</b>\") }"),
    ("dom.Element", &["innerHTML ="], Instead(IN_THE_MARKUP, "<div>@{body}</div>"), "function void draw(dom.Element box) { «box.innerHTML» = \"<b>a</b>\" }"),
    ("dom.Element", &["outerHTML ="], Instead(IN_THE_MARKUP, "<div>@{body}</div>"), "function void draw(dom.Element box) { «box.outerHTML» = \"<b>a</b>\" }"),
    ("dom.History", &["pushState", "replaceState"], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => «dom.history.WORD»(null, \"\", \"/settings\")}>a</button>"),
    ("dom.Location", &["assign", "replace"], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => «dom.location.WORD»(\"/settings\")}>a</button>"),
    ("dom.Location", &["href ="], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => { «dom.location.href» = \"/settings\" }}>a</button>"),
    ("dom.Navigation", &["navigate"], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => «dom.navigation.WORD»(\"/settings\")}>a</button>"),
    ("dom.PushManager", &["subscribe"], Instead(ASKS_TOO, "Action<void, PushSubscription, PushRefusal> turnOn = action(() => push.subscribe())"), "function void ask(dom.PushManager manager) { «manager.WORD»() }"),
    ("dom.ShadowRoot", &["innerHTML ="], Instead(IN_THE_MARKUP, "<div>@{body}</div>"), "function void draw(dom.ShadowRoot root) { «root.innerHTML» = \"<b>a</b>\" }"),
    ("dom.Window", &["FileReader"], Instead(A_PICKED_FILE, "Action<void, string, JsError> read = action(() => file.text())"), "<button on:click=@{() => «dom.WORD»()}>a</button>"),
    ("dom.Window", &["location ="], Instead(TO_ANOTHER_PAGE, GOES_THERE), "<button on:click=@{() => { «dom.location» = \"/settings\" }}>a</button>"),
    ("typeof dom.Notification", &["requestPermission"], Instead(ASKS_TOO, "Action<void, PushSubscription, PushRefusal> turnOn = action(() => push.subscribe())"), "<button on:click=@{() => «dom.Notification.WORD»()}>a</button>"),
    ("random", &["between", "int", "integer", "range"], Instead(LIKE_A_DIE, "log.info(\"v\", v: random.whole(1, 6))"), "log.info(\"v\", v: «random.WORD»(1, 6))"),
    ("random", &["choice"], Called("pick"), "log.info(\"v\", v: «random.WORD»(names))"),
    ("Stream", &["poll"], Instead(ALREADY_SENDS, "<div>@match (answer) { Pending(p) => <p>@{p.partial.length}</p>; Done | Failed => nothing }</div>"), "<button on:click=@{() => «answer.WORD»(5s)}>Ask again</button>"),
    ("number", &["parseInt", "parseFloat"], Called("parse"), "log.info(\"v\", v: «number.WORD»(word))"),
    ("number", &["toString"], Instead(IN_TEXT, "log.info(\"v\", v: \"@{size}\")"), "log.info(\"v\", v: «size.WORD»())"),
    ("number", &["toFixed"], Instead(FIXED, "log.info(\"v\", v: text.fixed(size, places: 2))"), "log.info(\"v\", v: «size.WORD»(2))"),
    ("string", &["len", "size"], Called("length"), "log.info(\"v\", v: «word.WORD»)"),
    ("string", &["charAt"], Called("characters"), "log.info(\"v\", v: «word.WORD»)"),
    ("string", &["lower", "toLower"], Called("toLowerCase"), "log.info(\"v\", v: «word.WORD»())"),
    ("string", &["upper", "toUpper"], Called("toUpperCase"), "log.info(\"v\", v: «word.WORD»())"),
    ("string", &["contains"], Called("includes"), "log.info(\"v\", v: «word.WORD»(\"tea\"))"),
    ("string", &["slice", "substring", "substr"], Parts("log.info(\"v\", v: word.take(2))"), "log.info(\"v\", v: «word.WORD»(0, 2))"),
    ("string", &["localeCompare"], Instead(AS_PEOPLE_DO, "log.info(\"v\", v: text.compare(word, \"tea\"))"), "log.info(\"v\", v: «word.WORD»(\"tea\"))"),
    ("string", &["replace"], Either([EVERY_ONE, ONLY_THE_FIRST], ["log.info(\"v\", v: word.replaceAll(\" \", with: \"-\"))", "log.info(\"v\", v: word.replaceFirst(\" \", with: \"-\"))"]), "log.info(\"v\", v: «word.WORD»(\" \", \"-\"))"),
    ("string", &["match", "exec"], Called("find"), "log.info(\"v\", v: «word.WORD»(regex(\"[a-z]+\")))"),
    ("string", &["matchAll"], Called("findAll"), "log.info(\"v\", v: «word.WORD»(regex(\"[a-z]+\")))"),
    ("string", &["toString"], Instead(IN_TEXT, "log.info(\"v\", v: \"@{word}\")"), "log.info(\"v\", v: «word.WORD»())"),
    ("ZonedDateTime", &["dayOfWeek"], Called("weekday"), "if («ZonedDateTime(\"2026-03-28T09:00+00:00[Europe/London]\").WORD» is Sunday) {}"),
    ("ZonedDateTime", &["toPlainDate"], Called("date"), "log.info(\"v\", v: «ZonedDateTime(\"2026-03-28T09:00+00:00[Europe/London]\").WORD»)"),
];

/// The errors in a component with `line`, for the types that only a component or a page has and those of the browser, and
/// in a function with it for all others.
fn errors(ty: &str, line: &str, messages: &[Message]) -> (Vec<RenderedDiag>, Vec<RenderedDiag>) {
    if IN_A_COMPONENT.contains(&ty) || ty.contains("dom.") {
        let marked = format!(
            "record SignUp {{ string email }}
record SignUpError {{}}
component Fields(
  Form<SignUp, void, SignUpError> form, Draft<SignUp> draft, Field<string> email, Stream<string, SignUpError> answer,
  Async<string, SignUpError> note, Action<string, string, SignUpError> save, SafeHtml body, Upload file,
) {{
  <input field=@{{email}} />
  {line}
}}
"
        );
        let (text, expected) = unmarked(COMPONENT, &marked, messages);
        return (errors_of_all_stages(COMPONENT, &text), expected);
    }
    let marked = format!(
        "record SaveError {{}}
cookie string {COOKIE}
function void f(List<string> given, Map<string, number> counted, Set<string> seen, Result<string, SaveError> saved, number size, string word, Pii<string> email) {{
  mut List<string> names = given
  mut Map<string, number> ages = counted
  mut Set<string> tags = seen
  mut Result<string, SaveError> again = saved
  {line}
}}
"
    );
    let (text, expected) = unmarked(PATH, &marked, messages);
    (errors_of_all_stages(PATH, &text), expected)
}

fn either(owner: &str, foreign: &str, first: &str, second: &str) -> Message {
    T014::ForeignEither {
        owner,
        foreign,
        first,
        second,
    }
    .into()
}

#[test]
fn a_name_of_another_language_has_its_error_alone_and_the_name_that_laros_has_has_none() {
    let mut wrong = Vec::new();
    let mut check = |ty: &str, line: &str, messages: &[Message]| {
        let (found, expected) = errors(ty, line, messages);
        if found != expected {
            wrong.push(format!("{line} has {found:#?}\n  and not {expected:#?}"));
        }
    };
    for &(ty, words, ref laros, line) in ROWS {
        // The details of a state have no type that code can write either.
        let owner = match ty {
            "Cookie" => COOKIE,
            "FailedFacts" | "FailedRun" => "f",
            "PendingFacts" => "p",
            // What the window has stands behind the module's name.
            "dom.Window" => "dom",
            ty => ty,
        };
        for &foreign in words {
            let message = match *laros {
                Called(member) => T014::ForeignMember {
                    owner,
                    foreign,
                    member,
                }
                .into(),
                Instead(guidance, _) => T014::ForeignGuidance {
                    owner,
                    foreign,
                    guidance,
                }
                .into(),
                Either([first, second], _) => either(owner, foreign, first, second),
                Parts(_) => T014::ForeignParts { owner, foreign }.into(),
            };
            let line = line.replace("WORD", foreign);
            check(ty, &line, &[message]);
        }
        let right = match laros {
            Called(member) => vec![line.replace("WORD", member).replace(['«', '»'], "")],
            Instead(_, right) | Parts(right) => vec![(*right).to_owned()],
            Either(_, right) => right.map(str::to_owned).into(),
        };
        for right in right {
            check(ty, &right, &[]);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// `slice` and `substring` have a name for each part, and the error shows each of them in use.
#[test]
fn each_part_that_the_error_shows_can_be_had_of_a_list_and_of_a_text() {
    let parts = Message::from(T014::ForeignParts {
        owner: "string",
        foreign: "slice",
    });
    let help = parts.help(&NoSource);
    let calls: Vec<&str> = help.split('`').skip(1).step_by(2).collect();
    assert_eq!(
        calls,
        [
            ".take(2)",
            ".skip(1)",
            ".skip(2).take(3)",
            ".takeLast(2)",
            ".skipLast(1)"
        ]
    );
    for call in calls {
        for (ty, value) in [("List", "names"), ("string", "word"), ("string", "email")] {
            let (found, _) = errors(ty, &format!("log.info(\"v\", v: {value}{call})"), &[]);
            assert_eq!(found, [], "{value}{call}");
        }
    }
    // Personal data is called by the name of what's in it.
    let line = "log.info(\"v\", v: «email.slice»(0, 2))";
    let (found, expected) = errors("string", line, &[parts]);
    assert_eq!(found, expected);
}

/// In JavaScript, a pattern with a `g` changes every match, and one without it the first alone. In Laros the name says so.
#[test]
fn a_pattern_can_be_replaced_everywhere_or_once() {
    let line = "log.info(\"v\", v: «word.replace»(regex(\"[^a-z]+\"), \"\"))";
    let message = either("string", "replace", EVERY_ONE, ONLY_THE_FIRST);
    let (found, expected) = errors("string", line, &[message]);
    assert_eq!(found, expected);
    for name in ["replaceAll", "replaceFirst"] {
        let right = format!("log.info(\"v\", v: word.{name}(regex(\"[^a-z]+\"), with: \"\"))");
        assert_eq!(errors("string", &right, &[]).0, [], "{name}");
    }
}

/// Without this, a row could be added to the table and never be tested.
#[test]
fn the_rows_above_are_the_whole_table_of_the_compiler() {
    // Every text in the table's file is tried as a type and as a word, so the test doesn't read its rows.
    let texts: BTreeSet<&str> = include_str!("../../../laros-diagnostics/src/words/members.rs")
        .split('"')
        .collect();
    let of_the_compiler: BTreeSet<_> = texts
        .iter()
        .flat_map(|owner| texts.iter().map(move |word| (*owner, *word)))
        .filter_map(|(owner, word)| {
            let laros = match member_word(owner, word)? {
                MemberWord::Member(it) | MemberWord::Guidance(it) => [it, ""],
                MemberWord::Either(first, second) => [first, second],
                MemberWord::Parts => ["", ""],
            };
            Some((owner, word, laros))
        })
        .collect();
    let above: BTreeSet<_> = ROWS
        .iter()
        .flat_map(|(owner, words, laros, _)| {
            let laros = match *laros {
                Called(laros) | Instead(laros, _) => [laros, ""],
                Either(both, _) => both,
                Parts(_) => ["", ""],
            };
            words.iter().map(move |word| (*owner, *word, laros))
        })
        .collect();
    assert_eq!(of_the_compiler, above);
}

#[test]
fn each_name_that_laros_has_instead_is_a_function_or_fact_of_the_type() {
    let is_there = |owner: &str, member: &str| {
        let is_its = |file: &&LibraryFile| {
            matches!(file.owner(), LibraryOwner::Std(id) if id.name() == owner)
                || matches!(file.owner(), LibraryOwner::Declaration(name) if name == owner)
        };
        let file = LibraryFile::all().find(is_its).expect("a file of the type");
        let member = Name::new(member);
        let is_a_function = [true, false]
            .iter()
            .any(|&on_a_value| !LibraryFile::forms(file.owner(), &member, on_a_value).is_empty());
        let facts = file.facts().or_else(|| file.type_named(owner));
        let facts = facts.and_then(|facts| file.signature(&facts.key));
        let is_a_fact = facts.is_some_and(|(body, _)| {
            let mut names = body.fields.iter().map(|&it| &body.locals[it].name);
            names.any(|name| *name == member)
        });
        is_a_function || is_a_fact
    };
    let mut missing = Vec::new();
    for (owner, _, laros, _) in ROWS {
        if let Called(member) = laros
            && !is_there(owner, member)
        {
            missing.push(format!("{owner}.{member}"));
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// The table is for the library's types. A project's own type may have a function called `push`.
#[test]
fn a_type_of_the_project_calls_its_functions_as_it_likes() {
    let cart = "record Cart { List<string> items }\n";
    let push = "impl Cart {\n  function Cart push(string item) { return self.with(items: self.items.appended(item)) }\n}\n";
    let call = "function Cart f(Cart cart) { return «cart.push»(\"tea\") }\n";

    let with_it = format!("{cart}{push}{call}").replace(['«', '»'], "");
    assert_eq!(errors_of_all_stages(PATH, &with_it), []);

    let no_such = T014::NoSuchMember {
        ty: "Cart",
        name: "push",
    }
    .into();
    let (without_it, expected) = unmarked(PATH, &format!("{cart}{call}"), &[no_such]);
    assert_eq!(errors_of_all_stages(PATH, &without_it), expected);
}
