//! Where a parameter with a default may stand: behind those without one in a function, and anywhere in a component and
//! a page.

use laros_diagnostics::messages::T007;

use crate::{RenderedDiag, file_diags_rendered, make_db};

#[test]
fn t007_default_param_before_required_is_error_on_functions_and_methods_but_allowed_on_components_and_pages()
 {
    let fn_src = concat!(
        "function number add(number a = 1, number b) { return a + b }\n",
        "record Box { number n }\n",
        "impl Box {\n",
        "  function number bump(number step = 1, number extra) { return self.n + step + extra }\n",
        "}\n",
    );
    let ui_src = concat!(
        "component Button(boolean disabled = false, string label, void onClick()) {\n",
        "  <button disabled=@{disabled} on:click=@{() => onClick()}>@{label}</button>\n",
        "}\n",
    );
    let page_src = concat!(
        "page Search(number page = 1, string query) {\n",
        "  <p>@{query}</p>\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", fn_src),
        ("components/button.component.lr", ui_src),
        ("routes/search/[page]/[query]/page.lr", page_src),
    ]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T007 {
                    name: "a",
                    required: "b",
                },
                "lib/a.lr",
                fn_src,
                "number b",
                0,
            ),
            RenderedDiag::expected(
                T007 {
                    name: "step",
                    required: "extra",
                },
                "lib/a.lr",
                fn_src,
                "number extra",
                0,
            ),
        ]
    );
    assert_eq!(
        file_diags_rendered(&db, "components/button.component.lr"),
        vec![]
    );
    assert_eq!(
        file_diags_rendered(&db, "routes/search/[page]/[query]/page.lr"),
        vec![]
    );
}
