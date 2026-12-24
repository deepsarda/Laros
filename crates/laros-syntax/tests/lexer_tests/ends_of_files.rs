//! The token at a file's end, which covers nothing. The list that a test compares stops before it, so
//! what it says of the trivia before it is tested here: "a line break since the last token that isn't
//! trivia" (Compiler → 10. The front end → The lexers → Tokens and trivia).

use laros_base::TextSize;
use laros_syntax::{Mode, SyntaxKind, Token, lex};

use crate::{lex_all_in_mode, test_file};

#[test]
fn a_files_end_says_whether_a_line_break_stands_before_it() {
    // In the other modes, a line break is text, or ends what's read.
    for mode in [Mode::Code, Mode::Tag, Mode::Css] {
        for (trivia, break_before) in [
            ("", false),
            (" \t", false),
            ("<!-- a -->", false),
            ("\n", true),
            ("\r\n", true),
            ("\n\n\n", true),
            (" \n\t ", true),
            ("<!-- a\n -->", true),
            ("\n<!-- a -->", true),
            (" <!-- a --> \r\n", true),
        ] {
            for before in ["", "a"] {
                let input = format!("{before}{trivia}");
                let (_, errors) = lex_all_in_mode(mode, &input);
                assert_eq!(errors, [], "{input:?} in {mode:?}");
                let start = TextSize::try_from(before.len()).unwrap();
                assert_eq!(
                    lex(&test_file(), mode, &input, start).token,
                    Token {
                        kind: SyntaxKind::EOF,
                        len: TextSize::default(),
                        break_before,
                    },
                    "{input:?} in {mode:?}"
                );
            }
        }
    }
}
