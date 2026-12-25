//! A call of React's, of Node's, of another language's or of a word of Laros's own as the value of a `const`, a `let` or a
//! `var`: "both together are one error, whose advice is the Laros form" (API reference → 3.10
//! JavaScript globals and what replaces them).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::classes::SERVER;
use super::{FILE, IN_A_COMPONENT, Piece, Place, Row, STATEMENT, VALUE, row};

const STORE: Place = ("lib/a.store.lr", "§\n");
/// A component that reads the store `Theme` of [`super::THEME`].
const READS_A_STORE: Place = (
    "components/a.component.lr",
    "import { Theme } from \"../lib/theme.store\"\n§\n",
);

/// `S156`, for a declaration in a component.
const fn declared(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S156, IN_A_COMPONENT, mistake, pieces)
}

/// A piece that's a whole declaration of a component's.
const fn all(piece: &'static str) -> Piece {
    Write(piece, IN_A_COMPONENT, piece)
}

/// `S156`, for a declaration in a function, whose value has another form in Laros.
const fn given(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::S156, STATEMENT, mistake, pieces)
}

const REF: Piece = Write(
    "ref",
    IN_A_COMPONENT,
    "ref dom.HTMLDivElement box\n  <div ref=@{box}></div>",
);
const MUT: Piece = Write("mut", IN_A_COMPONENT, "mut number box = 0");
const BOX: Piece = Write(
    "ref dom.HTMLDivElement box",
    IN_A_COMPONENT,
    "ref dom.HTMLDivElement box\n  <div ref=@{box}></div>",
);
const USE_OF_BOX: Piece = Write(
    "box",
    IN_A_COMPONENT,
    "ref dom.HTMLDivElement box\n  effect { log.info(box) }\n  <div ref=@{box}></div>",
);

pub(super) const ROWS: &[Row] = &[
    declared("const count = useState(0)", &[all("mut number count = 0")]),
    declared(
        "const [count, setCount] = useState(0)",
        &[
            all("mut number count = 0"),
            Write(
                "count = …",
                IN_A_COMPONENT,
                "mut number count = 0\n  function void add() { count = count + 1 }",
            ),
            Theirs("setCount(…)"),
        ],
    ),
    // The code doesn't tell what each of these gives.
    declared("const { x } = useState(0)", &[all("mut number count = 0")]),
    declared(
        "const { x } = useMemo(() => 1, [])",
        &[Write("derived", IN_A_COMPONENT, "derived number total = 1")],
    ),
    declared("const { x } = useCallback(() => 1, [])", &[]),
    declared(
        "const { x } = require(a)",
        &[Write("import", FILE, "import * as fs from \"node:fs\"")],
    ),
    declared(
        "const total = useMemo(() => 1, [])",
        &[all("derived number total = 1")],
    ),
    declared(
        "let total = useMemo(() => a + b, [a, b])",
        &[Write(
            "derived … total = …",
            IN_A_COMPONENT,
            "derived number total = a + b",
        )],
    ),
    declared(
        "const box = useRef<HTMLDivElement>(null)",
        &[BOX, USE_OF_BOX, Theirs("box.current")],
    ),
    declared("const box = useRef(null)", &[REF, MUT]),
    declared(
        "var runs = useRef(0)",
        &[
            all("mut number runs = 0"),
            Write(
                "runs",
                IN_A_COMPONENT,
                "mut number runs = 0\n  effect { log.info(runs) }",
            ),
            Theirs("runs.current"),
        ],
    ),
    declared(
        "const go = useCallback(() => a, [a])",
        &[Write(
            "function … go() { … }",
            IN_A_COMPONENT,
            "function number go() { return a }",
        )],
    ),
    declared(
        "const Theme = createContext(\"light\")",
        &[
            Write("store", STORE, "store Theme { mut string name = \"a\" }"),
            Write(
                "store Theme { … }",
                STORE,
                "store Theme { mut string name = \"a\" }",
            ),
        ],
    ),
    declared(
        "const theme = useContext(ThemeContext)",
        &[
            Write("store", STORE, "store Theme { mut string name = \"a\" }"),
            Write(
                "uses Theme",
                READS_A_STORE,
                "component C() uses Theme { <p>a</p> }",
            ),
        ],
    ),
    declared(
        "const fs = require(\"fs\")",
        &[Write(
            "import * as fs from \"node:fs\"",
            FILE,
            "import * as fs from \"node:fs\"",
        )],
    ),
    declared(
        "const count = ref(0)",
        &[
            all("mut number count = 0"),
            Write(
                "count",
                IN_A_COMPONENT,
                "mut number count = 0\n  effect { log.info(count) }",
            ),
            Theirs("count.value"),
        ],
    ),
    declared(
        "let total = derived(() => 1)",
        &[all("derived number total = 1")],
    ),
    // One whose type its function tells, with the code's own names, and without.
    given(
        "const n = len(xs)",
        &[
            Write("xs.length", VALUE, "xs.length"),
            Write("number n = xs.length", STATEMENT, "number n = xs.length"),
        ],
    ),
    given(
        "let n = len(s + s)",
        &[
            Write("(s + s).length", VALUE, "(s + s).length"),
            Write(
                "mut number n = (s + s).length",
                STATEMENT,
                "mut number n = (s + s).length",
            ),
        ],
    ),
    given(
        "var rows = range(a)",
        &[
            Write("List.range(0, a)", VALUE, "List.range(0, a)"),
            Write(
                "mut List<number> rows = List.range(0, a)",
                STATEMENT,
                "mut List<number> rows = List.range(0, a)",
            ),
        ],
    ),
    given(
        "const t = str(a + b)",
        &[
            Write("\"@{a + b}\"", VALUE, "\"@{a + b}\""),
            Write(
                "string t = \"@{a + b}\"",
                STATEMENT,
                "string t = \"@{a + b}\"",
            ),
        ],
    ),
    given(
        "const open = not(done)",
        &[
            Write("!done", VALUE, "!done"),
            Write("boolean open = !done", STATEMENT, "boolean open = !done"),
        ],
    ),
    given(
        "const isText = typeof(maybe)",
        &[
            Write("maybe is string", VALUE, "maybe is string"),
            Write(
                "boolean isText = maybe is string",
                STATEMENT,
                "boolean isText = maybe is string",
            ),
        ],
    ),
    given(
        "const hello = f\"hi {s}\"",
        &[
            Write("\"hi @{s}\"", VALUE, "\"hi @{s}\""),
            Write(
                "string hello = \"hi @{s}\"",
                STATEMENT,
                "string hello = \"hi @{s}\"",
            ),
        ],
    ),
    // A part that isn't known is a `…`, and never a name: it could be the one that's declared.
    given(
        "const x = len()",
        &[
            Write("….length", VALUE, "xs.length"),
            Write("number x = ….length", STATEMENT, "number x = xs.length"),
        ],
    ),
    given(
        "const n = range(1, 10, 2)",
        &[
            Write("List.range(…)", VALUE, "List.range(1, 10)"),
            Write(
                "List<number> n = List.range(…)",
                STATEMENT,
                "List<number> n = List.range(1, 10)",
            ),
        ],
    ),
    given(
        "const x = str()",
        &[
            Write("\"@{…}\"", VALUE, "\"@{a}\""),
            Write("string x = \"@{…}\"", STATEMENT, "string x = \"@{a}\""),
        ],
    ),
    given(
        "const open = not()",
        &[
            Write("!…", VALUE, "!done"),
            Write("boolean open = !…", STATEMENT, "boolean open = !done"),
        ],
    ),
    given(
        "const x = typeof()",
        &[
            Write("… is …", VALUE, "maybe is string"),
            Write(
                "boolean x = … is …",
                STATEMENT,
                "boolean x = maybe is string",
            ),
        ],
    ),
    given(
        "const name = f\"hi {s:>10}\"",
        &[
            Write("\"…@{…}\"", VALUE, "\"hi @{s}\""),
            Write(
                "string name = \"…@{…}\"",
                STATEMENT,
                "string name = \"hi @{s}\"",
            ),
        ],
    ),
    given(
        "const text = JSON.parse()",
        &[
            Write("json.parse<…>(…)", VALUE, "json.parse<Point>(s)"),
            Write(
                "Result<…, DecodeError> text = json.parse<…>(…)",
                STATEMENT,
                "Result<Point, DecodeError> text = json.parse<Point>(s)",
            ),
        ],
    ),
    // JavaScript's globals.
    given(
        "const most = Math.max(a, b)",
        &[
            Write("math.max(a, b)", STATEMENT, "log.info(math.max(a, b))"),
            Write(
                "number most = math.max(a, b)",
                STATEMENT,
                "number most = math.max(a, b)",
            ),
        ],
    ),
    given(
        "const start = JSON.parse(s)",
        &[
            Write(
                "json.parse<…>(s)",
                STATEMENT,
                "log.info(json.parse<Point>(s))",
            ),
            Write(
                "Result<…, DecodeError> start = json.parse<…>(s)",
                STATEMENT,
                "Result<Point, DecodeError> start = json.parse<Point>(s)",
            ),
        ],
    ),
    given(
        "const res = fetch(s)",
        &[
            Write("… res", STATEMENT, "string res = s"),
            Write("http", SERVER, "http.get<string>(\"https://a.b\")"),
            Write(
                "http.browser",
                IN_A_COMPONENT,
                "effect { log.info(http.browser.get<string>(\"https://a.b\")) }",
            ),
        ],
    ),
    // One that gives nothing.
    declared(
        "const stop = useEffect(() => { log.info(a) }, [a])",
        &[
            Write("effect { … }", IN_A_COMPONENT, "effect { log.info(a) }"),
            Write("mount", IN_A_COMPONENT, "mount number first = b"),
        ],
    ),
    declared(
        "const stop = onMount(() => { log.info(a) })",
        &[
            Write("effect { … }", IN_A_COMPONENT, "effect { log.info(a) }"),
            Write("mount", IN_A_COMPONENT, "mount number first = b"),
        ],
    ),
    given(
        "const t = print(s)",
        &[Write("log.info(\"…\")", STATEMENT, "log.info(\"saved\")")],
    ),
];
