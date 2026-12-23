//! `StyleCss`: comment stripping, the byte-exact segment map back to the `.lr` file, the
//! lexer's error ranges, and the `)` the CSS parser's copy gets after each unclosed `url(`.

use laros_base::{TextRange, TextSize};
use laros_hir::{PatchedStyleCss, Segment, SegmentMap, StyleCss};
use laros_syntax::{SyntaxKind, ast, ast::AstNode, parse_file};

use crate::fp;

fn ts(n: usize) -> TextSize {
    TextSize::try_from(n).unwrap()
}

fn range(start: usize, end: usize) -> TextRange {
    TextRange::new(ts(start), ts(end))
}

/// The one `style` block of `src`, through the typed AST entry point, checked against the
/// untyped one.
fn extract(src: &str) -> StyleCss {
    let parse = parse_file(&fp("lib/style.lr"), src);
    let node = parse
        .syntax()
        .descendants()
        .find(|n| n.kind() == SyntaxKind::STYLE_BLOCK)
        .expect("style block");
    let block = ast::StyleBlock::cast(node.clone()).expect("typed style block");
    let typed = StyleCss::from_style_block(&block);
    assert_eq!(StyleCss::try_from_node(&node), Some(typed.clone()));
    typed
}

/// The copied runs `file_runs` (ranges of `src`), laid end to end: the expected CSS and
/// segments.
fn copied(src: &str, file_runs: &[(usize, usize)]) -> (String, Vec<Segment>) {
    let mut css = String::new();
    let mut segments = Vec::new();
    for &(start, end) in file_runs {
        segments.push(Segment {
            output: TextRange::at(ts(css.len()), ts(end - start)),
            file: range(start, end),
        });
        css.push_str(&src[start..end]);
    }
    (css, segments)
}

/// Asserts every copied segment's output text equals its file text, byte for byte, and
/// every inserted one is a lone `)` with an empty file range.
fn assert_segments_match(src: &str, css: &str, map: &SegmentMap) {
    let mut next = ts(0);
    for seg in map.segments() {
        assert_eq!(seg.output.start(), next, "segments must lie end to end");
        next = seg.output.end();
        if seg.is_inserted() {
            assert_eq!(&css[seg.output], ")");
        } else {
            assert_eq!(&css[seg.output], &src[seg.file]);
        }
    }
    assert_eq!(next, ts(css.len()), "segments must cover the whole text");
}

#[test]
fn comments_are_taken_out_and_each_run_maps_back_byte_for_byte() {
    let src = concat!(
        "component Hero() {\n",
        "  <div class=\"hero\"></div>\n",
        "  style {\n",
        "    <!-- lead comment -->\n",
        "    .hero { background: url(bg.png;\n",
        "    }\n",
        "    <!-- mid comment -->\n",
        "    .logo { color: red; }\n",
        "  }\n",
        "}\n",
    );
    let open = src.find("style {").unwrap() + "style {".len();
    let c1 = src.find("<!-- lead comment -->").unwrap();
    let c2 = src.find("<!-- mid comment -->").unwrap();
    let close = src.rfind("  }\n}").unwrap() + 2;
    let (css, segments) = copied(
        src,
        &[
            (open, c1),
            (c1 + "<!-- lead comment -->".len(), c2),
            (c2 + "<!-- mid comment -->".len(), close),
        ],
    );
    let url = src.find("url(bg.png;").unwrap();
    let url_css = css.find("url(bg.png;").unwrap();
    let url_css_end = url_css + "url(bg.png;".len();

    let sc = extract(src);
    assert_eq!(
        sc,
        StyleCss {
            css: css.clone(),
            map: sc.map.clone(),
            lexer_error_ranges: vec![range(url_css, url_css_end)],
            unclosed_url_ends: vec![ts(url_css_end)],
        }
    );
    assert_eq!(sc.map.segments(), segments.as_slice());
    assert_segments_match(src, &sc.css, &sc.map);

    // `.logo` maps to its own bytes in the file.
    let logo_css = sc.css.find(".logo").unwrap();
    let logo = src.find(".logo").unwrap();
    assert_eq!(
        sc.map.map_range(range(logo_css, logo_css + 5)),
        Some(range(logo, logo + 5))
    );
    // The lexer's error range maps to the broken url itself.
    assert_eq!(
        sc.map.map_range(sc.lexer_error_ranges[0]),
        Some(range(url, url + "url(bg.png;".len()))
    );

    // The CSS parser's copy gets one `)` after `url(bg.png;`, mapped to the empty range at
    // the line's end; every other byte is copied.
    let patched = sc.for_css_parser();
    let expected_patched = css.replacen("url(bg.png;", "url(bg.png;)", 1);
    assert_eq!(patched.css, expected_patched);
    let file_url_end = url + "url(bg.png;".len();
    // The middle run splits at the url's end, around the inserted `)`; later runs shift by 1.
    let (s1, s2) = (segments[1], segments[2]);
    let expected_patched_segments = [
        segments[0],
        Segment {
            output: range(s1.output.start().into(), url_css_end),
            file: range(s1.file.start().into(), file_url_end),
        },
        Segment {
            output: range(url_css_end, url_css_end + 1),
            file: range(file_url_end, file_url_end),
        },
        Segment {
            output: range(url_css_end + 1, usize::from(s1.output.end()) + 1),
            file: range(file_url_end, s1.file.end().into()),
        },
        Segment {
            output: TextRange::at(s2.output.start() + ts(1), s2.output.len()),
            file: s2.file,
        },
    ];
    assert_eq!(patched.map.segments(), expected_patched_segments.as_slice());
    assert_segments_match(src, &patched.css, &patched.map);
    assert_eq!(
        patched.map.map_range(range(url_css_end, url_css_end + 1)),
        Some(range(file_url_end, file_url_end))
    );
    let patched_logo = patched.css.find(".logo").unwrap();
    assert_eq!(
        patched.map.map_range(range(patched_logo, patched_logo + 5)),
        Some(range(logo, logo + 5))
    );
}

#[test]
fn a_range_ending_at_a_removed_comment_never_takes_the_comment_in() {
    let src = "component C() {\n  <div />\n  style {.a{}<!-- c -->.b{}}\n}\n";
    let a = src.find(".a{}").unwrap();
    let b = src.find(".b{}").unwrap();
    let sc = extract(src);
    assert_eq!(sc.css, ".a{}.b{}");
    assert_eq!(
        sc.map.segments(),
        &[
            Segment {
                output: range(0, 4),
                file: range(a, a + 4),
            },
            Segment {
                output: range(4, 8),
                file: range(b, b + 4),
            },
        ]
    );
    assert_eq!(sc.lexer_error_ranges, vec![]);
    assert_eq!(sc.unclosed_url_ends, vec![]);

    // A range ending at the seam stops before the comment; one starting there starts after.
    assert_eq!(sc.map.map_range(range(0, 4)), Some(range(a, a + 4)));
    assert_eq!(sc.map.map_range(range(4, 6)), Some(range(b, b + 2)));
    // Spanning the seam covers the comment, from `{}` to `.b`.
    assert_eq!(sc.map.map_range(range(2, 6)), Some(range(a + 2, b + 2)));
    // Empty ranges: start, inside a run, at the seam (the later run's start), and the end.
    assert_eq!(sc.map.map_range(range(0, 0)), Some(range(a, a)));
    assert_eq!(sc.map.map_range(range(2, 2)), Some(range(a + 2, a + 2)));
    assert_eq!(sc.map.map_range(range(4, 4)), Some(range(b, b)));
    assert_eq!(sc.map.map_range(range(8, 8)), Some(range(b + 4, b + 4)));
    assert_eq!(sc.map.map_offset(ts(4)), Some(ts(b)));
    assert_eq!(sc.map.map_offset(ts(8)), Some(ts(b + 4)));
    // Past the end maps nowhere.
    assert_eq!(sc.map.map_offset(ts(9)), None);
    assert_eq!(sc.map.map_range(range(0, 9)), None);
    assert_eq!(sc.map.map_range(range(9, 10)), None);
    // Nothing to patch: the parser's copy is the same text and the same runs.
    let patched = sc.for_css_parser();
    assert_eq!(
        patched,
        PatchedStyleCss {
            css: sc.css.clone(),
            map: sc.map.clone(),
        }
    );
}

#[test]
fn crlf_offsets_map_exactly_and_a_closed_bad_url_gets_no_extra_paren() {
    let src = concat!(
        "component Banner() {\r\n",
        "  <div />\r\n",
        "  style {\r\n",
        "    <!-- note -->\r\n",
        "    .banner { background: url(a b); }\r\n",
        "  }\r\n",
        "}\r\n",
    );
    let open = src.find("style {").unwrap() + "style {".len();
    let c = src.find("<!-- note -->").unwrap();
    let close = src.rfind("  }\r\n}").unwrap() + 2;
    let (css, segments) = copied(src, &[(open, c), (c + "<!-- note -->".len(), close)]);
    assert_eq!(
        css,
        "\r\n    \r\n    .banner { background: url(a b); }\r\n  "
    );

    let sc = extract(src);
    assert_eq!(sc.css, css);
    assert_eq!(sc.map.segments(), segments.as_slice());
    let url_css = css.find("url(a b)").unwrap();
    // A closed url holding a space is a lexer error, but it is closed: no `)` is added.
    assert_eq!(
        sc.lexer_error_ranges,
        vec![range(url_css, url_css + "url(a b)".len())]
    );
    assert_eq!(sc.unclosed_url_ends, vec![]);
    let patched = sc.for_css_parser();
    assert_eq!(patched.css, css);
    assert_eq!(patched.map, sc.map);

    let url = src.find("url(a b)").unwrap();
    assert_eq!(
        sc.map.map_range(sc.lexer_error_ranges[0]),
        Some(range(url, url + "url(a b)".len()))
    );
}

#[test]
fn an_empty_style_block_has_no_text_and_no_runs() {
    let sc = extract("component Empty() {\n  <div />\n  style {}\n}\n");
    assert_eq!(
        sc,
        StyleCss {
            css: String::new(),
            map: SegmentMap::default(),
            lexer_error_ranges: vec![],
            unclosed_url_ends: vec![],
        }
    );
    assert_eq!(sc.map.map_offset(ts(0)), None);
    assert_eq!(sc.map.map_range(range(0, 0)), None);
    assert_eq!(
        sc.for_css_parser(),
        PatchedStyleCss {
            css: String::new(),
            map: SegmentMap::default(),
        }
    );
}

#[test]
fn each_unclosed_url_gets_its_own_paren_mapped_to_its_line_end() {
    let src = concat!(
        "component MultiUrl() {\n",
        "  <div />\n",
        "  style {\n",
        "    .a { background: url(one.png;\n",
        "    }\n",
        "    .b { background: url(two.png;\n",
        "    }\n",
        "    .c { color: blue; }\n",
        "  }\n",
        "}\n",
    );
    let sc = extract(src);
    let one = sc.css.find("url(one.png;").unwrap();
    let two = sc.css.find("url(two.png;").unwrap();
    let one_end = one + "url(one.png;".len();
    let two_end = two + "url(two.png;".len();
    assert_eq!(
        sc.lexer_error_ranges,
        vec![range(one, one_end), range(two, two_end)]
    );
    assert_eq!(sc.unclosed_url_ends, vec![ts(one_end), ts(two_end)]);

    let patched = sc.for_css_parser();
    assert_eq!(
        patched.css,
        concat!(
            "\n",
            "    .a { background: url(one.png;)\n",
            "    }\n",
            "    .b { background: url(two.png;)\n",
            "    }\n",
            "    .c { color: blue; }\n",
            "  ",
        )
    );
    assert_segments_match(src, &patched.css, &patched.map);
    let file_one_end = src.find("url(one.png;").unwrap() + "url(one.png;".len();
    let file_two_end = src.find("url(two.png;").unwrap() + "url(two.png;".len();
    let inserted: Vec<Segment> = patched
        .map
        .segments()
        .iter()
        .copied()
        .filter(Segment::is_inserted)
        .collect();
    assert_eq!(
        inserted,
        vec![
            Segment {
                output: range(one_end, one_end + 1),
                file: range(file_one_end, file_one_end),
            },
            Segment {
                output: range(two_end + 1, two_end + 2),
                file: range(file_two_end, file_two_end),
            },
        ]
    );
    // Five runs: copied, `)`, copied, `)`, copied.
    assert_eq!(patched.map.segments().len(), 5);
    let c_patched = patched.css.find(".c").unwrap();
    let c = src.find(".c").unwrap();
    assert_eq!(
        patched.map.map_range(range(c_patched, c_patched + 2)),
        Some(range(c, c + 2))
    );
}

#[test]
fn escaped_parens_and_spaces_inside_an_unquoted_url_are_not_errors() {
    let src = concat!(
        "component EscapedUrls() {\n",
        "  <div />\n",
        "  style {\n",
        "    .a { background: url(foo\\ bar.png); }\n",
        "    .b { background: url(a\\(b\\).png); }\n",
        "  }\n",
        "}\n",
    );
    assert_eq!(parse_file(&fp("lib/style.lr"), src).errors(), &[]);
    let sc = extract(src);
    assert_eq!(sc.lexer_error_ranges, vec![]);
    assert_eq!(sc.unclosed_url_ends, vec![]);
    for needle in ["url(foo\\ bar.png)", "url(a\\(b\\).png)"] {
        let css_at = sc.css.find(needle).unwrap();
        let file_at = src.find(needle).unwrap();
        assert_eq!(
            sc.map.map_range(range(css_at, css_at + needle.len())),
            Some(range(file_at, file_at + needle.len()))
        );
    }
}

#[test]
fn an_escaped_paren_at_a_line_end_leaves_the_url_unclosed_and_the_parser_copy_closes_it() {
    // `url(a\)` escapes its `)`, so the url reaches its line's end unclosed (Compiler → 10.
    // The front end → The lexers → Strings, and CSS, the url rows): one lexer error range, and
    // a `)` inserted after `\)` for the parser.
    let src = concat!(
        "component Esc() {\n",
        "  <div />\n",
        "  style {\n",
        "    .a { background: url(a\\)\n",
        "    }\n",
        "  }\n",
        "}\n",
    );
    let sc = extract(src);
    let url_css = sc.css.find("url(a\\)").unwrap();
    let url_css_end = url_css + "url(a\\)".len();
    assert_eq!(sc.lexer_error_ranges, vec![range(url_css, url_css_end)]);
    assert_eq!(sc.unclosed_url_ends, vec![ts(url_css_end)]);
    let patched = sc.for_css_parser();
    assert_eq!(patched.css, sc.css.replacen("url(a\\)", "url(a\\))", 1));
    let file_end = src.find("url(a\\)").unwrap() + "url(a\\)".len();
    assert_eq!(
        patched.map.map_range(range(url_css_end, url_css_end + 1)),
        Some(range(file_end, file_end))
    );
    assert_segments_match(src, &patched.css, &patched.map);
}
