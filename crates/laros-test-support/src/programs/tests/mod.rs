//! That the text files are read as the [module](super) says, and that a mistake in one is found.

mod lists;
mod recorded_texts;
mod words_and_mistakes;

use super::blocks::{At, Block, blocks_of};

/// The blocks of `text`, which stands in the file `a.txt`.
fn blocks(text: &str) -> Vec<Block> {
    blocks_of("a.txt", text)
}

/// A line of that file.
fn at(line: usize) -> At {
    At {
        file: String::from("a.txt"),
        line,
    }
}

/// Asserts that `read` ends the test with exactly `message`.
#[track_caller]
fn assert_fails<T>(read: impl FnOnce() -> T + std::panic::UnwindSafe, message: &str) {
    let Err(panic) = std::panic::catch_unwind(read) else {
        panic!("it's read, and should fail: {message}");
    };
    let said = panic.downcast_ref::<String>().expect("a message");
    assert_eq!(said, message);
}

mod files {
    use super::super::blocks::Section;
    use super::*;

    #[test]
    fn a_file_has_an_introduction_and_blocks_with_lines_and_sections() {
        let text = "\
What it holds.
--- no section
=== one: a
first

second

--- wrong
x

  y

--- lookalike

=== two
";
        let section = |line, name: &str, lines: &[&str]| Section {
            at: at(line),
            name: name.to_owned(),
            lines: lines.iter().map(|&line| line.to_owned()).collect(),
        };
        let expected = [
            Block {
                at: at(3),
                title: String::from("one: a"),
                lines: ["first", "", "second"].map(str::to_owned).to_vec(),
                sections: vec![
                    section(8, "wrong", &["x", "", "  y"]),
                    section(13, "lookalike", &[]),
                ],
            },
            Block {
                at: at(15),
                title: String::from("two"),
                lines: Vec::new(),
                sections: Vec::new(),
            },
        ];
        assert_eq!(blocks(text), expected);
    }

    #[test]
    fn an_escaped_line_has_its_breaks_tabs_and_backslashes() {
        let text = super::super::unescaped(r"a\n\tb\r\n\\d+ é");
        assert_eq!(text, "a\n\tb\r\n\\d+ é");
    }
}
