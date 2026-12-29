//! "A value that reads its own variable, like `number total = total + 1`" (Language
//! specification → Declarations → Scope): one error at each such use, whatever kind of value the
//! variable is and whatever body or block declares it. A variable is in scope from its
//! declaration on (rule 2), so nothing in its own first value can read it.

use laros_diagnostics::{
    Code,
    messages::{F006, F055},
};

use super::marked::{Shown, errors, unmarked};

use crate::said_at;

/// Every name marked `«like this»` in `marked` reads the variable whose first value it's in, and
/// the body has no other error.
#[track_caller]
fn assert_read_themselves(path: &str, marked: &str) {
    let (src, uses) = unmarked(marked);
    let expected: Vec<Shown> = uses
        .into_iter()
        .map(|at| {
            let name = &src[at.clone()];
            said_at(at, F055::Directly { name })
        })
        .collect();
    assert_eq!(errors(path, &src), expected, "{src}");
}

/// Wherever in its value the name stands, and as often as it does.
#[test]
fn a_functions_variable_is_not_read_anywhere_in_its_own_first_value() {
    assert_read_themselves(
        "lib/a.lr",
        concat!(
            "function number f(boolean ok, List<number> xs, number k) {\n",
            "  number x = «x»\n",
            "  mut number n = «n» + 1\n",
            "  number twice = «twice» * «twice»\n",
            "  number most = math.max(«most», 1)\n",
            "  string label = \"a @{«label»}\"\n",
            "  List<number> list = [1, «list».size]\n",
            "  number at = xs[«at»]\n",
            "  number picked = if (ok) «picked» else 1\n",
            "  number tested = if («tested» > 0) 1 else 2\n",
            "  number block = if (ok) { «block» } else { 1 }\n",
            "  number matched = match (k) {\n",
            "    1 => «matched»\n",
            "    _ => 0\n",
            "  }\n",
            "  return x + n\n",
            "}\n",
        ),
    );
}

/// Each kind of value a component declares in its own body: a constant, `mut`, `derived`,
/// `source`, `url mut`, `local mut` and `mount`.
#[test]
fn a_components_variable_is_not_read_in_its_own_first_value_whatever_its_kind() {
    assert_read_themselves(
        "lib/c.component.lr",
        concat!(
            "component C() {\n",
            "  number x = «x»\n",
            "  mut number n = «n» + 1\n",
            "  derived number d = «d» + n\n",
            "  source Instant now = sources.clock(every: «now»)\n",
            "  url mut number page = «page»\n",
            "  local mut string kept = «kept»\n",
            "  mount number m = «m»\n",
            "  <p>@{x}</p>\n",
            "}\n",
        ),
    );
}

#[test]
fn every_other_body_that_declares_values_has_the_same_rule() {
    for (path, src) in [
        ("lib/a.store.lr", "store S { mut number n = «n» + 1 }\n"),
        (
            "routes/page.lr",
            "page P() {\n  number x = «x»\n  <p>a</p>\n}\n",
        ),
        (
            "routes/layout.lr",
            "layout L(Markup children) {\n  number x = «x»\n  <p>@{children}</p>\n}\n",
        ),
        ("lib/a.test.lr", "test \"t\" { number x = «x» }\n"),
    ] {
        assert_read_themselves(path, src);
    }
}

/// A block inside a body, of each sort that can declare a variable.
#[test]
fn a_nested_blocks_variable_is_not_read_in_its_own_first_value() {
    assert_read_themselves(
        "lib/c.component.lr",
        concat!(
            "component C(boolean ok, List<number> xs) {\n",
            "  function void g() {\n",
            "    number a = «a»\n",
            "    if (ok) { mut number b = «b» + 1 } else { number b = «b» }\n",
            "    for (number x of xs) { number c = «c» + x }\n",
            "    while (ok) { number d = «d» }\n",
            "    after(1s) { number e = «e» }\n",
            "  }\n",
            "  effect { number h = «h» }\n",
            "  <button on:click=@{() => {\n",
            "    number i = «i»\n",
            "  }}>a</button>\n",
            "}\n",
        ),
    );
}

/// A lambda in the value reads the variable as the value does, whether it's kept or handed to a
/// call that may run it at once.
#[test]
fn a_lambda_in_a_first_value_does_not_read_the_variable_either() {
    for (path, head) in [
        ("lib/a.lr", "function void f(List<number> xs) {\n"),
        ("lib/c.component.lr", "component C(List<number> xs) {\n"),
    ] {
        let body = concat!(
            "  () => number again = () => «again»()\n",
            "  () => number block = () => { «block»() }\n",
            "  List<number> all = xs.map((number x) => x + «all».size)\n",
            "  mut number last = 1\n",
            "  () => void set = () => last = «set»\n",
            "}\n",
        );
        assert_read_themselves(path, &[head, body].concat());
    }
}

/// A variable declared inside another's first value has the rule of its own, and the one around
/// it goes on having it after that.
#[test]
fn a_variable_inside_anothers_first_value_leaves_the_outer_one_unread() {
    assert_read_themselves(
        "lib/a.lr",
        concat!(
            "function number f(boolean ok) {\n",
            "  number a = if (ok) {\n",
            "    number b = «a» + «b»\n",
            "    «a» + b\n",
            "  } else { 1 }\n",
            "  return a\n",
            "}\n",
        ),
    );
}

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// "Inside that scope the name means your declaration, and the built-in one is out of reach, already in
/// the declaration's own value" (rule 3). Another name for the declaration is the way to reach it.
#[test]
fn a_value_that_reads_its_own_name_and_means_a_standard_module_is_told_to_take_another_name() {
    for (what, path, marked) in [
        (
            "a local",
            LR,
            "function Instant f() {\n  Instant time = «time».now()\n  return time\n}\n",
        ),
        (
            "a `mut` in a block",
            LR,
            "function void f(boolean ok) {\n  if (ok) { mut Instant time = «time».now() }\n}\n",
        ),
        (
            "a parameter's default",
            LR,
            "function Instant f(Instant time = «time».now()) { return time }\n",
        ),
        (
            "a field's default",
            LR,
            "record Message {\n  string title\n  Instant time = «time».now()\n}\n",
        ),
        (
            "a component's parameter",
            COMPONENT,
            "component A(string text = «text».slug(\"a\")) { <p>@{text}</p> }\n",
        ),
        (
            "a `derived` value",
            COMPONENT,
            concat!(
                "component A(string title) {\n",
                "  derived string text = «text».slug(title)\n",
                "  <p>@{text}</p>\n",
                "}\n",
            ),
        ),
    ] {
        let (src, uses) = unmarked(marked);
        let name = &src[uses[0].clone()];
        let expected: Shown = said_at(uses[0].clone(), F055::StandardName { name });
        assert_eq!(errors(path, &src), [expected], "{what}");
    }
    // Any other name has the advice it had.
    assert_read_themselves(
        LR,
        "function number f() {\n  number total = «total» + 1\n  return total\n}\n",
    );
}

/// "And `Instant now = time.now()` isn't" (rule 3). A field that a record literal sets is no name in scope, and
/// a lambda's parameter and a loop's variable have no value of their own to read.
#[test]
fn a_standard_module_is_read_where_no_declaration_of_its_name_is_in_scope() {
    for src in [
        "function Instant f() {\n  Instant now = time.now()\n  return now\n}\n",
        concat!(
            "record Message { Instant time }\n",
            "function Message f() { return Message { time: time.now() } }\n",
        ),
        concat!(
            "function Instant f() {\n",
            "  (Instant) => Instant same = (Instant time) => time\n",
            "  return same(time.now())\n",
            "}\n",
        ),
        concat!(
            "function void f(List<Instant> times) {\n",
            "  for (Instant time of times) { log.info(\"a\", at: time) }\n",
            "  log.info(\"b\", at: time.now())\n",
            "}\n",
        ),
    ] {
        assert_eq!(errors(LR, src), [], "{src}");
    }
}

/// From its declaration on, a variable is read like any other; and a field, a named argument and
/// a record literal's field aren't names in scope (rule 3).
#[test]
fn a_variable_is_read_after_its_first_value_and_a_member_of_its_name_never_reads_it() {
    assert_read_themselves(
        "lib/a.lr",
        concat!(
            "record Row { number total }\n",
            "function number f(boolean ok, Row row, List<number> xs) {\n",
            "  number total = row.total\n",
            "  number size = xs.size\n",
            "  Row other = Row { total: total }\n",
            "  mut number n = 1\n",
            "  n = n + 1\n",
            "  if (ok) { number k = 1 } else { number k = 2 }\n",
            "  function number again(number i) { return again(i) }\n",
            "  return total + size + n + other.total + again(1)\n",
            "}\n",
        ),
    );
}

/// A variable declared below is another mistake: "`toggle` isn't declared yet".
#[test]
fn a_first_value_that_reads_a_later_variable_is_told_to_move_it() {
    let (src, uses) =
        unmarked("function number f() {\n  number a = «b»\n  number b = a\n  return b\n}\n");
    let expected: Shown = said_at(
        uses[0].clone(),
        F006 {
            name: "b",
            line: "[f block local 1]",
        },
    );
    assert_eq!(errors("lib/a.lr", &src), [expected]);
}

/// A name the file declares can't be taken again (rule 3), so that is the error, and the value
/// reads the file's.
#[test]
fn a_variable_that_takes_the_files_name_reads_the_files_in_its_first_value() {
    let src =
        "number total = 1\nfunction number f() {\n  number total = total + 1\n  return total\n}\n";
    let codes: Vec<Code> = errors("lib/a.lr", src).into_iter().map(|e| e.0).collect();
    assert_eq!(codes, [Code::F005]);
}
