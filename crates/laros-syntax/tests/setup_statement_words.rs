//! A file's top level takes setup statements (`SetupStatement = Target ( Call | "=" Expression
//! )`, Language specification → Modules → Imports), and a target starts with a name. The words that start a
//! top-level declaration are keywords only there, before the declaration's name (Lexical structure → Keywords → Contextual keywords,
//! "Anywhere else, they're ordinary names"), so `page.title = "x"` or `store.reset()` is a
//! setup statement with no error. Each tree is asserted whole.

use laros_base::FilePath;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, parse_file, validate};
use laros_test_support::format_compiler_snapshot;

/// Parses `src` as a file, asserts it has no error and that each line is one setup statement,
/// and returns its snapshot.
fn setup_statements_only(src: &str) -> String {
    let file = FilePath::new("lib/setup.lr").unwrap();
    let parse = parse_file(&file, src);
    let root = parse.syntax();
    assert_eq!(parse.errors(), &[]);
    assert_eq!(validate(&file, &root), vec![]);
    assert_eq!(root.text(), src);
    let statements: Vec<String> = root
        .children()
        .map(|node: SyntaxNode| {
            assert_eq!(node.kind(), SyntaxKind::SETUP_STMT, "{node}");
            node.text().to_string()
        })
        .collect();
    assert_eq!(statements, src.lines().collect::<Vec<_>>());
    let between: Vec<SyntaxKind> = root
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .map(|t| t.kind())
        .collect();
    assert_eq!(between, vec![SyntaxKind::NEWLINE; statements.len()]);
    format_compiler_snapshot::<&str>(src, &parse.dump_tree(), &[])
}

#[test]
fn a_target_that_starts_with_page_is_a_setup_statement() {
    let src = concat!(
        "page.title = \"x\"\n",
        "page.meta(a)\n",
        "page[\"x\"] = 1\n",
        "page(a)\n",
    );
    insta::assert_snapshot!("page_setup_statements", setup_statements_only(src));
}

#[test]
fn every_declaration_word_starts_a_setup_statements_target() {
    let src = concat!(
        "component.x = 1\n",
        "layout.y()\n",
        "store.reset()\n",
        "store(a)\n",
        "record.z = 1\n",
        "union.w()\n",
        "impl.v = 1\n",
        "interface.u()\n",
        "newtype.t = 1\n",
        "test.only = true\n",
        "collection.load()\n",
        "metric.inc()\n",
        "tag.add(a)\n",
        "config.debug = false\n",
        "cookie.secure = true\n",
        "session.maxAge = 1\n",
        "theme.dark = true\n",
        "tokens.x = 1\n",
        "messages.load()\n",
    );
    insta::assert_snapshot!(
        "declaration_word_setup_statements",
        setup_statements_only(src)
    );
}

#[test]
fn every_other_contextual_word_starts_a_setup_statements_target() {
    let src = concat!(
        "type.x = 1\n",
        "env.x = 1\n",
        "head.x = 1\n",
        "style.x = 1\n",
        "mount.x()\n",
        "ref.x = 1\n",
        "effect.x()\n",
        "derived.x = 1\n",
        "source.x = 1\n",
        "url.x = 1\n",
        "local.x = 1\n",
    );
    insta::assert_snapshot!(
        "contextual_word_setup_statements",
        setup_statements_only(src)
    );
}
