use laros_diagnostics::Code;
use laros_syntax::{
    SyntaxKind, parse_body_snippet, parse_config_snippet, parse_content_snippet, parse_file,
};

use crate::check_snippet_parse;

#[test]
fn regression_edge_files_bom_crlf_unclosed_validation_and_snippets() {
    // 1. Empty file, BOM-only, and BOM + CRLF file parse with 0 errors.
    for clean in [
        "",
        "\u{feff}",
        "\u{feff}function void f() {\r\n  return\r\n}\r\n",
    ] {
        let diags = check_snippet_parse(parse_file(clean), clean);
        assert_eq!(diags, vec![], "unexpected diagnostics for `{clean:?}`");
    }

    // 2. S018 in all 4 mixing directions (`??` with `||` and `&&`).
    let mix = "a = x ?? y || z\nb = x || y ?? z\nc = x ?? y && z\nd = x && y ?? z\n";
    let mix_diags = check_snippet_parse(parse_body_snippet(mix), mix);
    assert_eq!(
        mix_diags.iter().map(|(c, _, _)| *c).collect::<Vec<_>>(),
        vec![Code::S018, Code::S018, Code::S018, Code::S018]
    );

    // 3. S024 (bare text in UI body), S026 (stray @else), S029 (duplicate head), S032 (missing init vs url mut).
    let ui_errs = concat!(
        "page P() {\n",
        "  head { title: \"A\" }\n",
        "  head { title: \"B\" }\n",
        "  url mut string q\n",
        "  mut number missing\n",
        "  Hello there\n",
        "  <div>@else { <p>x</p> }</div>\n",
        "}\n",
    );
    let ui_diags = check_snippet_parse(parse_file(ui_errs), ui_errs);
    assert_eq!(
        ui_diags.iter().map(|(c, _, _)| *c).collect::<Vec<_>>(),
        vec![Code::S032, Code::S024, Code::S026, Code::S029]
    );

    // 4. Snippet entries: `parse_content_snippet` & `parse_config_snippet`.
    let content = "<p>Hello @{name}</p>";
    let c_parse = parse_content_snippet(content);
    let c_root = c_parse.syntax();
    assert_eq!(c_root.kind(), SyntaxKind::SOURCE_FILE);
    assert!(
        c_root
            .descendants()
            .any(|n| n.kind() == SyntaxKind::ELEMENT)
    );
    assert_eq!(check_snippet_parse(c_parse, content), vec![]);

    let cfg = "target: Node()\nenv { public string appUrl = \"http://localhost:3000\" }\n";
    let cfg_parse = parse_config_snippet(cfg);
    let cfg_root = cfg_parse.syntax();
    assert_eq!(cfg_root.kind(), SyntaxKind::SOURCE_FILE);
    assert!(
        cfg_root
            .descendants()
            .any(|n| n.kind() == SyntaxKind::ENV_BLOCK)
    );
    assert_eq!(check_snippet_parse(cfg_parse, cfg), vec![]);
}
