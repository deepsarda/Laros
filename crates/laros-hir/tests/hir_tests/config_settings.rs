//! "A `config`'s values are code too, and each is kept with its setting, so `config_setting`
//! finds one by its name without going back to the source. A setting whose value is missing
//! keeps an `Expr::Missing`, never the next setting's value" (Compiler → 10. The front end →
//! Bodies).

use std::ops::Range;

use laros_diagnostics::Code;
use laros_hir::{Body, BodyOwner, Expr, Literal, NumberBits, Stmt, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::same_lines::assert_same_lines;
use crate::{fp, shown_errors, syntax_range, unmarked};

/// The block body of the config `src`, and the syntax errors that people see, by code and place.
fn block_of(src: &str) -> (Body, Vec<(Code, Range<usize>)>) {
    let path = fp("app.config.lr");
    let parsed = parse_file(&path, src);
    let errors = shown_errors(&parsed)
        .iter()
        .map(|e| (e.code(), syntax_range(e).into()))
        .collect();
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let decl = map
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (block, _) = lower_body_alone(&BodyOwner::cast(decl).expect("a declaration"));
    (block, errors)
}

/// Every setting whole: one with a value, a block of them, one in a block of a block, a key
/// written as a string, an empty block, and an `env` entry with a default beside one with none.
#[test]
fn each_value_is_kept_in_its_setting_and_each_default_in_its_entry() {
    let (block, errors) = block_of(concat!(
        "config {\n",
        "  target: Static\n",
        "  offline { enabled: true, fallback: \"/offline\" }\n",
        "  images { sizes { small: 1; \"large one\": 2 } }\n",
        "  redirects { }\n",
        "  env { string a; string b = \"x\" }\n",
        "  port: 3\n",
        "}\n",
    ));
    assert_eq!(errors, []);
    assert_same_lines!(
        block.dump(),
        concat!(
            "root: b0\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0), Idx(3), Idx(7), Idx(8), Idx(9), Idx(10)], role: Unused }\n",
            "stmts:\n",
            "  s0: Setting { key: Name(Name(\"target\")), value: Some(Idx(0)), nested: [] }\n",
            "  s1: Setting { key: Name(Name(\"enabled\")), value: Some(Idx(1)), nested: [] }\n",
            "  s2: Setting { key: Name(Name(\"fallback\")), value: Some(Idx(2)), nested: [] }\n",
            "  s3: Setting { key: Name(Name(\"offline\")), value: None, nested: [Idx(1), Idx(2)] }\n",
            "  s4: Setting { key: Name(Name(\"small\")), value: Some(Idx(3)), nested: [] }\n",
            "  s5: Setting { key: Text(\"large one\"), value: Some(Idx(4)), nested: [] }\n",
            "  s6: Setting { key: Name(Name(\"sizes\")), value: None, nested: [Idx(4), Idx(5)] }\n",
            "  s7: Setting { key: Name(Name(\"images\")), value: None, nested: [Idx(6)] }\n",
            "  s8: Setting { key: Name(Name(\"redirects\")), value: None, nested: [] }\n",
            "  s9: EnvDefault { name: Name(\"b\"), value: Idx(5) }\n",
            "  s10: Setting { key: Name(Name(\"port\")), value: Some(Idx(6)), nested: [] }\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"Static\")] })\n",
            "  e1: Lit(Bool(true))\n",
            "  e2: Lit(String(\"/offline\"))\n",
            "  e3: Lit(Number(1))\n",
            "  e4: Lit(Number(2))\n",
            "  e5: Lit(String(\"x\"))\n",
            "  e6: Lit(Number(3))\n",
        )
    );
}

/// The value that broke off is the setting's own, and the settings after it keep theirs.
#[test]
fn a_missing_value_is_its_own_settings() {
    let (src, places) = unmarked(concat!(
        "config {\n",
        "  publicUrl:«»\n",
        "  target: Static\n",
        "  images { small:«»; large: 2 }\n",
        "  env { string a =«»; string b = \"x\" }\n",
        "}\n",
    ));
    let (block, errors) = block_of(&src);
    let missing: Vec<_> = places.into_iter().map(|at| (Code::S065, at)).collect();
    assert_eq!(errors, missing);
    assert_same_lines!(
        block.dump(),
        concat!(
            "root: b0\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0), Idx(1), Idx(4), Idx(5), Idx(6)], role: Unused }\n",
            "stmts:\n",
            "  s0: Setting { key: Name(Name(\"publicUrl\")), value: Some(Idx(0)), nested: [] }\n",
            "  s1: Setting { key: Name(Name(\"target\")), value: Some(Idx(1)), nested: [] }\n",
            "  s2: Setting { key: Name(Name(\"small\")), value: Some(Idx(2)), nested: [] }\n",
            "  s3: Setting { key: Name(Name(\"large\")), value: Some(Idx(3)), nested: [] }\n",
            "  s4: Setting { key: Name(Name(\"images\")), value: None, nested: [Idx(2), Idx(3)] }\n",
            "  s5: EnvDefault { name: Name(\"a\"), value: Idx(4) }\n",
            "  s6: EnvDefault { name: Name(\"b\"), value: Idx(5) }\n",
            "exprs:\n",
            "  e0: Missing\n",
            "  e1: Path(Path { segments: [Name(\"Static\")] })\n",
            "  e2: Missing\n",
            "  e3: Lit(Number(2))\n",
            "  e4: Missing\n",
            "  e5: Lit(String(\"x\"))\n",
        )
    );
}

/// The value of the setting that `path` names in `block`: its expression, or none for a block.
fn value_of<'a>(block: &'a Body, path: &[&str]) -> Option<Option<&'a Expr>> {
    let setting = block.setting(path)?;
    let Stmt::Setting { value, .. } = &block.stmts[setting] else {
        panic!("{path:?} is no setting: {}", block.dump());
    };
    Some(value.map(|value| &block.exprs[value]))
}

/// Names are found where they're nested, and nowhere else: `keptPages` alone is no setting.
#[test]
fn a_setting_is_found_by_its_name_inside_the_ones_around_it() {
    let (block, errors) = block_of(concat!(
        "config {\n",
        "  navigation { keptPages: 5 }\n",
        "  redirects { \"/a b\": \"/c\"; navigation: \"/d\" }\n",
        "  port: 3\n",
        "  env { string origin = \"x\" }\n",
        "}\n",
    ));
    assert_eq!(errors, []);
    let number = |n: f64| Expr::Lit(Literal::Number(NumberBits::from_f64(n)));
    let text = |t: &str| Expr::Lit(Literal::String(String::from(t)));
    let (five, three) = (number(5.0), number(3.0));
    let (c, d) = (text("/c"), text("/d"));
    for (path, value) in [
        (&["port"][..], Some(Some(&three))),
        (&["navigation"], Some(None)),
        (&["navigation", "keptPages"], Some(Some(&five))),
        (&["redirects", "/a b"], Some(Some(&c))),
        (&["redirects", "navigation"], Some(Some(&d))),
        // Not there, there only inside another one, inside one with no block, and no setting.
        (&["target"], None),
        (&["keptPages"], None),
        (&["port", "keptPages"], None),
        (&["navigation", "keptPages", "port"], None),
        (&["env"], None),
        (&["origin"], None),
        (&[], None),
    ] {
        assert_eq!(value_of(&block, path), value, "{path:?}");
    }
}
