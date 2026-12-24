//! "Where the type in a `requires` or a `uses` clause is found nowhere, the clause has the error,
//! and each use of that name in the code the clause is for, like `Viewer.userId`, is `Unknown` with
//! none of its own" (Compiler → 10. The front end → Name resolution → Scopes inside a body, rule 4):
//! one import is missing, however often its value is used.

use laros_diagnostics::Code;

use crate::{assert_errors, error, no_type, unknown};

const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "lib/a.component.lr";

#[test]
fn the_uses_of_a_missing_type_that_a_function_requires_add_no_error() {
    for used in [
        "return Viewer.userId",
        "if (Viewer.name == \"x\") { return Viewer.userId }\n  return Viewer.name",
        "return \"${Viewer.name} ${Viewer?.name}\"",
        "List<string> all = [1].map((number n) => Viewer.name)\n  return all.join(\", \")",
        "List<string> all = [1].map((number n) => { return Viewer.name })\n  return all.join(\", \")",
        "function string inner() { return Viewer.name }\n  return inner()",
        "return Viewer.name.trim()",
        "Viewer.name = \"b\"\n  return \"a\"",
    ] {
        println!("{used}");
        let file = format!("function string a() requires «Viewer» {{\n  {used}\n}}\n");
        assert_errors(&[(SERVER, &file)], &[no_type("Viewer")]);
        let file = format!(
            "record Viewer {{ string userId\n  string name }}\n\
             function string a() requires Viewer {{\n  {used}\n}}\n"
        );
        assert_errors(&[(SERVER, &file)], &[]);
    }
}

#[test]
fn each_missing_type_of_a_clause_is_one_error_with_or_without_its_question_mark() {
    for (clause, used, missing) in [
        ("uses «Cart»?", "\"${Cart.id} ${Cart?.id}\"", vec!["Cart"]),
        (
            "uses «Cart»?, «Theme»",
            "\"${Cart?.id} ${Theme.mode}\"",
            vec!["Cart", "Theme"],
        ),
        (
            "requires «Viewer» uses «Cart»",
            "\"${Viewer.name} ${Cart.id}\"",
            vec!["Viewer", "Cart"],
        ),
    ] {
        println!("{clause}");
        let file = format!("function string a() {clause} {{ return {used} }}\n");
        let expected: Vec<_> = missing.into_iter().map(no_type).collect();
        assert_errors(&[(SERVER, &file)], &expected);
    }
}

/// Of a dotted type, it's the module that's found nowhere.
#[test]
fn a_dotted_type_of_a_module_that_isnt_imported_is_one_error_too() {
    let no_module = error(
        Code::F036,
        "no module named Stripe is imported",
        "Check the spelling, or import it: import * as Stripe from \"…\".",
    );
    assert_errors(
        &[(
            SERVER,
            "function string a() requires «Stripe».Hook { return Stripe.Hook.id }\n",
        )],
        &[no_module],
    );
}

#[test]
fn a_page_a_layout_a_component_and_a_method_with_the_clause_have_one_error_each() {
    for (path, file) in [
        (
            "routes/page.lr",
            "page Home() requires «Viewer» {\n  head { title: Viewer.name }\n  <p title=@{Viewer.name}>@{Viewer.name}</p>\n}\n",
        ),
        (
            "routes/layout.lr",
            "layout Frame(Markup children) requires «Viewer» { <main title=@{Viewer.name}>@{children}</main> }\n",
        ),
        (
            COMPONENT,
            "component A() uses «Viewer» {\n  string name = Viewer.name\n  <button on:click=@{() => { Viewer.go() }}>@{name}</button>\n}\n",
        ),
        (
            COMPONENT,
            "component A() {\n  function void save() requires «Viewer» { log.info(Viewer.name) }\n  <button on:click=@{() => save()}>a</button>\n}\n",
        ),
        (
            "lib/a.lr",
            "record Bill { number total }\nimpl Bill {\n  function string who() requires «Viewer» { return Viewer.name }\n}\n",
        ),
    ] {
        println!("{file}");
        assert_errors(&[(path, file)], &[no_type("Viewer")]);
    }
}

/// The attributes beside the clause are for the same declaration.
#[test]
fn an_attribute_beside_the_clause_uses_the_value_with_no_error() {
    let head = concat!(
        "tag Todos(string owner)\n",
        "@get @rateLimit(600 per 1m, by: ApiClient) @reads(Todos(owner: ApiClient.id))\n",
    );
    let file = format!(
        "{head}expose function string a() requires «ApiClient» {{ return ApiClient.id }}\n"
    );
    assert_errors(&[("db/todos.lr", &file)], &[no_type("ApiClient")]);
    // With no clause, the attribute's name is its own mistake.
    let file = "tag Todos(string owner)\n@reads(Todos(owner: «ApiClient».id))\n\
                function string a() { return \"a\" }\n";
    assert_errors(&[("db/todos.lr", file)], &[unknown("ApiClient", None)]);
}

/// "In the code the clause is for": another declaration's code has no clause that says so.
#[test]
fn a_use_outside_the_clauses_own_code_has_its_own_error() {
    assert_errors(
        &[(
            SERVER,
            concat!(
                "function string a() requires «Viewer» { return Viewer.name }\n",
                "function string b() { return «Viewer».name }\n",
            ),
        )],
        &[no_type("Viewer"), unknown("Viewer", None)],
    );
    assert_errors(
        &[(
            COMPONENT,
            concat!(
                "component A() {\n",
                "  function void save() requires «Viewer» { log.info(Viewer.name) }\n",
                "  function void other() { log.info(«Viewer».name) }\n",
                "  <button on:click=@{() => save()}>@{«Viewer».name}</button>\n",
                "}\n",
            ),
        )],
        &[
            no_type("Viewer"),
            unknown("Viewer", None),
            unknown("Viewer", None),
        ],
    );
}

/// `reports` names the type of what a function reports, and `where` a type parameter's interface:
/// neither gives the code a value of that name.
#[test]
fn a_missing_type_that_provides_no_value_leaves_a_use_its_own_error() {
    assert_errors(
        &[(
            SERVER,
            "expose function string a() reports «Progress» { return «Progress».done }\n",
        )],
        &[no_type("Progress"), unknown("Progress", None)],
    );
    assert_errors(
        &[(
            SERVER,
            "function string a<T>(T x) where T is «Shown» { return «Shown».text }\n",
        )],
        &[no_type("Shown"), unknown("Shown", None)],
    );
}

/// The clause and the code each have a mistake of their own where their names differ.
#[test]
fn a_misspelled_use_is_an_error_beside_the_clauses() {
    assert_errors(
        &[(
            SERVER,
            "function string a() requires «Viewer» { return «Viewr».name }\n",
        )],
        &[no_type("Viewer"), unknown("Viewr", None)],
    );
    let declared = "record Viewer { string name }\n";
    assert_errors(
        &[(
            SERVER,
            &format!("{declared}function string a() requires Viewer {{ return «Viewr».name }}\n"),
        )],
        &[unknown("Viewr", Some("Viewer"))],
    );
    // Misspelled in the clause, and the same in the code: the clause's is the one.
    let near = error(
        Code::F034,
        "no type named Viewr is declared or imported",
        "Check the spelling, or import it: import { Viewr } from \"…\". Did you mean Viewer?",
    );
    assert_errors(
        &[(
            SERVER,
            &format!("{declared}function string a() requires «Viewr» {{ return Viewr.name }}\n"),
        )],
        &[near],
    );
}
