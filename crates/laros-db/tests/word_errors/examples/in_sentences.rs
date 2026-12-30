//! Correct code with the names and signs that the rows' sentences mention, where no example has them.

use super::Around;
use super::programs::{
    COMPONENT_FILE, IN_A_HANDLER, IN_A_TAG, PARAMETER, ROUTE_FILE, SERVER_FILE, STATEMENT,
    USES_A_STORE, VALUE, VARIABLE,
};

pub(super) const MORE_CODE: &[(Around, &[&str])] = &[
    (
        VALUE,
        &[
            "time.elapsed()",
            "math.e",
            "math.pi",
            "math.round(count)",
            "math.maxSafeWhole",
            "math.isFinite(count)",
            "math.isWhole(count)",
            "math.isNaN(count)",
            "random.number()",
            "random.uuid()",
            "[1ms, 1m, 1h, 1d]",
            "regex(\"[a-z]+\", ignoreCase: true)",
            "text.replaceAll(regex(\"[^a-z]\"), with: \"\")",
            "text.replaceFirst(\" \", with: \"-\")",
            "Bytes.fromBase64(text)",
            "Url.decode(text)",
            "List.range(0, 11)",
        ],
    ),
    (
        VARIABLE,
        &[
            "string? found = name\n  if (found == null) { return }",
            "List<string> names = []",
            "Set<string> tags = Set()",
        ],
    ),
    (
        STATEMENT,
        &["for (Task task of tasks) { if (open) { continue }; log.info(task.title) }"],
    ),
    (
        IN_A_HANDLER,
        &[
            "dom.window.alert(\"a\")",
            "dom.window.print()",
            "dom.history.back()",
            "log.info(\"a\", v: dom.window.location.href)",
            "log.info(\"a\", v: dom.navigator.language)",
        ],
    ),
    (
        PARAMETER,
        &[
            "Regex pattern",
            "DecodeError e",
            "dom.CanvasRenderingContext2D pen",
            "dom.AnimationEvent e",
            "dom.SubmitEvent e",
            "dom.InputEvent e",
            "dom.Event e",
        ],
    ),
    (
        IN_A_TAG,
        &[
            "\\{ \\}",
            "@match (http.browser.get<string>(\"https://example.com\")) { Pending => name; Ok(rates) => rates; Err(error) => text }",
        ],
    ),
    (
        SERVER_FILE,
        &[
            "import { cwd } from \"node:process\"",
            "union CountError = Offline\n@public expose function Stream<string, CountError> words() { send(\"a\") }",
        ],
    ),
    (
        ROUTE_FILE,
        &[
            "@public @post function Response add(Request request) { … }",
            "@public @put function Response replace(Request request) { … }",
            "@public @patch function Response change(Request request) { … }",
            "@public @delete function Response remove(Request request) { … }",
        ],
    ),
    (
        COMPONENT_FILE,
        &["import hero from \"./hero.png\"\ncomponent A() { <Image src=@{hero} alt=\"\" /> }"],
    ),
    (USES_A_STORE, &["component A() { <Theme><p>a</p></Theme> }"]),
];

/// What a sentence shows that isn't a piece of a program: files, the shape of a value in markup, and a
/// part of the word that the reader wrote, like the `new` of `new Map` and the `g` of `/a/g`.
pub(super) const NO_PIECE_OF_A_PROGRAM: [&str; 10] = [
    "app.config.lr",
    ".server.lr",
    "bindings/",
    "@{ }",
    "Some( )",
    "{{ }}",
    "#[…]",
    "g",
    "new",
    "type",
];
