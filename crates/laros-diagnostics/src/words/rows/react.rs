//! The names that React brings along (API reference → 3.10 JavaScript globals and what replaces them).
//! They're here by themselves, and name lookup leaves out a `React.` in front.

use crate::words::Place::{CalledName, Element, Name};
use crate::words::Topic::{self, Components, Effects, Elements, Functions, Markup, State, Stores};
use crate::words::WordRow;

use super::{DERIVE, DERIVED, EFFECT, ELEMENT, LACKS, MOUNT, MUT, NOT_NEEDED, REMEMBER};

const OF_REACT: &str = "`«word»` comes from React, and Laros doesn't need it";

const fn name(
    words: &'static [&'static str],
    wrong: &'static str,
    topic: Topic,
    help: &'static [&'static str],
) -> WordRow {
    WordRow::new(words, Name, wrong, topic, help)
}

#[rustfmt::skip]
pub(super) const ROWS: &[WordRow] = &[
    // React's. After a `React.` too.
    name(&["createContext", "useContext"], OF_REACT, Stores, &[
        "When several components need the same data, put it in a store, for example: `store Theme { … }`. Then put `<Theme>` around them, and add `uses Theme` to each one that needs it, for example: `component Card() uses Theme { … }`.",
    ]),
    name(&["forwardRef"], OF_REACT, Components, &[
        "Write the component by itself, without `forwardRef` around it.",
    ]),
    name(&["useCallback"], OF_REACT, Functions, &[
        "Write a normal function inside the component, for example: `function void save() { … }`.",
    ]),
    name(&["useEffect", "useLayoutEffect"], OF_REACT, Effects, &[
        EFFECT,
        DERIVED,
        "To load data, just call the function that loads it, right where you need the data.",
        MOUNT,
    ]),
    name(&["useMemo"], OF_REACT, State, &[DERIVE]),
    name(&["useReducer", "useState"], OF_REACT, State, &[MUT]),
    name(&["useRef"], OF_REACT, Elements, &[
        REMEMBER,
        ELEMENT,
    ]),
    name(&["React"], NOT_NEEDED, Components, &[
        "Take it out. Components and everything they need are part of the language.",
    ]),
    name(&["props"], LACKS, Components, &[
        "To read one, use the name of the parameter itself, for example: `title`.",
        "To add one, write it in the parentheses of the component, for example: `component Card(string title) { … }`.",
    ]).own_fix(),
    WordRow::new(&["memo"], CalledName, OF_REACT, Components, &[
        "Write the component by itself, without `memo` around it.",
    ]),
    WordRow::new(&["Fragment", "React.Fragment"], Element, NOT_NEEDED, Markup, &[
        "Take it out and keep what's inside. You can put as many tags as you like under each other.",
    ]),
];
