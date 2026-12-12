use laros_base::TextRange;
use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, ast, ast::AstNode, parse_body_snippet, parse_file};

use crate::check_snippet_parse;

#[test]
fn regression_contextual_keywords_newlines_generic_records_and_refused_ops() {
    // 1. Contextual keywords used as ordinary variable names / shorthand / calls,
    //    newline separation between `Done` and next stmt/tag, generic/qualified record literals,
    //    escaped quote inside map key in lambda, and multi-param FunctionType AST `.return_type()`.
    let clean_src = concat!(
        "function void f() {\n",
        "  ((string, number) => boolean)? cb = null\n",
        "  number a = source + 1\n",
        "  derived += 1\n",
        "  boolean b = ref == null\n",
        "  mount()\n",
        "  assert()\n",
        "  if (b) { provide }\n",
        "  Box<number> c = Box<number> { value: 1 }\n",
        "  ns.Box<number> d = ns.Box<number> { value: 2 }\n",
        "  fn1 = () => { \"a\\\"b\": 1 }\n",
        "  Done\n",
        "  bar()\n",
        "  Done\n",
        "  <p>hi</p>\n",
        "}\n",
    );
    let parse = parse_file(clean_src);
    let root = parse.syntax();
    let diags = check_snippet_parse(parse, clean_src);
    assert_eq!(diags, vec![], "unexpected diagnostics:\n{root}");

    // Verify FunctionType::return_type() picks the trailing return type (`boolean`), not the 2nd param (`number`)!
    let fn_ty = root
        .descendants()
        .find_map(ast::FunctionType::cast)
        .expect("FunctionType node");
    let ret = fn_ty.return_type().expect("return_type");
    assert_eq!(ret.syntax().text().to_string(), "boolean");
    assert_eq!(fn_ty.types().count(), 3);

    // Verify `{ provide }` in a block parses `provide` as a normal `PATH_EXPR`, not `PROVIDE_STMT`.
    assert!(
        !root
            .descendants()
            .any(|n| n.kind() == SyntaxKind::PROVIDE_STMT),
        "bare `provide` in `{{ provide }}` must not parse as PROVIDE_STMT"
    );
    assert!(
        root.descendants()
            .any(|n| n.kind() == SyntaxKind::PATH_EXPR && n.text() == "provide"),
        "expected `provide` to parse as PATH_EXPR"
    );

    // Verify generic and qualified record literals both parsed as RECORD_EXPR.
    let record_exprs: Vec<String> = root
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::RECORD_EXPR)
        .map(|n| n.text().to_string())
        .collect();
    assert_eq!(
        record_exprs,
        vec![
            String::from("Box<number> { value: 1 }"),
            String::from("ns.Box<number> { value: 2 }"),
        ]
    );

    // Verify `() => { "a\"b": 1 }` parsed the lambda body as MAP_EXPR.
    let map_exprs: Vec<String> = root
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::MAP_EXPR)
        .map(|n| n.text().to_string())
        .collect();
    assert_eq!(map_exprs, vec![String::from("{ \"a\\\"b\": 1 }")]);

    // 2. `@{ x }` in code mode emits ONLY S023 with ZERO cascading S031!
    let at_code = "number x = @{ 1 }\n";
    let at_diags = check_snippet_parse(parse_body_snippet(at_code), at_code);
    assert_eq!(
        at_diags
            .iter()
            .map(|(c, r, _)| (*c, *r))
            .collect::<Vec<_>>(),
        vec![(Code::S023, TextRange::new(11.into(), 13.into()))]
    );

    // 3. Refused bitwise/shift/prefix inc-dec operators parse cleanly with exact S014 diagnostics.
    let refused = "x = a << b\ny = a >> b\nz = a >>> b\nw = a * b | c\nu = ++x\nv = --y\n";
    let refused_diags = check_snippet_parse(parse_body_snippet(refused), refused);
    let refused_slices: Vec<(Code, &str)> = refused_diags
        .iter()
        .map(|(c, r, _)| (*c, &refused[usize::from(r.start())..usize::from(r.end())]))
        .collect();
    assert_eq!(
        refused_slices,
        vec![
            (Code::S014, "<<"),
            (Code::S014, ">>"),
            (Code::S014, ">>>"),
            (Code::S014, "|"),
            (Code::S014, "++"),
            (Code::S014, "--"),
        ]
    );
}
