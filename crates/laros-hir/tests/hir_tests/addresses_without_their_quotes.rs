//! An address without its quotes is the parser's one error, "and its value is the text as it's
//! written" (Language specification → Lexical structure → Comments, rule 4), so a body holds what it
//! holds for that text in quotes.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::same_lines::assert_same_lines;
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
    [lower_body_alone(&owner).0, lower_signature_alone(&owner).0].map(|body| {
        assert_eq!(body.diagnostics, [], "{src}");
        body.dump()
    })
}

/// Declarations with `§` where a text stands, each on a line of its own, since a line shows one error.
const PLACES: [(&str, &str); 4] = [
    ("lib/a.lr", "string home = §\n"),
    (
        "lib/a.lr",
        "function void go(string x = §) {\n  f({ \"a\": §,\n    §: 1 }, \"a @{x} b\")\n}\n",
    ),
    (
        "lib/a.lr",
        "function void go(string x) {\n  match (x) {\n    § => f(1)\n    \"b\" | § => f(2)\n    _ => g()\n  }\n}\n",
    ),
    (
        "components/a.component.lr",
        "component A(string x = §) {\n  <a href=@{§}\n    title=\"a @{§}\">\n    @{§}</a>\n}\n",
    ),
];

/// "In the string that the quick fix writes, a `${id}` in it is a hole", and until then it's text, as
/// `$\{id\}` is in quotes. So a pattern may have one too.
#[test]
fn an_address_has_the_value_of_its_text() {
    for (path, place) in PLACES {
        for address in [
            "https://example.com:80/a_(b)?c=1#d.e",
            "https://example.com/${x}/a?b=${f(1)}",
        ] {
            let codes = vec![Code::S183; place.matches('§').count()];
            let src = place.replace('§', address);
            let text = format!("\"{}\"", address.replace("${", "$\\{"));
            let meant = dumps(path, &place.replace('§', &text), &[]);
            assert!(meant.concat().contains(address), "{meant:?}");
            for (found, meant) in dumps(path, &src, &codes).iter().zip(&meant) {
                assert_same_lines!(found, meant, "{src}");
            }
        }
    }
}
