//! A `"""` string that is a pattern is the text its lines hold, as any `"""` string is (Language specification →
//! Lexical structure → Literals → Strings → Multi-line strings).

use laros_hir::{BodyOwner, Literal, Pat, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;

/// The pattern arena of a function whose one statement is a `match` with `arms`. It has no error.
fn lowered(arms: &str) -> Vec<Pat> {
    let src = format!("function number f(string? a) {{\n  match (a) {{\n{arms}  }}\n}}\n");
    let path = fp("lib/a.lr");
    let parsed = parse_file(&path, src.as_str());
    assert_eq!(parsed.errors(), &[], "{src}");
    let root = parsed.syntax();
    let (tree, map) = lower_item_tree(&path, &root);
    let decl = map.item_ptr(&tree.items[0].key).unwrap().to_node(&root);
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl).expect("a declaration"));
    assert_eq!(body.diagnostics, [], "{src}");
    body.pats.iter().map(|(_, pat)| pat.clone()).collect()
}

#[test]
fn a_pattern_laid_out_well_is_its_text_with_no_error() {
    let pats = lowered(concat!(
        // Spaces and tabs may come after the opening `"""`, and a blank line has no indentation.
        "    \"\"\" \t\n      - milk\n\n      - eggs\\t2 \n    \"\"\" => 1\n",
        "\t\t\"\"\"\n\t\ttabs\n\t\t\"\"\" => 2\n",
        "    \"\"\"\n    \"\"\" => 3\n",
        "    _ => 4\n",
    ));
    let text = |text: &str| Pat::Lit(Literal::String(text.to_owned()));
    assert_eq!(
        pats,
        [
            text("  - milk\n\n  - eggs\t2 "),
            text("tabs"),
            text(""),
            Pat::Wildcard,
        ]
    );
}
