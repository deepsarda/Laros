//! Correct `return`s in and around a body of markup: "A function, a lambda and a handler inside the body have
//! their `return` as anywhere" (Language specification → Declarations → Components, pages and layouts,
//! rule 8), and so has one inside an `after response` block (Statements → after response, on a server,
//! rule 3). None of them has an error. The ones that are refused are in
//! [`returns_where_none_can_stand`](super::returns_where_none_can_stand).

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

#[test]
fn a_return_in_a_function_a_lambda_or_a_handler_inside_a_body_is_no_error() {
    let input = concat!(
        "component Card(List<number> l) {\n",
        "  function number twice(number a) { return a * 2 }\n",
        "  function Markup row(number a) {\n",
        "    if (a > 1) { return <li>b</li> }\n",
        "    return <li>@{a}</li>\n",
        "  }\n",
        "  List<number> all = l.map((number a) => { return twice(a) })\n",
        "  <button on:click=@{() => {\n",
        "    if (l.isEmpty) { return }\n",
        "    log.info(all)\n",
        "  }}>a</button>\n",
        "  <ul>@for (number a of l; key a) { <li>@{row(a)}</li> }</ul>\n",
        "}\n",
    );
    assert_parse("returns_inside_a_body_of_markup", Entry::File, input, &[]);
}

/// The block of an `effect`, a `cleanup` or a timer is code that runs later, and shows nothing.
#[test]
fn a_return_in_an_effect_a_cleanup_a_timer_or_a_callback_of_a_body_is_no_error() {
    let mut wrong = Vec::new();
    let bodies = [
        "component Card(boolean b, number a) {\n  §\n  <p>c</p>\n}\nnumber n = 1\n",
        "page Home() {\n  <p>c</p>\n  §\n}\nnumber n = 1\n",
        "layout Frame(Markup children) {\n  §\n  <p>@{children}</p>\n}\nnumber n = 1\n",
    ];
    let owners = [
        "effect { § }",
        "effect { g() } cleanup { § }",
        "mount Chart c = f() cleanup { § }",
        "after(4s) { § }",
        "every(1s) { § }",
        "everyFrame (Duration step) { § }",
        "mut Timer t = after(4s) { § }",
        "List<number> r = l.map((number e) => { § })",
        "derived number d = f((number e) => { § }, 1)",
        "function void run() { § }",
        "function void run() { after(1s) { § } }",
    ];
    let codes = [
        "return",
        "if (b) { return }\n    g()",
        "while (b) { return }",
        "while (b) {\n      if (a > 1) { return }\n      g()\n    }",
        "for (number i of l) { if (i == a) { return } }",
        "match (a) {\n      1 => { return }\n      _ => g()\n    }",
        "string s = if (b) { return } else { \"c\" }\n    g(s)",
    ];
    for body in bodies {
        for owner in owners {
            for code in codes {
                let input = body.replace('§', &owner.replace('§', code));
                let found = check(Entry::File, &input).diags;
                if !found.is_empty() {
                    wrong.push(format!("{input:?}\n  {found:?}"));
                }
            }
        }
    }
    assert_none(&wrong, bodies.len() * owners.len() * codes.len());
}

#[test]
fn the_trees_of_code_with_a_return_in_a_body_of_markup() {
    let input = concat!(
        "component Card(boolean b, number a) {\n",
        "  effect {\n",
        "    if (b) { return }\n",
        "    g()\n",
        "  } cleanup { return }\n",
        "  mount Chart c = f() cleanup { while (b) { return } }\n",
        "  after(4s) { return }\n",
        "  number d = f((number e) => { return e })\n",
        "  <p>@{d}</p>\n",
        "}\n",
    );
    assert_parse(
        "returns_of_code_in_a_body_of_markup",
        Entry::File,
        input,
        &[],
    );
}

/// "A function, a lambda and a handler inside the body have their `return` as anywhere", with a
/// `while` around them or inside them.
#[test]
fn a_return_in_a_function_or_a_lambda_in_a_while_is_no_error() {
    let input = concat!(
        "component Card(List<number> l, boolean b) {\n",
        "  while (b) {\n",
        "    function number twice(number a) { return a * 2 }\n",
        "    List<number> all = l.map((number a) => { return twice(a) })\n",
        "    g(all, () => {\n",
        "      if (b) { return }\n",
        "      h()\n",
        "    })\n",
        "  }\n",
        "  function number? first(List<number> all) {\n",
        "    while (b) {\n",
        "      if (all.isEmpty) { return null }\n",
        "      return all[0]\n",
        "    }\n",
        "    return null\n",
        "  }\n",
        "  <button on:click=@{() => {\n",
        "    while (b) { return }\n",
        "  }}>@{first(l)}</button>\n",
        "}\n",
        "page Home(boolean b) {\n",
        "  while (b) { g(() => { return }) }\n",
        "}\n",
        "layout Frame(Markup children, boolean b) {\n",
        "  while (b) { g((number a) => { return a }) }\n",
        "  <main>@{children}</main>\n",
        "}\n",
    );
    assert_parse(
        "returns_of_code_in_a_while_of_a_body",
        Entry::File,
        input,
        &[],
    );
}

/// "A function, a lambda and a handler inside the body have their `return` as anywhere", with such a
/// block around them or inside them.
#[test]
fn a_return_in_a_function_or_a_lambda_in_a_blocks_value_is_no_error() {
    let input = concat!(
        "component Card(List<number> l, boolean b) {\n",
        "  List<number> all = if (b) {\n",
        "    function number twice(number a) { return a * 2 }\n",
        "    l.map((number a) => { return twice(a) })\n",
        "  } else { [] }\n",
        "  Markup button = if (b) {\n",
        "    <button on:click=@{() => { if (b) { return }; g() }}>a</button>\n",
        "  } else { <p>c</p> }\n",
        "  function string name(number a) {\n",
        "    string s = if (a > 1) { return \"b\" } else { \"c\" }\n",
        "    return match (a) {\n",
        "      1 => { return s }\n",
        "      _ => \"d\"\n",
        "    }\n",
        "  }\n",
        "  <p title=@{f(if (b) { g(() => { return 1 }) } else { 2 })}>@{name(1)}@{button}</p>\n",
        "  <ul>@for (number a of all; key a) { <li>@{a}</li> }</ul>\n",
        "}\n",
        "page Home(boolean b) {\n",
        "  <p>@{if (b) { f(() => { return 1 }) } else { 2 }}</p>\n",
        "}\n",
        "layout Frame(Markup children, boolean b) {\n",
        "  number a = match (b) {\n",
        "    true => { f(() => { return 1 }) }\n",
        "    _ => 2\n",
        "  }\n",
        "  <main title=@{a}>@{children}</main>\n",
        "}\n",
    );
    assert_parse(
        "returns_of_code_in_blocks_used_as_a_value",
        Entry::File,
        input,
        &[],
    );
}

/// The function's own `return` is as ever around such a block, and so is one of a function or a
/// lambda inside it.
#[test]
fn a_return_outside_of_the_block_or_in_a_function_inside_it_is_no_error() {
    let input = concat!(
        "expose function Result<Viewer, E> save(string a, boolean b) {\n",
        "  if (b) { return Err(Gone) }\n",
        "  after response {\n",
        "    function number twice(number c) { return c * 2 }\n",
        "    List<number> all = l.map((number c) => { return twice(c) })\n",
        "    if (b) { g(() => { return }) }\n",
        "    for (number c of all) { g((number d) => { return c + d }) }\n",
        "    while (b) {\n",
        "      g(() => {\n",
        "        if (b) { return }\n",
        "        h()\n",
        "      })\n",
        "    }\n",
        "    match (a) {\n",
        "      \"\" => { g(() => { return 1 }) }\n",
        "      _ => mail(a)\n",
        "    }\n",
        "  }\n",
        "  while (b) { return Ok(a) }\n",
        "  return Ok(a)\n",
        "}\n",
        "function number f() {\n",
        "  after response { mail(a) }\n",
        "  return 1\n",
        "}\n",
    );
    assert_parse(
        "returns_around_a_block_after_the_response",
        Entry::File,
        input,
        &[],
    );
}
