//! The functions a component, page, layout or store declares "see each other in any order"
//! (Language specification → Declarations → Scope, rule 2), so each one's name is declared
//! around the whole body, and rule 3 holds for it wherever it's written: "A parameter, a type
//! parameter, a local, a loop variable or a name bound by a pattern can't take a name that's
//! declared around it." Every place here is read twice, with the function above it and below
//! it, and both times gives the one error, at the second name and naming the function's place.

use laros_diagnostics::{Arg, NoteId, messages::F005};

use crate::resolve::whole_file::{Found, resolve_whole_file};

/// `F005` at `at`: `name` is declared at `place` as `what` already.
fn already(at: &str, name: &str, what: NoteId, place: &str) -> Found {
    Found {
        at: String::from(at),
        text: String::from(name),
        ..Found::saying(F005::AnythingElse {
            name,
            first: NoteId::OnLine.with([Arg::from(what), Arg::from(place)]),
        })
    }
}

/// `line:column` of the one `«` of `marked`, and `marked` without it.
fn unmark(marked: &str) -> (String, String) {
    let at = marked.find('«').expect("a mark");
    let before = &marked[..at];
    let column = before.rfind('\n').map_or(at, |line| at - line - 1) + 1;
    let line = before.matches('\n').count() + 1;
    (format!("{line}:{column}"), marked.replacen('«', "", 1))
}

const FUNCTION: &str = "  function void helper() { }\n";

/// Each place of a component's body where a name is declared, as a line of the body with a `«`
/// before the name.
const PLACES: &[&str] = &[
    // A local, in each kind of block the body holds.
    "  function void g() { number «helper = 1 }\n",
    "  function void g() { mut number «helper = 1 }\n",
    "  function void g() { if (yes) { number «helper = 1 } }\n",
    "  effect { number «helper = 1 }\n",
    "  effect { } cleanup { number «helper = 1 }\n",
    "  mount number m = 1 cleanup { number «helper = 1 }\n",
    "  after(3s) { number «helper = 1 }\n",
    "  derived number d = if (yes) { number «helper = 1; 1 } else 2\n",
    // A function of a function, and a parameter of one.
    "  function void g() { function void «helper() { } }\n",
    "  function void g(number «helper) { }\n",
    "  function void g() { function void h(number «helper) { } }\n",
    // A loop variable.
    "  function void g() { for (number «helper of xs) { } }\n",
    // A lambda's parameter.
    "  derived List<number> d = xs.map((number «helper) => 1)\n",
    "  function void g() { xs.map((number «helper) => { }) }\n",
    // A name bound by a pattern, alone and inside a case.
    "  derived number d = match (xs[0]) { «helper => 1 }\n",
    "  derived number d = match (r) { Ok(«helper) => 1; _ => 2 }\n",
    "  derived number d = match (r) { Ok(number «helper) => 1; _ => 2 }\n",
    "  function void g() { match (r) { Ok(«helper) => { }; _ => { } } }\n",
    // In markup.
    "  <p>@for (number «helper of xs; key 1) { <b>a</b> }</p>\n",
    "  <p>@match (r) { Ok(«helper) => { <b>a</b> }; _ => { <b>b</b> } }</p>\n",
    "  <p on:click=@{() => { number «helper = 1 }}>a</p>\n",
    "  <Boundary>\n    <p>a</p>\n  @catch («helper, ctx) {\n    <p>b</p>\n  }\n  </Boundary>\n",
];

const COMPONENT: &str = "component C(List<number> xs, Result<number, string> r, boolean yes) {\n";

#[test]
fn a_name_of_a_function_declared_above_or_below_in_the_body_is_taken() {
    for place in PLACES {
        let markup = place.trim_start().starts_with('<');
        let end = if markup { "}\n" } else { "  <p>a</p>\n}\n" };
        let check = |marked: &str, function: &str| {
            println!("{marked}");
            let (at, src) = unmark(marked);
            let file = resolve_whole_file("components/c.component.lr", &src);
            assert_eq!(
                file.errors,
                [already(&at, "helper", NoteId::TheNamedFunction, function)]
            );
        };
        check(&format!("{COMPONENT}{FUNCTION}{place}{end}"), "2:17");
        if !markup {
            check(&format!("{COMPONENT}{place}{FUNCTION}{end}"), "3:17");
        }
    }
}

/// The refused name is still what the code below it means, in its block: its uses are no second
/// error, before it or after it.
#[test]
fn the_uses_of_a_taken_name_are_no_error() {
    for place in [
        "  function void g() { number «helper = 1; log.info(helper + 1) }\n",
        "  function void g() { log.info(helper); number «helper = 1 }\n",
        "  function void g(number «helper) { log.info(helper + 1) }\n",
        "  function void g() { for (number «helper of xs) { log.info(helper) } }\n",
        "  derived List<number> d = xs.map((number «helper) => helper + 1)\n",
        "  derived number d = match (r) { Ok(«helper) => helper; _ => 2 }\n",
    ] {
        for (src, function) in [
            (
                format!("{COMPONENT}{FUNCTION}{place}  <p>a</p>\n}}\n"),
                "2:17",
            ),
            (
                format!("{COMPONENT}{place}{FUNCTION}  <p>a</p>\n}}\n"),
                "3:17",
            ),
        ] {
            println!("{src}");
            let (at, src) = unmark(&src);
            let file = resolve_whole_file("components/c.component.lr", &src);
            assert_eq!(
                file.errors,
                [already(&at, "helper", NoteId::TheNamedFunction, function)]
            );
        }
    }
}

/// Every kind of body that rule 2 names.
#[test]
fn a_store_a_page_and_a_layout_hold_their_functions_names_as_a_component_does() {
    let body = concat!(
        "  function void g(number «helper) { }\n",
        "  function void helper() { }\n",
    );
    for (path, open, close) in [
        ("lib/s.store.lr", "store S {\n", "}\n"),
        ("routes/page.lr", "page Home() {\n", "  <p>a</p>\n}\n"),
        (
            "routes/layout.lr",
            "layout Main(Markup children) {\n",
            "  <main>@{children}</main>\n}\n",
        ),
    ] {
        println!("{path}");
        let (at, src) = unmark(&format!("{open}{body}{close}"));
        let file = resolve_whole_file(path, &src);
        assert_eq!(
            file.errors,
            [already(&at, "helper", NoteId::TheNamedFunction, "3:17")]
        );
    }
}

/// At the root of the body itself, two names of one scope are declared in the order they're
/// written, whatever the first one is: the error is at the second.
#[test]
fn two_names_of_the_body_itself_are_one_error_at_the_second() {
    for (lines, first) in [
        (
            "  function void helper() { }\n  mut number «helper = 1\n",
            (NoteId::TheNamedFunction, "2:17"),
        ),
        (
            "  mut number helper = 1\n  function void «helper() { }\n",
            (NoteId::TheVariable, "2:14"),
        ),
        (
            "  function void helper() { }\n  function void «helper() { }\n",
            (NoteId::TheNamedFunction, "2:17"),
        ),
    ] {
        let (at, src) = unmark(&format!("component C() {{\n{lines}  <p>a</p>\n}}\n"));
        println!("{src}");
        let file = resolve_whole_file("components/c.component.lr", &src);
        assert_eq!(file.errors, [already(&at, "helper", first.0, first.1)]);
    }
}

/// "A page's or layout's `head` may use any value its body declares", so a name in it is
/// declared inside all of them.
#[test]
fn a_name_in_a_head_cant_take_one_the_body_declares_below_it() {
    let (at, src) = unmark(concat!(
        "page Home() {\n",
        "  head { title: titles.map((string «title) => title).join(\" \") }\n",
        "  string title = \"a\"\n",
        "  List<string> titles = [title]\n",
        "  <p>@{title}</p>\n",
        "}\n",
    ));
    let file = resolve_whole_file("routes/page.lr", &src);
    assert_eq!(
        file.errors,
        [already(&at, "title", NoteId::TheVariable, "3:10")]
    );
}

/// Rule 2 names the four bodies, and no other: in a function's own body "a name declared in a
/// block is visible from its declaration to the end of the block", its functions too. A name
/// above that is outside, and the two are side by side.
#[test]
fn a_name_above_a_declaration_of_a_plain_block_is_free() {
    for src in [
        "function void f() {\n  if (true) { number helper = 1 }\n  number helper = 2\n}\n",
        "function void f() {\n  function void g(number helper) { }\n  function void helper() { }\n}\n",
        // In a component, a value is visible from its declaration, as in any block.
        "component C() {\n  function void g() { number helper = 1 }\n  mut number helper = 2\n  <p>a</p>\n}\n",
        // Two functions side by side.
        "component C() {\n  function void g(number a) { }\n  function void h(number a) { number b = a }\n  <p>a</p>\n}\n",
    ] {
        let file = resolve_whole_file("components/c.component.lr", src);
        assert_eq!(file.errors, [], "{src}");
    }
}
