//! Correct code that looks most like the mistakes with names from React, from other languages and
//! with Laros's own words, called: it has no error. "One that your file declares or imports is yours"
//! (API reference → 3.10 JavaScript globals and what replaces them), and a word like `ref` or `effect`
//! is a keyword "only in the position shown. Anywhere else, they're ordinary names" (Language
//! specification → Lexical structure → Keywords → Contextual keywords).
//!
//! Name lookup never reports some names, whatever declares them. So each program here has a twin that
//! does have an error: the same without its declaration, or with the mistake beside the correct code.

use laros_diagnostics::Code;

use crate::{Expected, assert_declares, assert_errors, assert_no_errors, error};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// The names of the tables that a program is likeliest to have as its own.
const NAMES: [&str; 18] = [
    "ref",
    "derived",
    "effect",
    "mount",
    "after",
    "every",
    "everyFrame",
    "props",
    "onMount",
    "this",
    "super",
    "not",
    "typeof",
    "memo",
    "range",
    "len",
    "print",
    "useState",
];

fn no_function(word: &str, advice: &str) -> Expected {
    error(Code::F056, &format!("`{word}` isn't a function"), advice)
}

const NO_REF: &str =
    "Write `mut number count = 0` for a value, or `ref dom.HTMLDivElement box` for an element.";

/// Each way to declare a name, and its uses. Without the declaration each use is an error.
#[test]
fn a_function_or_a_value_with_such_a_name_is_right_where_its_declared() {
    for (path, text, declaration, uses) in [
        (
            LR,
            "PLACE\nfunction void go() { log.info(¤) }\n",
            "function number §(number a) { return a }",
            "«§»(1), «§»(«§»(2))",
        ),
        (
            LR,
            "PLACE\nfunction void go() { ¤ }\n",
            "function void §(() => void f) { f() }",
            "«§»(() => { log.info(1) })",
        ),
        (
            LR,
            "PLACE\nfunction void go() { ¤ }\n",
            "function void §(Duration wait, () => void f) { f() }",
            "«§»(5s, () => { log.info(1) })",
        ),
        (
            LR,
            "PLACE\nfunction void go() { log.info(¤) }\n",
            "number § = 1",
            "«§», «§» + 1",
        ),
        (
            LR,
            "import { otherPLACE } from \"react\"\nfunction void go() { log.info(other, ¤) }\n",
            ", §",
            "«§»(1), «§»",
        ),
        (
            LR,
            "function void go(number aPLACE) { log.info(a, ¤) }\n",
            ", number §",
            "«§», -«§»",
        ),
        (
            LR,
            "function void go(number aPLACE) { log.info(a, ¤) }\n",
            ", (number) => number §",
            "«§»(1), «§»(a)",
        ),
        (
            LR,
            "function void go() {\n  PLACE\n  log.info(¤)\n}\n",
            "mut number § = 0",
            "«§», «§» * 2",
        ),
        (
            LR,
            "function void go() {\n  PLACE\n  log.info(¤)\n}\n",
            "function number §(number a) { return a }",
            "«§»(1)",
        ),
        (
            LR,
            "function void go(List<number> l) { l.forEach((number aPLACE) => log.info(a, ¤)) }\n",
            ", number §",
            "«§», «§» + 1",
        ),
        (
            COMPONENT,
            "component C(number aPLACE) {\n  <p title=@{\"${¤}\"}>@{a}</p>\n}\n",
            ", number §",
            "«§»",
        ),
        (
            COMPONENT,
            "component C(number aPLACE) {\n  <p on:click=@{() => ¤}>@{a}</p>\n}\n",
            ", () => void §",
            "«§»()",
        ),
        (
            COMPONENT,
            "component C(number a) {\n  PLACE\n  <p>@{a}@{¤}</p>\n}\n",
            "derived number § = a + 1",
            "«§» + 1",
        ),
        (
            COMPONENT,
            "component C(number a) {\n  PLACE\n  <p>@{a}@{¤}</p>\n}\n",
            "mut number § = a",
            "«§» + 1",
        ),
    ] {
        for name in NAMES {
            println!("{name}");
            assert_declares(
                (path, &text.replace("PLACE", "§")),
                (&declaration.replace('§', name), ""),
                &uses.replace('§', name),
                &[],
            );
        }
    }
}

/// A record, a method, a member, a key and an argument with the names, beside one bare use of the same
/// name, which is the file's one error.
#[test]
fn a_field_a_member_or_an_argument_with_such_a_name_is_right() {
    for name in NAMES {
        println!("{name}");
        let correct = concat!(
            "record Box { number §; number other }\n",
            "impl Box {\n",
            "  function number twice() { return self.§ * 2 }\n",
            "}\n",
            "record Tool { string s }\n",
            "impl Tool {\n",
            "  function number §(number a) { return a }\n",
            "  function number both() { return self.§(1) + self.§(2) }\n",
            "}\n",
            "union Shape = Round(number §) | Flat\n",
            "function number take(number §) { return § }\n",
            "function void go(Box box, Tool tool, Box? none) {\n",
            "  Box made = { §: 1, other: 2 }\n",
            "  log.info(box.§, box.§ + 1, tool.§(1), none?.§, made.with(§: 2), take(§: 3))\n",
            "}\n",
        )
        .replace('§', name);
        assert_no_errors(&[(LR, &correct)]);
        let bare = format!("{correct}function void other() {{ log.info(«{name}»(1)) }}\n");
        crate::assert_undeclared(&[(LR, &bare)]);
    }
}

/// An attribute's name is its component's parameter.
#[test]
fn an_attribute_with_such_a_name_is_right() {
    for name in [
        "props", "onMount", "effect", "derived", "this", "memo", "range",
    ] {
        println!("{name}");
        let correct = concat!(
            "component Card(number §) { <p>@{§}</p> }\n",
            "component C(number a) { <Card §=@{a} /> }\n",
        )
        .replace('§', name);
        assert_no_errors(&[(COMPONENT, &correct)]);
        let bare = correct.replace("@{a}", &format!("@{{«{name}»(1)}}"));
        crate::assert_undeclared(&[(COMPONENT, &bare)]);
    }
}

/// Each word in the form that the language has for it, and the same call written as a function.
#[test]
fn the_real_forms_of_the_words_are_right() {
    for (word, right, called, advice) in [
        (
            "effect",
            "effect { log.info(a) }",
            "«effect»(() => { log.info(a) })",
            "Write its code in a block: `effect { … }`.",
        ),
        (
            "effect",
            "effect { log.info(a) } cleanup { log.info(1) }",
            "«effect»(() => { log.info(a) }, [a])",
            "Write its code in a block: `effect { … }`.",
        ),
        (
            "mount",
            "mount Chart chart = Chart(canvas)",
            "Chart chart = «mount»(() => Chart(canvas))",
            "Write `effect { … }` instead, or `mount T name = …` for a value that's made once.",
        ),
        (
            "mount",
            "mount Chart chart = Chart(canvas) cleanup { chart.destroy() }",
            "«mount»(() => { log.info(Chart(canvas)) })",
            "Write `effect { … }` instead, or `mount T name = …` for a value that's made once.",
        ),
        (
            "after",
            "effect { after(500ms) { log.info(a) } }",
            "effect { «after»(500ms, () => { log.info(a) }) }",
            "Write its code in a block: `after(500ms) { … }`.",
        ),
        (
            "every",
            "effect { every(5s) { log.info(a) } }",
            "effect { «every»(5s, () => { log.info(a) }) }",
            "Write its code in a block: `every(5s) { … }`.",
        ),
        (
            "everyFrame",
            "effect { everyFrame (Duration step) { log.info(step) } }",
            "effect { «everyFrame»((Duration step) => { log.info(step) }) }",
            "Write its code in a block: `everyFrame (Duration step) { … }`.",
        ),
        (
            "derived",
            "derived number b = a + 1",
            "number b = «derived»(() => a + 1)",
            "Write `derived number total = a + b`.",
        ),
        (
            "derived",
            "derived number b = (a + 1) * 2",
            "number b = «derived»((a + 1) * 2)",
            "Write `derived number total = a + b`.",
        ),
        (
            "ref",
            "ref dom.HTMLDivElement box",
            "number box = «ref»(0)",
            NO_REF,
        ),
        (
            "ref",
            "mut number box = 0",
            "mut number box = «ref»(0)",
            NO_REF,
        ),
    ] {
        let component = |line: &str| {
            let canvas = "ref dom.HTMLCanvasElement canvas";
            format!(
                "import {{ Chart }} from \"chart.js\"\ncomponent C(number a) {{\n  {canvas}\n  {line}\n  <canvas ref=@{{canvas}}>@{{a}}</canvas>\n}}\n"
            )
        };
        println!("{right}");
        assert_no_errors(&[(COMPONENT, &component(right))]);
        assert_errors(
            &[(COMPONENT, &component(called))],
            &[no_function(word, advice)],
        );
    }
}

/// `self` is right all over an `impl`, in functions and lambdas too, and an error anywhere else.
#[test]
fn self_in_an_impl_is_right_wherever_it_stands() {
    let outside = || {
        error(
            Code::F039,
            "`self` is written only inside an impl, where it's the value the method was called on",
            "Take the value as a parameter instead.",
        )
    };
    for uses in [
        "log.info(«self».title)",
        "log.info(«self»)",
        "log.info(«self».label(), («self»).title, «self»?.title)",
        "log.info(\"${«self».title}\", a: «self», [«self»])",
        "take(«self»)",
        "log.info(«self» == «self»)",
        "xs.forEach((string x) => log.info(x + «self».title))",
        "function string inner() { return «self».title }; log.info(inner())",
        "if («self».title == \"a\") { return }",
        "Todo other = «self».with(title: \"b\"); log.info(other)",
    ] {
        println!("{uses}");
        let types = "record Todo { string title }\nfunction void take(Todo a) { log.info(a) }\n";
        let method =
            format!("{types}impl Todo {{ function void go(List<string> xs) {{ {uses} }} }}\n");
        assert_no_errors(&[(LR, &method.replace(['«', '»'], ""))]);
        let function = format!("{types}function void go(List<string> xs) {{ {uses} }}\n");
        let count = uses.matches('«').count();
        assert_errors(&[(LR, &function)], &vec![outside(); count]);
    }
}

/// Names that begin or end like one of the tables', or that have it in the middle.
#[test]
fn a_name_that_only_has_such_a_name_in_it_is_a_name_like_any_other() {
    for name in [
        "thisOne",
        "this1",
        "not_this",
        "propsOf",
        "cardProps",
        "refs",
        "refresh",
        "myRef",
        "derivedTotal",
        "effects",
        "sideEffect",
        "mounted",
        "onMounted",
        "afterwards",
        "everyone",
        "everyFrames",
        "superb",
        "notes",
        "nothingElse",
        "typeofs",
        "useStates",
        "useRefs",
        "memos",
        "length",
        "ranges",
        "prints",
        "nils",
        "undefinedOnes",
        "requireAll",
        "strs",
        "selfish",
        "itself",
        "react",
    ] {
        for (path, text, declaration, uses) in [
            (
                LR,
                "§\nfunction void go() { log.info(¤) }\n",
                "function number NAME(number a) { return a }",
                "«NAME»(1), «NAME»(2) + 1",
            ),
            (
                LR,
                "function void go(number a§) { log.info(a, ¤) }\n",
                ", number NAME",
                "«NAME», «NAME».size",
            ),
            (
                COMPONENT,
                "component C(number a§) { <p class=@{\"${¤}\"}>@{a}</p> }\n",
                ", number NAME",
                "«NAME»",
            ),
        ] {
            assert_declares(
                (path, text),
                (&declaration.replace("NAME", name), ""),
                &uses.replace("NAME", name),
                &[],
            );
        }
    }
}

/// The same for components and types beside `<Fragment>` and `React`.
#[test]
fn a_component_or_a_type_with_a_name_like_one_of_reacts_is_right() {
    for (declaration, uses) in [
        (
            "component Fragment(Markup children) { <p>@{children}</p> }",
            "«<Fragment><p>a</p></Fragment>»",
        ),
        (
            "component Fragments(Markup children) { <p>@{children}</p> }",
            "«<Fragments><p>a</p></Fragments>»",
        ),
        (
            "component FragmentList() { <p>a</p> }",
            "«<FragmentList />»",
        ),
        ("component React() { <p>a</p> }", "«<React />»"),
    ] {
        assert_declares(
            (COMPONENT, "§\ncomponent C() { <div>¤</div> }\n"),
            (declaration, ""),
            uses,
            &[],
        );
    }
    for name in ["Ref", "Props", "Effect", "Reactor", "ReactNode"] {
        assert_declares(
            (
                LR,
                "§\nfunction void go(¤ a, List<¤> b) { log.info(a, b) }\n",
            ),
            (&format!("record {name} {{ number n }}"), ""),
            &format!("«{name}»"),
            &[],
        );
    }
}

/// React itself is a package like any other: what's imported from it is the file's own.
#[test]
fn code_that_uses_the_react_package_is_right() {
    for (import, uses) in [
        (
            "import React from \"react\"",
            "«React».version, «React».createElement(\"p\")",
        ),
        (
            "import * as React from \"react\"",
            "«React».version, «React».useState(0)",
        ),
        (
            "import { useState, useRef } from \"react\"",
            "«useState»(0), «useRef»(0)",
        ),
        ("import { useState as state } from \"react\"", "«state»(0)"),
    ] {
        let text = "§\nfunction void go() { log.info(¤) }\n";
        // A name after `React.` that Laros has something for has its error over both.
        if uses.contains("React».useState") {
            assert_no_errors(&[(
                LR,
                &text
                    .replace('§', import)
                    .replace('¤', uses)
                    .replace(['«', '»'], ""),
            )]);
        } else {
            assert_declares((LR, text), (import, ""), uses, &[]);
        }
    }
}

/// A page's text, a string and a comment hold no code.
#[test]
fn text_a_string_and_a_comment_may_say_anything() {
    let said = "this.title props.title React.useState(0) effect(() => 1) ref(0) not(a) typeof(a) super.a()";
    let file = format!(
        "<!-- {said} -->\ncomponent C(string title) {{\n  <!-- {said} -->\n  string a = \"{said}\"\n  <p title=\"{said}\">{said} @{{a}}</p>\n}}\n"
    );
    assert_no_errors(&[(COMPONENT, &file)]);
    // In a hole the same is code.
    let in_a_hole = file.replace("@{a}", "@{a + «this».title}");
    assert_errors(
        &[(COMPONENT, &in_a_hole)],
        &[error(Code::F008, "Laros has no `this`", "Use `title`.")],
    );
}
