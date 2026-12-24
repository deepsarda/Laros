//! A misspelled keyword of a declaration that stands in one place alone, like the `head` of a page,
//! the `config` of `app.config.lr` or the `assert` of a test, is one error that names it, as anywhere
//! else (Language specification → Statements → Statements of other languages). What follows each
//! keyword is from its production: Declarations → Values, Pages and layouts, Stores and Other
//! declarations, Styles → Syntax, and Statements → Statements in a test.

use super::misspelled_keywords::{Misspelled, assert_one_error_each};
use crate::Entry;

/// Texts with `¶` for the line of the keyword.
const IN_A_COMPONENT: (Entry, &str) = (
    Entry::File,
    "component C() {\n  mut number n = 1\n  ¶\n  <p>x</p>\n}\nrecord Below { string s }\n",
);
const IN_A_STORE: (Entry, &str) = (
    Entry::File,
    "store S {\n  mut number n = 1\n  ¶\n  function void f() { n += 1 }\n}\nrecord Below { string s }\n",
);
const IN_A_TEST: (Entry, &str) = (
    Entry::File,
    "test \"a\" {\n  Screen s = f()\n  ¶\n  g()\n}\nrecord Below { string s }\n",
);
const IN_A_BLOCK_OF_A_TEST: (Entry, &str) = (
    Entry::File,
    "test \"a\" {\n  if (a) {\n    ¶\n  }\n}\nrecord Below { string s }\n",
);
const ALONE_IN_ITS_FILE: (Entry, &str) = (Entry::File, "¶\n");
const ABOVE_ANOTHER: (Entry, &str) = (Entry::File, "¶\nrecord Below { string s }\n");
const UNDER_ATTRIBUTES: (Entry, &str) = (
    Entry::File,
    "import { d } from \"./d\"\n\n@maxAge(30d, renew: 1d)\n¶\n\nfunction void below() { }\n",
);

#[test]
fn a_misspelled_keyword_of_a_field_is_one_error_that_names_the_keyword() {
    let fields: [Misspelled; 4] = [
        (
            "derived",
            &["dervied", "derivd", "deriverd", "deirved"],
            &["§ number m = n * 2", "§ List<Todo> m = f(n)"],
        ),
        (
            "source",
            &["soruce", "sourc", "souce", "suorce"],
            &["§ Async<List<Todo>> l = listTodos()", "§ number m = f(n)"],
        ),
        (
            "url",
            &["ulr", "rul", "urll"],
            &["§ mut string q = \"\"", "§ mut Filter? q"],
        ),
        (
            "local",
            &["lcoal", "loacl", "locl", "locall"],
            &["§ mut string mode = \"light\"", "§ mut List<Todo> l = []"],
        ),
    ];
    assert_one_error_each(&fields, &[IN_A_COMPONENT, IN_A_STORE]);
}

#[test]
fn a_misspelled_head_or_style_is_one_error_that_names_the_keyword() {
    let head: Misspelled = (
        "head",
        &["haed", "hed", "heda", "heaad"],
        &[
            "§ { title: \"a\" }",
            "§ {\n    title: t\n    description: \"b\"\n  }",
        ],
    );
    let style: Misspelled = (
        "style",
        &["stlye", "styel", "styl", "stile"],
        &[
            "§ { p { color: red } }",
            "§ {\n    .a:hover { margin: 0 4px; }\n    p { color: red; }\n  }",
        ],
    );
    assert_one_error_each(
        &[head],
        &[
            (
                Entry::File,
                "page P() {\n  ¶\n  <p>x</p>\n}\nrecord Below { string s }\n",
            ),
            (
                Entry::File,
                "layout L(Markup children) {\n  ¶\n  <main>@{children}</main>\n}\n",
            ),
        ],
    );
    assert_one_error_each(
        &[style],
        &[
            (
                Entry::File,
                "component C() {\n  <p>x</p>\n  ¶\n}\nrecord Below { string s }\n",
            ),
            (Entry::File, "page P() {\n  <p>x</p>\n\n  ¶\n}\n"),
        ],
    );
}

#[test]
fn a_misspelled_keyword_of_a_file_of_its_own_is_one_error_that_names_the_keyword() {
    let blocks: [Misspelled; 4] = [
        (
            "config",
            &["confg", "cofnig", "conifg", "configg"],
            &[
                "§ { name: \"a\" }",
                "§ {\n  name: \"a\"\n  env {\n    @masked string key\n  }\n}",
            ],
        ),
        (
            "tokens",
            &["toknes", "tokesn", "token", "tokns"],
            &["§ {\n  color { ink: \"#111\" }\n  space { gap: 4px }\n}"],
        ),
        (
            "theme",
            &["thmee", "them", "teme", "theem"],
            &["§ Dark { color { ink: \"#111\"; gap: 4px } }"],
        ),
        (
            "collection",
            &["colection", "collecton", "colleciton", "collectoin"],
            &[
                "§ BlogPost from \"content/blog/*.md\" {\n  string title\n  boolean draft = false\n}",
            ],
        ),
    ];
    assert_one_error_each(&blocks, &[ALONE_IN_ITS_FILE, ABOVE_ANOTHER]);
}

#[test]
fn a_misspelled_keyword_of_a_server_file_is_one_error_that_names_the_keyword() {
    let declarations: [Misspelled; 4] = [
        (
            "tag",
            &["tga", "atg", "tagg"],
            &[
                "§ Catalog",
                "§ Todos(@owner UserId owner)",
                "§ Todos(string id, number n)",
            ],
        ),
        (
            "session",
            &["sesion", "sesssion", "sessoin", "seesion"],
            &["§ SessionData"],
        ),
        (
            "cookie",
            &["cooke", "coookie", "cokkie", "cookei"],
            &["§ Currency currency", "§ string theme"],
        ),
        (
            "metric",
            &["metirc", "meric", "metrci"],
            &["§ Counter<CheckoutLabels> checkouts"],
        ),
    ];
    assert_one_error_each(
        &declarations,
        &[ALONE_IN_ITS_FILE, ABOVE_ANOTHER, UNDER_ATTRIBUTES],
    );
}

#[test]
fn a_misspelled_statement_of_a_test_is_one_error_that_names_the_keyword() {
    let statements: [Misspelled; 3] = [
        (
            "assert",
            &["asert", "assrt", "asssert", "assret"],
            &["§ a == 1", "§ !a", "§ s.getByText(\"Milk\").isVisible()"],
        ),
        (
            "provide",
            &["provdie", "porvide", "provid", "prvide"],
            &[
                "§ viewer",
                "§ Viewer { userId: me, name: \"Asha\" }",
                "§ f(1)",
            ],
        ),
        (
            "mock",
            &["mcok", "mok", "mokc", "mockk"],
            &[
                "§ listTodos => Done([], freshness: Stale(Offline))",
                "§ db.users.isAdmin => false",
            ],
        ),
    ];
    assert_one_error_each(&statements, &[IN_A_TEST, IN_A_BLOCK_OF_A_TEST]);
}

/// `after` alone starts a timer; `after response` runs its block once the answer is sent.
#[test]
fn a_misspelled_after_before_response_is_one_error_that_names_the_keyword() {
    let after: Misspelled = (
        "after",
        &["atfer", "afer", "aftr", "aftre"],
        &["§ response { a() }", "§ response {\n    a()\n    b()\n  }"],
    );
    assert_one_error_each(
        &[after],
        &[
            (Entry::Body, "¶\nz = 1\n"),
            (
                Entry::File,
                "function void f() {\n  g()\n  ¶\n  h()\n}\nrecord Below { string s }\n",
            ),
        ],
    );
}
