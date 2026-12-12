use laros_base::{TextRange, TextSize};
use laros_diagnostics::Code;
use laros_syntax::{
    SyntaxError, SyntaxKind, parse_body_snippet, parse_file, parse_match_arms_snippet,
};
use laros_test_support::{assert_lossless_round_trip, assert_span_in_bounds};

use crate::{assert_no_inner_edge_trivia, check_snippet_parse};

#[test]
fn deep_nesting_limit_and_long_chains_never_overflow_stack() {
    // 1. 1,005 nested `(` hits MAX_NESTING_DEPTH with exactly one S019 and lossless tree.
    // Run inside `stacker::grow` so even Windows debug builds' small default stack handles
    // rowan's recursive GreenNode drop on deeply nested trees cleanly.
    laros_base::grow(4 * 1024 * 1024, || {
        let depth = 1_005usize;
        let mut nested = String::with_capacity(depth * 2 + 16);
        nested.push_str("number x = ");
        for _ in 0..depth {
            nested.push('(');
        }
        nested.push('1');
        for _ in 0..depth {
            nested.push(')');
        }
        nested.push('\n');

        let parse = parse_body_snippet(&nested);
        let root = parse.syntax();
        assert_lossless_round_trip(&nested, &root.text().to_string());
        assert_no_inner_edge_trivia(&root);
        let s019s: Vec<&SyntaxError> = parse
            .errors()
            .iter()
            .inspect(|e| {
                assert_span_in_bounds(
                    &nested,
                    usize::from(e.range.start()),
                    usize::from(e.range.end()),
                );
            })
            .filter(|e| e.code == Code::S019)
            .collect();
        assert_eq!(
            s019s.len(),
            1,
            "expected exactly one S019 nesting limit error, got {:?}",
            parse.errors()
        );
        assert_eq!(
            parse.errors().len(),
            1,
            "expected zero cascading errors alongside S019, got {:?}",
            parse.errors()
        );

        // 2. Deep generic type-arg lookahead `Box<Box<...number...>> x = null` never overflows stack.
        let mut deep_type = String::new();
        for _ in 0..300 {
            deep_type.push_str("Box<");
        }
        deep_type.push_str("number");
        for _ in 0..300 {
            deep_type.push('>');
        }
        deep_type.push_str(" x = null\n");
        let deep_type_parse = parse_body_snippet(&deep_type);
        assert_lossless_round_trip(&deep_type, &deep_type_parse.syntax().text().to_string());
        assert_no_inner_edge_trivia(&deep_type_parse.syntax());
        assert_eq!(deep_type_parse.errors(), &[]);

        // 3. 5,000-term sum has nesting depth 0 -> parses cleanly with 0 errors and lossless round-trip!
        let mut long_sum = String::from("number s = 1");
        for _ in 0..5_000 {
            long_sum.push_str(" + 1");
        }
        long_sum.push('\n');
        let sum_parse = parse_body_snippet(&long_sum);
        assert_eq!(sum_parse.errors(), &[]);
        assert_lossless_round_trip(&long_sum, &sum_parse.syntax().text().to_string());
        assert_no_inner_edge_trivia(&sum_parse.syntax());

        // 4. 2,000 chained unary `!` operators parse iteratively with 0 errors.
        let mut long_unary = String::from("boolean b = ");
        for _ in 0..2_000 {
            long_unary.push('!');
        }
        long_unary.push_str("true\n");
        let unary_parse = parse_body_snippet(&long_unary);
        assert_eq!(unary_parse.errors(), &[]);
        assert_lossless_round_trip(&long_unary, &unary_parse.syntax().text().to_string());
        assert_no_inner_edge_trivia(&unary_parse.syntax());
    });
}

#[test]
fn regression_former_infinite_loops_always_terminate_losslessly() {
    // Every one of these inputs previously risked stalling a `while !at_eof()` loop.
    let file_cases = [
        "record Foo { + }\n",
        "config { env { + } }\n",
        "tokens { + }\n",
        "tokens { color { + } }\n",
        "page P() { head { + } }\n",
        "function void f() { x = User { + } }\n",
    ];
    for src in file_cases {
        let plus_pos = src.find('+').expect("test case contains `+`");
        let expected_range = TextRange::new(
            TextSize::try_from(plus_pos).unwrap(),
            TextSize::try_from(plus_pos + 1).unwrap(),
        );
        let parse = parse_file(src);
        let root = parse.syntax();
        let diags = check_snippet_parse(parse, src);
        let code_and_range: Vec<(Code, TextRange)> =
            diags.iter().map(|(c, r, _)| (*c, *r)).collect();
        assert_eq!(
            code_and_range,
            vec![(Code::S020, expected_range)],
            "unexpected diagnostics for `{src:?}`: {diags:?}"
        );
        assert!(
            root.descendants().any(|n| n.kind() == SyntaxKind::ERROR),
            "expected ERROR node wrapping unexpected token in `{src:?}`"
        );
    }

    // Snippet entry: stray `}` in match arms must terminate and produce an ERROR node + S020.
    let arms_src = "}";
    let arms_parse = parse_match_arms_snippet(arms_src);
    let arms_root = arms_parse.syntax();
    let arms_diags = check_snippet_parse(arms_parse, arms_src);
    assert_eq!(
        arms_diags
            .iter()
            .map(|(c, r, _)| (*c, *r))
            .collect::<Vec<_>>(),
        vec![(Code::S020, TextRange::new(0.into(), 1.into()))]
    );
    assert!(
        arms_root
            .descendants()
            .any(|n| n.kind() == SyntaxKind::ERROR)
    );
}

#[test]
fn unclosed_string_tag_and_brace_at_eof() {
    let unclosed_str = "string s = \"abc";
    let str_diags = check_snippet_parse(parse_file(unclosed_str), unclosed_str);
    assert_eq!(
        str_diags
            .iter()
            .map(|(c, r, _)| (*c, *r))
            .collect::<Vec<_>>(),
        vec![(Code::S007, TextRange::new(11.into(), 12.into()))]
    );

    let unclosed_tag = "component C() {\n  <div>hi\n}\n";
    let tag_diags = check_snippet_parse(parse_file(unclosed_tag), unclosed_tag);
    assert_eq!(
        tag_diags.iter().map(|(c, _, _)| *c).collect::<Vec<_>>(),
        vec![Code::S021]
    );

    // Per `codes.list`, S021 is "unclosed delimiter, block, or element tag".
    let unclosed_brace = "function void f() {\n  return\n";
    let brace_diags = check_snippet_parse(parse_file(unclosed_brace), unclosed_brace);
    assert_eq!(
        brace_diags
            .iter()
            .map(|(c, r, _)| (*c, *r))
            .collect::<Vec<_>>(),
        vec![(Code::S021, TextRange::new(18.into(), 19.into()))]
    );
}
