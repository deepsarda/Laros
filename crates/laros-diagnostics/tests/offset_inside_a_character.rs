//! An offset inside a character's bytes, which no anchor should ever give: a debug build stops
//! on it, so the anchor that gave it is found, and a release build counts it as that
//! character's start, so one bad range can't stop a whole list from printing. Each build runs
//! its own half of this file; `cargo test --release -p laros-diagnostics` runs the second.

use laros_base::TextSize;
use laros_diagnostics::LineMap;

/// A `₹` (three bytes), an emoji (four bytes, two UTF-16 units) and an `é` (two), on two lines.
const TEXT: &str = "a₹😀b\né₹c";

/// Every byte offset of `text` inside a character, with the offset that character starts at.
fn offsets_inside_characters(text: &str) -> Vec<(TextSize, TextSize)> {
    text.char_indices()
        .flat_map(|(start, c)| {
            (start + 1..start + c.len_utf8()).map(move |inside| {
                let size = |at: usize| TextSize::try_from(at).unwrap();
                (size(inside), size(start))
            })
        })
        .collect()
}

#[test]
fn the_sample_text_has_an_offset_inside_each_width_of_character() {
    let inside: Vec<(u32, u32)> = offsets_inside_characters(TEXT)
        .into_iter()
        .map(|(inside, start)| (inside.into(), start.into()))
        .collect();
    assert_eq!(
        inside,
        [
            (2, 1),
            (3, 1),
            (5, 4),
            (6, 4),
            (7, 4),
            (11, 10),
            (13, 12),
            (14, 12)
        ]
    );
}

#[cfg(debug_assertions)]
#[test]
fn a_debug_build_stops_on_an_offset_inside_a_character() {
    let map = LineMap::new(TEXT);
    for (inside, _) in offsets_inside_characters(TEXT) {
        let stops = [
            std::panic::catch_unwind(|| {
                let _ = map.to_code_point_1based(inside);
            }),
            std::panic::catch_unwind(|| {
                let _ = map.to_lsp_position(inside);
            }),
        ];
        for stopped in stops {
            assert_eq!(
                stopped
                    .expect_err("it stops")
                    .downcast_ref::<String>()
                    .map(String::as_str),
                Some(format!("offset {inside:?} is inside a character").as_str())
            );
        }
    }
}

#[cfg(not(debug_assertions))]
mod a_release_build {
    use laros_diagnostics::LspPosition;

    use super::*;

    #[test]
    fn counts_an_offset_inside_a_character_as_its_start() {
        let map = LineMap::new(TEXT);
        for (inside, start) in offsets_inside_characters(TEXT) {
            assert_eq!(
                map.to_code_point_1based(inside),
                map.to_code_point_1based(start),
                "{inside:?}"
            );
            assert_eq!(
                map.to_lsp_position(inside),
                map.to_lsp_position(start),
                "{inside:?}"
            );
        }
        // The places themselves: inside `₹`, inside the emoji, and inside line 2's `₹`.
        let place = |at: u32| {
            let LspPosition { line, character } = map.to_lsp_position(at.into());
            (map.to_code_point_1based(at.into()), (line, character))
        };
        assert_eq!(place(3), ((1, 2), (0, 1)));
        assert_eq!(place(6), ((1, 3), (0, 2)));
        assert_eq!(place(13), ((2, 2), (1, 1)));
    }

    /// A byte-order mark is three bytes and no column: an offset inside it is column 1, and one
    /// inside the first character after it is column 1 too.
    #[test]
    fn counts_an_offset_inside_a_byte_order_mark_as_the_first_column() {
        let map = LineMap::new("\u{feff}é");
        for inside in [1, 2, 4] {
            assert_eq!(map.to_code_point_1based(inside.into()), (1, 1), "{inside}");
            assert_eq!(
                map.to_lsp_position(inside.into()),
                LspPosition {
                    line: 0,
                    character: 0
                },
                "{inside}"
            );
        }
    }
}
