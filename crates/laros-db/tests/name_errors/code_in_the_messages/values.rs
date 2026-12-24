//! A call of React's, of Node's or of a word of Laros's own as the value of a `const`, a `let` or a
//! `var`: "both together are one error, whose advice is the Laros form" (API reference → 3.10
//! JavaScript globals and what replaces them).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{FILE, IN_A_COMPONENT, Piece, Place, Row, row};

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
];
