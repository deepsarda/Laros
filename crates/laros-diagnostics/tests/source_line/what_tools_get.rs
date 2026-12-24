//! "The editor and `--json` get the range, as before. They show the source themselves"
//! (`docs/errors.md`, What an error looks like).

use laros_diagnostics::{LineMap, LspPosition, LspRange, PlacedDiagnostic, render_json};

use crate::Mistake;

/// A tab, a wide letter, an emoji, a control character and a mistake over two lines: what the
/// terminal does with each isn't in the JSON, whose columns count characters.
const MARKED: &str = "\u{feff}a\r\n\t字😀\u{1b} «elif (\r\n\ttotal» > 100) {\r\n";

#[test]
fn json_holds_the_range_and_not_the_source_line() {
    let placed = Mistake::read(MARKED).unwrap().placed();
    let expected = serde_json::json!({
        "diagnostics": [{
            "severity": "error",
            "code": "S159",
            "lint": null,
            "message": "Laros has no `elif`",
            "fix": "Write `else if`.",
            "file": "routes/cart/page.lr",
            "line": 2,
            "column": 6,
            "endLine": 3,
            "endColumn": 7,
            "chain": [],
            "more": 0,
        }]
    });
    let without_its_line = PlacedDiagnostic {
        source_line: None,
        ..placed.clone()
    };
    for diagnostic in [placed, without_its_line] {
        let json = render_json(&[diagnostic]);
        let read: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(read, expected);
    }
}

/// The editor counts UTF-16 units, from 0: the emoji is two of them.
#[test]
fn the_editor_gets_the_whole_range_in_its_own_units() {
    let Mistake { text, range } = Mistake::read(MARKED).unwrap();
    let position = |line, character| LspPosition { line, character };
    assert_eq!(
        LineMap::new(text).to_lsp_range(range),
        LspRange {
            start: position(1, 6),
            end: position(2, 6),
        }
    );
}
