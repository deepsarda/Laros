//! What people call the functions and facts of a type in another language: `names.push(x)`. The type
//! of the value before the `.` decides, so only the type checker asks.

/// What Laros has for a member with a name of another language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberWord {
    /// A member of the same type.
    Member(&'static str),
    /// Nothing with a name: a sentence without its `.` says what to do. It's the help of the error.
    Guidance(&'static str),
    /// Two members, for two things that the name stands for. Each is a sentence like that of `Guidance`.
    Either(&'static str, &'static str),
    /// Several members, one for each part that somebody may want: the first two, all but the first, some in the
    /// middle. [`T014`](crate::messages::T014) lists them.
    Parts,
}

/// What Laros has for `word` on the type `owner`, if the table has it.
#[must_use]
pub fn member_word(owner: &str, word: &str) -> Option<MemberWord> {
    let row = ROWS
        .iter()
        .find(|(of, words, _)| *of == owner && words.contains(&word));
    row.map(|&(.., laros)| laros)
}

const FIXED: MemberWord =
    MemberWord::Guidance("Write `text.fixed` instead, for example: `text.fixed(n, places: 2)`");
const IN_TEXT: MemberWord = MemberWord::Guidance("Put it in a text, for example: `\"@{value}\"`");
const IS_ITS_VALUE: MemberWord =
    MemberWord::Guidance("The field itself gives its value, for example: `form.email`");
const NO_COPY: MemberWord =
    MemberWord::Guidance("Each variable has a value of its own, so leave this out");
const NOT_NEEDED: MemberWord = MemberWord::Guidance(
    "`map` and `filter` work on the list itself and give a new one, so leave this out",
);
const ALREADY_SENDS: MemberWord =
    MemberWord::Guidance("A stream sends its own updates, so leave this out");

const ONLY_A_STREAM: MemberWord = MemberWord::Guidance(
    "Only a stream keeps what arrived before it failed. The last value that loaded is in `previous`",
);
const ONLY_A_STREAM_OF_A_RUN: MemberWord =
    MemberWord::Guidance("Only a stream keeps what arrived before it failed, so leave this out");
const NOTHING_REPORTED: MemberWord = MemberWord::Guidance(
    "It's there for a stream, and for a function that says how far it is with `reports`",
);
const IN_STATUS: MemberWord = MemberWord::Guidance(
    "Use a `match` on its `status` to get what came out, with the cases `Done(value)` and `Failed(e)`",
);

const WEEKDAY: MemberWord = MemberWord::Member("weekday");
const MARKUP: MemberWord = MemberWord::Guidance(
    "Put a `SafeHtml` into the markup, for example: `<div>@{post.body}</div>`",
);
const NAVIGATE: MemberWord = MemberWord::Guidance(
    "To go to another page, use `navigate`, for example: `navigate(\"/settings\")`",
);
const COOKIE: MemberWord = MemberWord::Guidance(
    "Declare the cookie in a server file, for example: `cookie Currency currency`. The server reads and sets it",
);
const UPLOAD: MemberWord = MemberWord::Guidance(
    "A picked file is an `Upload`, so read it with `upload.text()` or `upload.bytes()`",
);
const PUSH: MemberWord =
    MemberWord::Guidance("Use `push.subscribe()`, which asks for the permission too");

/// The type, the names of other languages, and what Laros has for them. The types of the browser have the names that
/// `dom` leaves out, and a field that can only be read has an ` =` behind its name. `partial` is a name of Laros, and is
/// there for some calls only.
#[rustfmt::skip]
const ROWS: &[(&str, &[&str], MemberWord)] = &[
    ("Action", &["value", "error"], IN_STATUS),
    ("Cookie", &["get"], MemberWord::Member("value")),
    ("Cookie", &["delete", "remove"], MemberWord::Member("clear")),
    ("Draft", &["isDirty"], MemberWord::Member("edited")),
    ("crypto", &["randomUUID"], MemberWord::Guidance("Write `random.uuid()`")),
    ("crypto", &["getRandomValues"], MemberWord::Guidance("Write `random.bytes(16)`, with the number of bytes you need")),
    ("crypto", &["subtle"], MemberWord::Guidance("`crypto.hash(text)` makes a digest, and `crypto.hmac(text, key: secret)` signs one")),
    ("crypto", &["createHash"], MemberWord::Member("hash")),
    ("crypto", &["createHmac"], MemberWord::Member("hmac")),
    ("crypto", &["timingSafeEqual"], MemberWord::Member("safeEqual")),
    ("dom.Document", &["cookie"], COOKIE),
    ("dom.Document", &["location ="], NAVIGATE),
    ("dom.Document", &["write", "writeln"], MARKUP),
    ("dom.Element", &["insertAdjacentHTML", "innerHTML =", "outerHTML ="], MARKUP),
    ("dom.History", &["pushState", "replaceState"], NAVIGATE),
    ("dom.Location", &["assign", "replace", "href ="], NAVIGATE),
    ("dom.Navigation", &["navigate"], NAVIGATE),
    ("dom.PushManager", &["subscribe"], PUSH),
    ("dom.ShadowRoot", &["innerHTML ="], MARKUP),
    ("dom.Window", &["FileReader"], UPLOAD),
    ("dom.Window", &["location ="], NAVIGATE),
    ("typeof dom.Notification", &["requestPermission"], PUSH),
    ("FailedFacts", &["partial"], ONLY_A_STREAM),
    ("FailedRun", &["partial"], ONLY_A_STREAM_OF_A_RUN),
    ("Field", &["error"], MemberWord::Member("check")),
    ("Field", &["isDirty"], MemberWord::Member("edited")),
    ("Field", &["value"], IS_ITS_VALUE),
    ("Form", &["isDirty"], MemberWord::Member("edited")),
    ("Form", &["value", "error"], IN_STATUS),
    ("Instant", &["now"], MemberWord::Guidance("To get the current time, write `time.now()`")),
    ("Instant", &["subtract"], MemberWord::Guidance("To go back in time, write a `-`, for example: `time.now() - 30d`")),
    ("Link", &["path"], MemberWord::Member("text")),
    ("List", &["len", "size"], MemberWord::Member("length")),
    ("List", &["push"], MemberWord::Member("append")),
    ("List", &["concat"], MemberWord::Member("appendedAll")),
    ("List", &["unshift"], MemberWord::Member("prepend")),
    ("List", &["splice"], MemberWord::Member("insert")),
    ("List", &["toSorted"], MemberWord::Either("To sort by the items' own order, write `.sorted()`", "With a function that says which of two comes first, write `.sortedWith(…)`")),
    ("List", &["includes", "contains"], MemberWord::Member("has")),
    ("List", &["findIndex"], MemberWord::Member("indexWhere")),
    ("List", &["some"], MemberWord::Member("any")),
    ("List", &["every"], MemberWord::Member("all")),
    ("List", &["iter", "collect"], NOT_NEEDED),
    ("List", &["slice"], MemberWord::Parts),
    ("List", &["groupBy"], MemberWord::Member("groupedBy")),
    ("List", &["clone"], NO_COPY),
    ("Map", &["len", "size"], MemberWord::Member("length")),
    ("Map", &["delete"], MemberWord::Member("remove")),
    ("Map", &["containsKey"], MemberWord::Member("has")),
    ("Map", &["fromEntries"], MemberWord::Member("from")),
    ("Map", &["get"], MemberWord::Guidance("Write the key in `[ ]`, for example: `ages[\"Meera\"]`")),
    ("Map", &["clone"], NO_COPY),
    ("Set", &["len", "size"], MemberWord::Member("length")),
    ("Set", &["delete"], MemberWord::Member("remove")),
    ("Set", &["contains"], MemberWord::Member("has")),
    ("Set", &["clone"], NO_COPY),
    ("Result", &["unwrap", "expect"], MemberWord::Member("orBug")),
    ("Result", &["clone"], NO_COPY),
    ("number", &["parseInt", "parseFloat"], MemberWord::Member("parse")),
    ("number", &["toString"], IN_TEXT),
    ("number", &["toFixed"], FIXED),
    ("PendingFacts", &["partial"], NOTHING_REPORTED),
    ("PlainDate", &["dayOfWeek"], WEEKDAY),
    ("PlainDate", &["subtract"], MemberWord::Member("minus")),
    ("PlainDateTime", &["dayOfWeek"], WEEKDAY),
    ("Stream", &["poll"], ALREADY_SENDS),
    ("random", &["between", "int", "integer", "range"], MemberWord::Guidance("Write `random.whole(1, 6)`. Both ends can come up")),
    ("random", &["choice"], MemberWord::Member("pick")),
    ("string", &["len", "size"], MemberWord::Member("length")),
    ("string", &["charAt"], MemberWord::Member("characters")),
    ("string", &["lower", "toLower"], MemberWord::Member("toLowerCase")),
    ("string", &["upper", "toUpper"], MemberWord::Member("toUpperCase")),
    ("string", &["contains"], MemberWord::Member("includes")),
    ("string", &["slice", "substring", "substr"], MemberWord::Parts),
    ("string", &["localeCompare"], MemberWord::Guidance("Write `text.compare(a, b)`, which gives the order that people expect")),
    ("string", &["replace"], MemberWord::Either("To change every one, as with a `g`, write for example: `.replaceAll(\" \", with: \"-\")`", "To change only the first one, write for example: `.replaceFirst(\" \", with: \"-\")`")),
    ("string", &["match", "exec"], MemberWord::Member("find")),
    ("string", &["matchAll"], MemberWord::Member("findAll")),
    ("string", &["toString"], IN_TEXT),
    ("ZonedDateTime", &["dayOfWeek"], WEEKDAY),
    ("ZonedDateTime", &["toPlainDate"], MemberWord::Member("date")),
];
