//! An address without its quotes is the parser's one error, "and its value is the text as it's
//! written" (Language specification → Lexical structure → Comments, rule 4), so a body holds what it
//! holds for that text in quotes.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_body, lower_item_tree, lower_signature_body};
use laros_syntax::parse_file;

use crate::{fp, shown_codes};

/// The dumps of the block body and the signature body of the declaration `src`, whose syntax
/// errors are `codes`.
#[track_caller]
fn dumps(path: &str, src: &str, codes: &[Code]) -> [String; 2] {
    let parsed = parse_file(&fp(path), src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&fp(path), &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    [lower_body(&owner).0, lower_signature_body(&owner).0].map(|body| {
        assert_eq!(body.diagnostics, [], "{src}");
        body.dump()
    })
}

/// Declarations with `§` where a text stands, each on a line of its own, since a line shows one error.
const PLACES: [(&str, &str); 13] = [
    ("lib/a.lr", "string home = §\n"),
    ("lib/a.lr", "function string go() { return § }\n"),
    ("lib/a.lr", "function void go() { string s = §; f(s) }\n"),
    (
        "lib/a.lr",
        "function void go() {\n  f(§,\n    [§],\n    url: §)\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go() {\n  f({ \"a\": §,\n    §: 1 },\n    Link { url: § })\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go(string x) {\n  if (x == §) {\n    f(x ?? §)\n  }\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go() {\n  f(() => §,\n    \"a @{§} b\")\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go(string x) {\n  match (x) {\n    § => f(1)\n    \"b\" | § => f(2)\n    _ => g()\n  }\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go(Link? x) {\n  match (x) {\n    Link(§, _) => f(1)\n    _ => g()\n  }\n}\n",
    ),
    ("lib/a.lr", "function void go(string x = §) { f(x) }\n"),
    ("lib/a.lr", "record R {\n  string s = §\n}\n"),
    ("lib/a.lr", "store S {\n  mut string s = §\n}\n"),
    (
        "components/a.component.lr",
        "component A(string x = §) {\n  <a href=@{§}\n    title=\"a @{§}\">\n    @{§}</a>\n}\n",
    ),
];

#[test]
fn an_address_has_the_value_of_its_text() {
    for (path, place) in PLACES {
        for address in [
            "https://example.com/a",
            "http://localhost:3000",
            "https://example.com:80/a_(b)?c=1#d.e",
        ] {
            let codes = vec![Code::S183; place.matches('§').count()];
            let src = place.replace('§', address);
            let meant = dumps(path, &place.replace('§', &format!("\"{address}\"")), &[]);
            assert!(meant.concat().contains(address), "{meant:?}");
            assert_eq!(dumps(path, &src, &codes), meant, "{src}");
        }
    }
}

/// "In the string that the advice writes, a `${id}` in it is a hole", and until then it's text, as
/// `$\{id\}` is in quotes. So a pattern may have one too.
#[test]
fn a_dollar_brace_in_an_address_is_text_until_the_quotes_are_there() {
    let address = "https://example.com/${x}/a?b=${f(1)}";
    let text = format!("\"{}\"", address.replace("${", "$\\{"));
    for (path, place) in PLACES {
        let codes = vec![Code::S183; place.matches('§').count()];
        let src = place.replace('§', address);
        let meant = dumps(path, &place.replace('§', &text), &[]);
        assert_eq!(dumps(path, &src, &codes), meant, "{src}");
    }
}
