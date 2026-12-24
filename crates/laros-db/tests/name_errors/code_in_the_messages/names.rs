//! The names people bring along from React and from other languages, Laros's own words that are no
//! functions, and a `self` among the parameters (API reference → 3.10 JavaScript globals and what
//! replaces them, the second table and below it; Language specification → Types → Interfaces, rule 2).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{COMPONENT, FILE, IN_A_COMPONENT, LR, Piece, Place, Row, STATEMENT, VALUE, row};

const STORE: Place = ("lib/a.store.lr", "§\n");
const COMPONENTS: Place = (COMPONENT, "§\n");
const IN_AN_IMPL: Place = (
    LR,
    "record Todo { string title }\nimpl Todo { function void go() { log.info(§) } }\n",
);

/// The value of a newtype's constant.
const EMAIL: Place = (LR, "newtype Email(string)\nEmail email = §\n");

/// Statements of functions that give a record and a list.
const GIVES_A_POINT: Place = (
    LR,
    "record Point { number x; number y }\nfunction Point first() {\n  §\n}\n",
);
const GIVES_A_LIST: Place = (LR, "function List<string> all() {\n  §\n}\n");

/// `F008`, for a value.
const fn value(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::F008, VALUE, mistake, pieces)
}

/// `F008`, for a declaration.
const fn declared(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::F008, STATEMENT, mistake, pieces)
}

/// `F056`, for a call in a component.
const fn word(mistake: &'static str, pieces: &'static [Piece]) -> Row {
    row(Code::F056, IN_A_COMPONENT, mistake, pieces)
}

const COUNT: Piece = Write(
    "mut number count = 0",
    IN_A_COMPONENT,
    "mut number count = 0",
);
const REF: Piece = Write(
    "ref dom.HTMLDivElement box",
    IN_A_COMPONENT,
    "ref dom.HTMLDivElement box\n  <div ref=@{box}></div>",
);
const EFFECT: Piece = Write("effect { … }", IN_A_COMPONENT, "effect { log.info(a) }");
const A_STORE: Piece = Write("store", STORE, "store Theme { mut string name = \"a\" }");
const LOG: Piece = Write("log.info(\"…\")", STATEMENT, "log.info(\"saved\")");
const NULL: Piece = Write("null", VALUE, "null");

pub(super) const ROWS: &[Row] = &[
    // React's.
    value("useState(0)", &[COUNT]),
    value(
        "useReducer(a, 0)",
        &[
            Write(
                "mut number state = 0",
                IN_A_COMPONENT,
                "mut number state = 0",
            ),
            Write(
                "state = reducer(state, …)",
                IN_A_COMPONENT,
                "mut number state = 0\n  function number reducer(number old, number by) { return old + by }\n  function void add() { state = reducer(state, 1) }",
            ),
            Theirs("dispatch(…)"),
        ],
    ),
    value(
        "useEffect(1)",
        &[
            EFFECT,
            Write("mount", IN_A_COMPONENT, "mount number first = b"),
        ],
    ),
    value(
        "useMemo(1)",
        &[Write(
            "derived",
            IN_A_COMPONENT,
            "derived number total = a + b",
        )],
    ),
    value(
        "useRef(0)",
        &[
            Write(
                "ref",
                IN_A_COMPONENT,
                "ref dom.HTMLDivElement box\n  <div ref=@{box}></div>",
            ),
            Write("mut", IN_A_COMPONENT, "mut number box = 0"),
        ],
    ),
    value("useCallback(1)", &[]),
    value("memo(1)", &[]),
    value("forwardRef(1)", &[]),
    value("useContext(1)", &[A_STORE]),
    value("createContext(1)", &[A_STORE]),
    row(
        Code::F008,
        VALUE,
        "React.version",
        &[
            COUNT,
            Write(
                "<p>@{count}</p>",
                COMPONENTS,
                "component C(number count) { <p>@{count}</p> }",
            ),
        ],
    ),
    row(
        Code::F008,
        IN_A_COMPONENT,
        "<Fragment><p>a</p></Fragment>",
        &[],
    ),
    row(
        Code::F008,
        IN_A_COMPONENT,
        "effect { log.info(props) }",
        &[
            Write(
                "title",
                COMPONENTS,
                "component C(string title) { <p>@{title}</p> }",
            ),
            Theirs("props.title"),
        ],
    ),
    // Other languages'.
    value("undefined", &[NULL]),
    value("nil", &[NULL]),
    value(
        "maybe is undefined",
        &[Write("maybe == null", VALUE, "maybe == null")],
    ),
    value(
        "(maybe ?? s) is undefined",
        &[Write("(maybe ?? s) == null", VALUE, "(maybe ?? s) == null")],
    ),
    value("print(1)", &[LOG]),
    value("println(1)", &[LOG]),
    value("printf(1)", &[LOG]),
    value(
        "len(xs)",
        &[Write(
            "x.length",
            FILE,
            "function number f(List<number> x) { return x.length }",
        )],
    ),
    value(
        "range(3)",
        &[Write(
            "List.range(0, n)",
            FILE,
            "function List<number> f(number n) { return List.range(0, n) }",
        )],
    ),
    value(
        "str(1)",
        &[Write(
            "\"${x}\"",
            FILE,
            "function string f(number x) { return \"${x}\" }",
        )],
    ),
    value("f\"hi {a}\"", &[Write("\"hi ${a}\"", VALUE, "\"hi ${a}\"")]),
    value(
        "f\"hi {a + 1}\"",
        &[Write(
            "\"hi ${name}\"",
            FILE,
            "function string f(string name) { return \"hi ${name}\" }",
        )],
    ),
    value(
        "not(done)",
        &[Write("!", VALUE, "!done"), Write("!done", VALUE, "!done")],
    ),
    value(
        "typeof(s)",
        &[
            Write("is", VALUE, "maybe is string"),
            Write(
                "x is string",
                FILE,
                "function boolean f(string? x) { return x is string }",
            ),
        ],
    ),
    value(
        "onMount(1)",
        &[
            EFFECT,
            Write("mount", IN_A_COMPONENT, "mount number first = b"),
        ],
    ),
    // C#'s `new()`, for the type that stands before the name, or with none beside it.
    value(
        "new()",
        &[
            Write("… { … }", VALUE, "Point { x: 1, y: 2 }"),
            Write("[]", VALUE, "[]"),
        ],
    ),
    row(
        Code::F008,
        GIVES_A_POINT,
        "return new()",
        &[
            Write("… { … }", GIVES_A_POINT, "return Point { x: 1, y: 2 }"),
            Write("[]", GIVES_A_LIST, "return []"),
        ],
    ),
    declared(
        "Point start = new()",
        &[Write(
            "Point { … }",
            STATEMENT,
            "Point start = Point { x: 1, y: 2 }",
        )],
    ),
    declared(
        "List<string> names = new()",
        &[Write("[]", STATEMENT, "List<string> names = []")],
    ),
    declared(
        "Map<string, number> ages = new()",
        &[Write("{}", STATEMENT, "Map<string, number> ages = {}")],
    ),
    declared(
        "Set<string> tags = new()",
        &[Write("Set()", STATEMENT, "Set<string> tags = Set()")],
    ),
    declared(
        "string title = new()",
        &[Write("\"\"", STATEMENT, "string title = \"\"")],
    ),
    declared(
        "number count = new()",
        &[Write("0", STATEMENT, "number count = 0")],
    ),
    declared(
        "boolean open = new()",
        &[Write("false", STATEMENT, "boolean open = false")],
    ),
    row(
        Code::F008,
        EMAIL,
        "new(\"a@b.c\")",
        &[Write("Email(…)", EMAIL, "Email(\"a@b.c\")")],
    ),
    value(
        "require(\"x\")",
        &[Write("import", FILE, "import { y } from \"x\"")],
    ),
    value("super", &[]),
    // `this`, where nothing has the name after it, where something does, and in an `impl`.
    value(
        "this.title",
        &[
            Write(
                "title",
                FILE,
                "function void f(string title) { log.info(title) }",
            ),
            Theirs("this.title"),
        ],
    ),
    value("this.a", &[Write("a", VALUE, "a")]),
    row(
        Code::F008,
        IN_AN_IMPL,
        "this.title",
        &[Write("self.title", IN_AN_IMPL, "self.title")],
    ),
    // Laros's own words.
    word("effect(() => { log.info(a) })", &[EFFECT]),
    word(
        "mount(() => { log.info(a) })",
        &[
            EFFECT,
            Write(
                "mount T name = …",
                COMPONENTS,
                "record T { number n }\ncomponent C() {\n  mount T name = T { n: 1 }\n  <p>a</p>\n}",
            ),
        ],
    ),
    word(
        "effect { after(1s, () => { log.info(a) }) }",
        &[Write(
            "after(500ms) { … }",
            IN_A_COMPONENT,
            "effect { after(500ms) { log.info(a) } }",
        )],
    ),
    word(
        "effect { every(1s, () => { log.info(a) }) }",
        &[Write(
            "every(5s) { … }",
            IN_A_COMPONENT,
            "effect { every(5s) { log.info(a) } }",
        )],
    ),
    word(
        "effect { everyFrame(() => { log.info(a) }) }",
        &[Write(
            "everyFrame (Duration step) { … }",
            IN_A_COMPONENT,
            "effect { everyFrame (Duration step) { log.info(step) } }",
        )],
    ),
    word(
        "number c = derived(() => a + b)",
        &[Write(
            "derived number total = a + b",
            IN_A_COMPONENT,
            "derived number total = a + b",
        )],
    ),
    word("number c = ref(0)", &[COUNT, REF]),
    // A `self` where a parameter goes.
    row(
        Code::S188,
        FILE,
        "function void f(self) { }",
        &[
            Write(
                "impl",
                FILE,
                "record R { string s }\nimpl R { function string t() { return self.s } }",
            ),
            Write("self", IN_AN_IMPL, "self.title"),
            Write(
                "Todo todo",
                FILE,
                "record Todo { string s }\nfunction void f(Todo todo) { log.info(todo) }",
            ),
        ],
    ),
];
