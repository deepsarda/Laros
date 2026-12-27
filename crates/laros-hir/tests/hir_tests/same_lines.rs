//! `assert_eq!` for whole print-outs. Two of them that differ in one line are hard to compare, so a
//! failure shows the lines that differ and leaves out the others.

/// Asserts that two texts are the same, the one that was found first, as `assert_eq!` does. What's
/// behind them says which case it is.
macro_rules! assert_same_lines {
    ($found:expr, $expected:expr $(,)?) => {
        $crate::same_lines::assert_same(&$found, &$expected, "")
    };
    ($found:expr, $expected:expr, $($case:tt)+) => {
        $crate::same_lines::assert_same(&$found, &$expected, &format!($($case)+))
    };
}
pub(crate) use assert_same_lines;

#[track_caller]
pub(crate) fn assert_same(found: &str, expected: &str, case: &str) {
    assert!(
        found == expected,
        "the lines that differ, - expected and + found: {case}\n{}",
        differing(found, expected)
    );
}

/// The lines that only one of the texts has, each with its number there. A text that ends in a line
/// break has an empty line behind it, so a missing last break shows too.
fn differing(found: &str, expected: &str) -> String {
    let found: Vec<&str> = found.split('\n').collect();
    let expected: Vec<&str> = expected.split('\n').collect();
    // How many lines what's left has in common, from line `f` and line `e` on.
    let mut common = vec![vec![0; expected.len() + 1]; found.len() + 1];
    for f in (0..found.len()).rev() {
        for e in (0..expected.len()).rev() {
            common[f][e] = if found[f] == expected[e] {
                common[f + 1][e + 1] + 1
            } else {
                common[f + 1][e].max(common[f][e + 1])
            };
        }
    }
    let (mut f, mut e) = (0, 0);
    let mut lines = String::new();
    while f < found.len() || e < expected.len() {
        if found.get(f) == expected.get(e) {
            f += 1;
            e += 1;
        } else if e < expected.len() && (f == found.len() || common[f][e + 1] >= common[f + 1][e]) {
            lines += &format!("- {}: {}\n", e + 1, expected[e]);
            e += 1;
        } else {
            lines += &format!("+ {}: {}\n", f + 1, found[f]);
            f += 1;
        }
    }
    lines
}

#[test]
fn a_failure_shows_the_lines_that_differ_and_no_others() {
    assert_eq!(
        differing("a\nx\nc\nd\n", "a\nb\nc\nd\n"),
        "- 2: b\n+ 2: x\n"
    );
    assert_eq!(differing("a\nb\nc\n", "a\nc\n"), "+ 2: b\n");
    assert_eq!(differing("a\nc\n", "a\nb\nc\n"), "- 2: b\n");
    assert_eq!(differing("a", "a\n"), "- 2: \n");
    assert_eq!(differing("a\nb\n", "b\na\n"), "- 1: b\n+ 2: b\n");
    assert_eq!(differing("", "a\nb"), "- 1: a\n- 2: b\n+ 1: \n");
}

#[test]
#[should_panic(expected = "- expected and + found: of 1 page\n- 2: b\n+ 2: c\n")]
fn two_texts_that_differ_in_one_line_fail() {
    assert_same_lines!(String::from("a\nc\n"), "a\nb\n", "of {} page", 1);
}
