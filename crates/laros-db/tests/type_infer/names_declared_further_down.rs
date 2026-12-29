//! What code may use above its declaration has its type there too: the functions of one body see each other in any
//! order, and a `head` sees every value of its body (Language specification → Declarations → Scope, rule 2).

use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::InProject;

const COMPONENT: InProject<'static> = InProject {
    path: "components/basket.component.lr",
    item: "Basket",
    before: "component Basket(List<string> lines) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_function_of_a_body_calls_one_that_stands_further_down() {
    let store = InProject {
        path: "lib/basket.store.lr",
        item: "Basket",
        before: "store Basket {\n  mut List<string> lines = []",
        ..COMPONENT
    };
    let calls = [
        "many(): number",
        "2: number",
        "many() * 2: number",
        "lines: List<string>",
        "lines.length: number",
    ];
    let twice = "function number twice() { return many() * 2 }";
    let many = "function number many() { return lines.length }";
    let above = format!("{twice}\n{many}");
    let words = format!("function string words() {{ return \"@{{many()}} lines\" }}\n{many}");
    let of_another_type = format!("function string words() {{ return «many()» }}\n{many}");

    COMPONENT.assert_types(&[(&above, &calls)]);
    store.assert_types(&[(&above, &[&["[]: List<string>"], &calls[..]].concat())]);
    for around in [COMPONENT, store] {
        around.assert_mistakes(vec![(
            &of_another_type,
            T010::Mismatch {
                found: "number",
                expected: "string",
            }
            .into(),
            &words,
        )]);
    }
}

#[test]
fn a_head_reads_a_value_that_stands_further_down() {
    let page = InProject {
        path: "routes/page.lr",
        item: "Home",
        before: "page Home() {",
        ..COMPONENT
    };
    page.assert_types(&[(
        "head { title: title.toUpperCase() }\nstring title = \"Welcome\"",
        &[
            "title: string",
            "title.toUpperCase(): string",
            "\"Welcome\": string",
        ],
    )]);
}
