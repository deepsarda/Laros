//! Every place of the grammar where a type and then a name declare something, one line each.

/// A place, as a file that has one.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    pub(super) name: &'static str,
    pub(super) path: &'static str,
    /// The file, with `§` where the type and the name go. It declares something below that too,
    /// and names both, so a lost one is an error of its own.
    pub(super) file: &'static str,
    /// The words that say how a value is kept, before its type: `mut `. An error over the whole
    /// declaration covers them, and its advice writes them.
    pub(super) words: &'static str,
    /// Whether what's declared here may change, so that `let` is a `mut`: "`number x = 3`, or `mut
    /// number x = 3` for one that changes" (Declarations → The order of parts). A file's
    /// constants, a parameter, a field and a loop's variable never change.
    pub(super) may_change: bool,
    /// Whether only the forms that write the type before the name can stand here.
    pub(super) type_first: bool,
}

const fn place(name: &'static str, path: &'static str, file: &'static str) -> Place {
    Place {
        name,
        path,
        file,
        words: "",
        may_change: false,
        type_first: false,
    }
}

impl Place {
    /// A value with `words` before its type.
    const fn after(self, words: &'static str) -> Self {
        Self { words, ..self }
    }

    const fn that_may_change(self) -> Self {
        Self {
            may_change: true,
            ..self
        }
    }

    const fn with_the_type_first(self) -> Self {
        Self {
            type_first: true,
            ..self
        }
    }

    /// Whether the file writes the value that's declared, or what the function declared gives.
    pub(super) fn has_a_value(&self) -> bool {
        self.file.contains("§ = ") || self.file.contains("§() { return ")
    }
}

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";
const STORE: &str = "components/a.store.lr";
const SERVER: &str = "lib/a.server.lr";
/// It takes no types, so a type of yours in it is another file's.
pub(super) const CONFIG: &str = "app.config.lr";

const IN_A_STORE: &str =
    "store S {\n  § = v()\n  string below = a\n}\nfunction string v() { return \"\" }\n";
const IN_A_FUNCTION: &str =
    "function string v() {\n  § = v()\n  string below = a\n  return below\n}\n";
const IN_A_COMPONENT: &str = concat!(
    "component C() {\n  § = v()\n  string below = a\n  <p>@{below}</p>\n}\n",
    "function string v() { return \"\" }\n",
);

/// Each place. The words `ref`, `mount`, `cookie` and `metric` start a declaration of their own,
/// as `record` does, so they are no part of what's written wrong.
#[rustfmt::skip]
pub(super) const PLACES: &[Place] = &[
    place("a constant", LR, "§ = v()\nfunction string v() { return a }\nrecord Below { string s }\n"),
    place("an exported constant", SERVER, "export § = v()\nfunction string v() { return a }\n"),
    place("a store's value", STORE, IN_A_STORE).that_may_change(),
    place("a store's `mut`", STORE, IN_A_STORE).after("mut "),
    place("a local", LR, IN_A_FUNCTION).that_may_change(),
    place("a `mut`", LR, IN_A_FUNCTION).after("mut "),
    place("a `derived`", COMPONENT, IN_A_COMPONENT).after("derived "),
    place("a `source`", COMPONENT, IN_A_COMPONENT).after("source "),
    place("a `local mut`", COMPONENT, IN_A_COMPONENT).after("local mut "),
    place("a `url mut`", COMPONENT, IN_A_COMPONENT).after("url mut "),
    place("a `ref`", COMPONENT, "component C() {\n  ref §\n  string below = a\n  <p>@{below}</p>\n}\n"),
    place("a `mount`", COMPONENT, "component C() {\n  mount § = v()\n  string below = a\n  <p>@{below}</p>\n}\nfunction string v() { return \"\" }\n"),
    place("a cookie", SERVER, "cookie §\nrecord Below { string s }\n"),
    place("a metric", SERVER, "metric §\nrecord Below { string s }\n"),
    place("a loop's variable", LR, "function void f(List<string> l) {\n  for (§ of l) { f(a) }\n  string below = f(l)\n  f(below)\n}\n"),
    place("a markup loop's variable", COMPONENT, "component C(List<string> l) {\n  <ul>@for (§ of l; key a) { <li>@{a}</li> }</ul>\n}\nrecord Below { string s }\n"),
    place("a timer's variable", LR, "function void f() {\n  everyFrame(§) { g(a) }\n  string below = \"\"\n  g(below)\n}\nfunction void g(string s) { }\n"),
    place("a parameter", LR, "function string f(§, string below) { return f(a, below) }\n"),
    place("a prop", COMPONENT, "component C(§, string below) { <p>@{a}@{below}</p> }\n"),
    place("a case's payload", LR, "union U = One(§, string below) | Two\n"),
    place("a tag's parameter", SERVER, "tag T(§, string below)\n"),
    place("a parameter of a parameter", LR, "function void f(void h(§, string below)) { }\nrecord Below { string s }\n"),
    place("a lambda's parameter", LR, "function void f(List<string> l) {\n  l.each((§, string below) => { f(a, below) })\n}\n"),
    place("a record's field", LR, "record R { §; string below }\n"),
    place("a collection's field", "lib/a.content.lr", "collection C from \"x/*.md\" { §; string below }\n"),
    place("a setting's variable", CONFIG, "config {\n  env {\n    §\n    string below\n  }\n}\n"),
    // After its name comes the function's own `(`, so nothing else can be written there.
    place("a function's return type", LR, "function §() { return a() }\nrecord Below { string s }\n").with_the_type_first(),
    // A binding, `[ Type ] value_identifier`, is no declaration in any other language.
    place("a pattern", LR, "function string f(string x) {\n  return match (x) {\n    § => a\n    string below => below\n  }\n}\n").with_the_type_first(),
];
