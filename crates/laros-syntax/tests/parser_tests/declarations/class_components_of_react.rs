//! React's class components: `class App extends React.Component<Props> { render() { … } }`. "A
//! component written as in React is one error over its header, whose advice is the component's header
//! in Laros, with a parameter for each prop …, and never an `export`" (Language
//! specification → Declarations → The order of parts). What a class extends tells that it's one, and
//! the first of its type arguments is what its props are. Any other class is a record and an `impl`.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// What the advice says of props whose type is only a name: "nothing is guessed, and the advice says
/// to take the types from there".
const FROM: &str = "each prop's type from `Props`, ";

/// The one error over `header`, which starts at `start`: a class that is `right` in Laros. `from`
/// is what's said of its props' types.
fn class_component(start: usize, header: &str, right: &str, from: &str) -> Diag {
    diag(
        Code::S179,
        start..start + header.len(),
        header,
        "`App` is a component, written as in React",
        &format!("Write `{right} {{ … }}`, with {from}its markup in the body and no `return`."),
    )
}

/// What stands before the class. "No file of components, pages or layouts takes" an `export`, so the
/// advice has none, in a server file either.
const BEFORE: [&str; 3] = ["", "export ", "export default "];
const ENTRIES: [Entry; 2] = [Entry::File, Entry::ServerFile];

/// What a class component extends, the component's parameters, and what's said of their types.
#[rustfmt::skip]
const BASES: [(&str, &str, &str); 14] = [
    ("React.Component", "", ""),
    ("Component", "", ""),
    ("PureComponent", "", ""),
    ("React.PureComponent", "", ""),
    ("React.Component<Props>", "…", FROM),
    ("Component<Props>", "…", FROM),
    ("PureComponent<Props, State>", "…", FROM),
    ("React.Component<Props, State>", "…", FROM),
    ("React.Component<\n  Props,\n  State\n>", "…", FROM),
    ("React.Component<{ title: string }>", "string title", ""),
    ("React.PureComponent<{ title: string; count?: number }>", "string title, number? count", ""),
    // The second is the state, and no prop.
    ("Component<{ title: string }, { n: number }>", "string title", ""),
    ("React.Component<{}, State>", "", ""),
    ("Component<{\n  title: string\n  children: React.ReactNode\n}>", "string title, Markup children", ""),
];

/// The class's block: `render` alone, then with a state, a constructor, handlers and lists.
const BODIES: [&str; 4] = [
    "{ render() { return <p>a</p>; } }",
    "{\n  render() {\n    return <p>a</p>\n  }\n}",
    "{\n  state = { n: 0 };\n\n  constructor(props) {\n    super(props);\n    this.state = { n: 1 };\n  }\n\n  render() {\n    const { n } = this.state;\n    return (\n      <div onClick={() => this.setState({ n: 2 })}>{n}</div>\n    );\n  }\n}",
    "{\n  static defaultProps = { title: \"a\" };\n  handle = (e) => { this.setState({ n: 1 }) }\n  componentDidMount() { load() }\n  render() {\n    if (!this.state.n) return null\n    return <ul>{this.state.items.map(i => <li key={i.id}>{i.name}</li>)}</ul>\n  }\n}",
];

/// Files with `§` for the class.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <App /> }\n",
    "record R { string s }\n§",
];

/// Asserts that a class with each of [`BASES`], after `break_`, on its line or below it, is one error
/// over its header in every file, and that everything around it reads as it does around a component.
#[track_caller]
fn assert_one_error(break_: &str) {
    let mut wrong = Vec::new();
    for file in FILES {
        for before in BEFORE {
            for (base, params, from) in BASES {
                for body in BODIES {
                    let header = format!("{before}class App{break_}extends {base}");
                    let right = format!("component App({params})");
                    for entry in ENTRIES {
                        wrong.extend(differs(
                            (entry, file),
                            &format!("{header} {body}"),
                            "component App() { <p>a</p> }",
                            |start| class_component(start, &header, &right, from),
                        ));
                    }
                }
            }
        }
    }
    let all = FILES.len() * BEFORE.len() * BASES.len() * BODIES.len() * ENTRIES.len();
    assert_none(&wrong, all);
}

#[test]
fn a_class_component_is_one_error_over_its_header_that_writes_a_component() {
    assert_one_error(" ");
}

#[test]
fn a_class_component_with_its_extends_on_the_next_line_is_the_same_error() {
    assert_one_error("\n  ");
}

/// Only React's own two are a component's: a base whose name is near to theirs is a class like any
/// other.
#[test]
fn a_class_that_extends_anything_else_is_a_record_and_an_impl() {
    let mut wrong = Vec::new();
    let bases = ["Base", "Components", "MyComponent", "ComponentBase<Props>"];
    for file in FILES {
        for base in bases {
            let written = format!("class App extends {base} {{ title = 1 }}");
            let right = "record App { number title }";
            wrong.extend(differs((Entry::File, file), &written, right, |start| {
                diag(
                    Code::S156,
                    start..start + "class".len(),
                    "class",
                    "Laros has no `class`",
                    "Write a record, like record App { … } for its data, and impl App { … } for its \
                     methods.",
                )
            }));
        }
    }
    assert_none(&wrong, FILES.len() * bases.len());
}
