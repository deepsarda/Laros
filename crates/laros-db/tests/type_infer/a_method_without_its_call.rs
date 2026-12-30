//! `input.trim` without its `()` is the method itself, and not what it gives. "Functions are values. They can be passed
//! as arguments and stored in constants" (Language specification → Declarations → Functions, rule 5), so it's right
//! where a function goes.

use laros_diagnostics::messages::{T010, T011};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const FUNCTIONS: InProject<'static> = InProject {
    path: "lib/people.lr",
    item: "work",
    before: "\
record Person { string name; number age; () => string sign }
impl Person {
  function string label() { return self.name }
  function string greeting(string word) { return \"@{word} @{self.name}\" }
  function string shortened(number to = 3) { return self.name.take(to) }
  function number decades() { return self.age / 10 }
}
function string trimmed(string text) { return text.trim() }
function string made(() => string make) { return make() }
function string motto() { return \"Hello\" }",
    after: "",
    beside: &[],
    without_a_type: &[],
};

fn not_called(value: &str) -> Says {
    T010::NotCalled { value }.into()
}

#[test]
fn a_method_whose_value_is_wanted_is_called() {
    FUNCTIONS.assert_mistakes(vec![
        (
            "function string work(string input) { return «input.trim» }",
            not_called("input.trim"),
            "function string work(string input) { return input.trim() }",
        ),
        (
            "function string work(Person u) {\n  string shown = «u.label»\n  return shown\n}",
            not_called("u.label"),
            "function string work(Person u) {\n  string shown = u.label()\n  return shown\n}",
        ),
        (
            "function string work(Person u) { return trimmed(«u.label») }",
            not_called("u.label"),
            "function string work(Person u) { return trimmed(u.label()) }",
        ),
        // Where there may be no value, too.
        (
            "function string? work(Person u) { return «u.label» }",
            not_called("u.label"),
            "function string? work(Person u) { return u.label() }",
        ),
        // It has an option, which has its default.
        (
            "function string work(Person u) { return «u.shortened» }",
            not_called("u.shortened"),
            "function string work(Person u) { return u.shortened() }",
        ),
        (
            "function string work() { return «motto» }",
            not_called("motto"),
            "function string work() { return motto() }",
        ),
        (
            "function string work(Person u) { return \"Hi @{«u.label»}\" }",
            not_called("u.label"),
            "function string work(Person u) { return \"Hi @{u.label()}\" }",
        ),
        (
            "function string work(Person u) { return \"@{«u.decades»} decades\" }",
            not_called("u.decades"),
            "function string work(Person u) { return \"@{u.decades()} decades\" }",
        ),
    ]);
}

/// `«value»()` alone would be the next error in each of these.
#[test]
fn a_method_that_a_call_alone_doesnt_mend_isnt_told_to_be_called() {
    FUNCTIONS.assert_mistakes(vec![
        (
            "function string work(Person u) { return «u.greeting» }",
            does_not_fit("(string) => string", "string").into(),
            "function string work(Person u) { return u.greeting(\"Hi\") }",
        ),
        (
            "function string work(Person u) { return \"@{«u.greeting»}!\" }",
            T011::NotTextInterp {
                found: "(string) => string",
            }
            .into(),
            "function string work(Person u) { return \"@{u.greeting(\"Hi\")}!\" }",
        ),
        // What it gives is a text, and that's no number either.
        (
            "function number work(string input) { return «input.trim» }",
            does_not_fit("() => string", "number").into(),
            "function number work(string input) { return input.trim().length }",
        ),
    ]);
}

/// What stands behind the `.` is no method, or it's called.
#[test]
fn a_property_and_a_call_give_a_value() {
    FUNCTIONS.assert_types(&[
        (
            "function number work(string input) { return input.length }",
            &["input: string", "input.length: number"],
        ),
        (
            "function boolean work(List<string> names) { return names.isEmpty }",
            &["names: List<string>", "names.isEmpty: boolean"],
        ),
        (
            "function string work(string input) { return input.trim() }",
            &["input: string", "input.trim(): string"],
        ),
        (
            "function string work(Person u) { return \"Hi @{u.name}\" }",
            &["u: Person", "u.name: string", "\"Hi @{u.name}\": string"],
        ),
    ]);
}

#[test]
fn a_method_or_a_function_is_handed_on_by_its_name() {
    FUNCTIONS.assert_types(&[
        (
            "function List<string> work(List<string> texts) { return texts.map(trimmed) }",
            &[
                "texts: List<string>",
                "trimmed: (string) => string",
                "texts.map(trimmed): List<string>",
            ],
        ),
        (
            "function List<string> work(Person u, List<string> words) { return words.map(u.greeting) }",
            &[
                "words: List<string>",
                "u: Person",
                "u.greeting: (string) => string",
                "words.map(u.greeting): List<string>",
            ],
        ),
        (
            "function string work(Person u) { return made(u.label) }",
            &["u: Person", "u.label: () => string", "made(u.label): string"],
        ),
        (
            "function string work(string input) { return made(input.trim) }",
            &[
                "input: string",
                "input.trim: () => string",
                "made(input.trim): string",
            ],
        ),
        (
            "function (() => string) work(Person u) { return u.label }",
            &["u: Person", "u.label: () => string"],
        ),
        // In a field, and in a variable.
        (
            "function Person work(Person u) { return u.with(sign: u.label) }",
            &[
                "u: Person",
                "u: Person",
                "u.label: () => string",
                "u.with(sign: u.label): Person",
            ],
        ),
        (
            "function string work(string input) {\n  () => string later = input.trim\n  return later()\n}",
            &["input: string", "input.trim: () => string", "later(): string"],
        ),
    ]);
}
