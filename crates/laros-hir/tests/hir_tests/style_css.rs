//! Exhaustive tests for `StyleCss`: comment stripping, byte-exact offset mapping,
//! unclosed `url(` patching for Lightning CSS, adjacent comment boundaries, CRLF offsets,
//! and closed invalid-char `url(...)` error tracking.

use laros_base::{TextRange, TextSize};
use laros_hir::{NumberBits, OffsetSegment, StyleCss};
use laros_syntax::{SyntaxKind, parse_file};

fn extract_style_css(src: &str) -> StyleCss {
    let p = parse_file(src);
    let style_node = p
        .syntax()
        .descendants()
        .find(|n| n.kind() == SyntaxKind::STYLE_BLOCK)
        .expect("style block");
    StyleCss::from_style_block(&style_node)
}

#[test]
fn style_css_strips_comments_maps_offsets_and_closes_unclosed_url_for_lightning() {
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
    let sc = extract_style_css(src);

    let expected_css = concat!(
        "\n    \n",
        "    .hero { background: url(bg.png;\n",
        "    }\n",
        "    \n",
        "    .logo { color: red; }\n",
        "  ",
    );
    assert_eq!(sc.css, expected_css);

    let url_start = expected_css.find("url(bg.png;").expect("url start") as u32;
    let url_end = url_start + "url(bg.png;".len() as u32;
    assert_eq!(
        sc.lexer_error_ranges,
        vec![TextRange::new(
            TextSize::from(url_start),
            TextSize::from(url_end)
        )]
    );
    assert_eq!(sc.unclosed_url_ends, vec![url_end]);

    // Verify exact byte-offset mapping for `.logo` back into original `.lr` file.
    let logo_css_off = sc.css.find(".logo").expect(".logo in css") as u32;
    let logo_css_range = TextRange::new(
        TextSize::from(logo_css_off),
        TextSize::from(logo_css_off + 5),
    );
    let file_range = sc.map_range_to_file(logo_css_range).expect("mapped range");
    let expected_logo_file_off = src.find(".logo").expect(".logo in src") as u32;
    assert_eq!(
        file_range,
        TextRange::new(
            TextSize::from(expected_logo_file_off),
            TextSize::from(expected_logo_file_off + 5),
        )
    );
    assert_eq!(
        &src[usize::from(file_range.start())..usize::from(file_range.end())],
        ".logo"
    );

    // Verify `for_lightning_css()` patches ONLY the unclosed `url(` and maps every segment accurately.
    let (lightning_css, patched_segments) = sc.for_lightning_css();
    let expected_lightning_css = concat!(
        "\n    \n",
        "    .hero { background: url(bg.png;)\n",
        "    }\n",
        "    \n",
        "    .logo { color: red; }\n",
        "  ",
    );
    assert_eq!(lightning_css, expected_lightning_css);

    // Every patched segment (except the 0-len synthetic `)` anchor mapped to `file_end`)
    // must match the exact bytes in `src`.
    let synthetic_pos = expected_lightning_css.find(";)").expect(";)") as u32 + 1;
    let mut saw_synthetic = false;
    for seg in &patched_segments {
        if seg.css_offset == synthetic_pos && seg.len == 0 {
            let expected_url_file_end =
                (src.find("url(bg.png;").expect("url in src") + "url(bg.png;".len()) as u32;
            assert_eq!(seg.file_offset, expected_url_file_end);
            saw_synthetic = true;
        } else {
            let css_slice =
                &lightning_css[seg.css_offset as usize..(seg.css_offset + seg.len) as usize];
            let file_slice = &src[seg.file_offset as usize..(seg.file_offset + seg.len) as usize];
            assert_eq!(css_slice, file_slice, "segment mismatch: {seg:?}");
        }
    }
    assert!(saw_synthetic, "expected synthetic `)` segment");

    // Verify NumberBits canonicalizes -0.0 and +0.0 identically for deterministic Eq/Hash.
    assert_eq!(NumberBits::from_f64(-0.0), NumberBits::from_f64(0.0));
}

#[test]
fn style_css_adjacent_comment_boundary_does_not_swallow_comment() {
    let src = "component C() {\n  <div />\n  style {.a{}<!-- c -->.b{}}\n}\n";
    let sc = extract_style_css(src);
    assert_eq!(sc.css, ".a{}.b{}");
    assert_eq!(sc.lexer_error_ranges, vec![]);
    assert_eq!(sc.unclosed_url_ends, Vec::<u32>::new());

    let a_file_off = src.find(".a{}").unwrap() as u32;
    let b_file_off = src.find(".b{}").unwrap() as u32;
    assert_eq!(
        sc.segments,
        vec![
            OffsetSegment {
                css_offset: 0,
                file_offset: a_file_off,
                len: 4,
            },
            OffsetSegment {
                css_offset: 4,
                file_offset: b_file_off,
                len: 4,
            },
        ]
    );

    // Mapping `.b` (`css_range = 4..6`) must map strictly to `.b` in `src`, never including `<!-- c -->`.
    let b_range = sc
        .map_range_to_file(TextRange::new(TextSize::from(4), TextSize::from(6)))
        .expect("mapped .b range");
    assert_eq!(
        b_range,
        TextRange::new(TextSize::from(b_file_off), TextSize::from(b_file_off + 2))
    );
    assert_eq!(
        &src[usize::from(b_range.start())..usize::from(b_range.end())],
        ".b"
    );

    // Mapping `.a{}` (`css_range = 0..4`) must stop BEFORE `<!-- c -->`.
    let a_range = sc
        .map_range_to_file(TextRange::new(TextSize::from(0), TextSize::from(4)))
        .expect("mapped .a{} range");
    assert_eq!(
        a_range,
        TextRange::new(TextSize::from(a_file_off), TextSize::from(a_file_off + 4))
    );
    assert_eq!(
        &src[usize::from(a_range.start())..usize::from(a_range.end())],
        ".a{}"
    );
}

#[test]
fn style_css_maps_crlf_offsets_and_tracks_closed_invalid_char_url() {
    let src = concat!(
        "component Banner() {\r\n",
        "  <div />\r\n",
        "  style {\r\n",
        "    <!-- note -->\r\n",
        "    .banner { background: url(a b); }\r\n",
        "  }\r\n",
        "}\r\n",
    );
    let sc = extract_style_css(src);
    let expected_css = "\r\n    \r\n    .banner { background: url(a b); }\r\n  ";
    assert_eq!(sc.css, expected_css);

    // Closed `url(a b)` has invalid space inside unquoted url: recorded in `lexer_error_ranges`,
    // NOT in `unclosed_url_ends` (so `for_lightning_css()` does not append a bogus `)`).
    let url_css_start = expected_css.find("url(a b)").unwrap() as u32;
    let url_css_end = url_css_start + "url(a b)".len() as u32;
    assert_eq!(
        sc.lexer_error_ranges,
        vec![TextRange::new(
            TextSize::from(url_css_start),
            TextSize::from(url_css_end),
        )]
    );
    assert_eq!(sc.unclosed_url_ends, Vec::<u32>::new());
    let (lightning_css, _) = sc.for_lightning_css();
    assert_eq!(lightning_css, expected_css);

    // CRLF offset mapping back to `src` must slice exact `url(a b)` bytes.
    let mapped = sc
        .map_range_to_file(sc.lexer_error_ranges[0])
        .expect("mapped url range");
    let expected_file_start = src.find("url(a b)").unwrap() as u32;
    assert_eq!(
        mapped,
        TextRange::new(
            TextSize::from(expected_file_start),
            TextSize::from(expected_file_start + "url(a b)".len() as u32),
        )
    );
    assert_eq!(
        &src[usize::from(mapped.start())..usize::from(mapped.end())],
        "url(a b)"
    );
}
