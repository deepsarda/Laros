//! The message and the fix of each error, printed from a list of its text's tokens as a real check
//! prints them. From a [`Parse`], each quote is found by a walk down the tree, so a text with an
//! error at each level of its nesting would take time that grows with the square of its length.

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::{Anchor, Diagnostic, MessageLine, ShownCode, Source};
use laros_syntax::{Parse, TokenList};

use crate::invariants::errors_of;

/// The code of one parsed text, to print its errors from.
pub(crate) struct Printer {
    file: FilePath,
    tokens: TokenList,
}

impl Printer {
    /// The printer of `parsed`, the parse of `text`.
    pub(crate) fn new(parsed: &Parse, text: &str) -> Self {
        Self {
            file: parsed.file().clone(),
            tokens: TokenList::new(parsed, Arc::from(text)),
        }
    }

    pub(crate) fn message(&self, error: &Diagnostic) -> String {
        error.code.message_in(&error.args, self)
    }

    pub(crate) fn fix(&self, error: &Diagnostic) -> String {
        error.code.fix_in(&error.args, self)
    }
}

/// Only the places in its own text have code, as for a [`Parse`].
impl Source for Printer {
    fn quote(&self, anchor: &Anchor, line: MessageLine) -> Option<ShownCode> {
        let Anchor::Syntax { file, range } = anchor else {
            return None;
        };
        if *file != self.file {
            return None;
        }
        self.tokens.quote(*range, line)
    }
}

/// The random tests print from the tokens alone, so this is where a [`Parse`] prints whole messages,
/// and both print the same ones.
#[test]
fn errors_print_the_same_from_the_tokens_as_from_the_parse() {
    // Each text, with some of its code that one of its errors quotes.
    let texts = [
        ("body", "a = ++\n".repeat(20), "++"),
        ("body", "a = --> ++\n".repeat(20), "++"),
        ("body", "if (a = b /* c */ + d) { e() }\n".to_owned(), "a"),
        ("body", "x = 'it is'\ny = 'é😀'\n".to_owned(), "\"é😀\""),
        ("body", "x = f(a,\r\n  b) === c\n".to_owned(), "=="),
        ("body", "((((((((((".repeat(4), "("),
        ("content", "<p class='a @{b}'>c</q>\n".to_owned(), "@{b}"),
        ("file", "function void f( {\n  g(]\n}\n".to_owned(), "]"),
    ];
    for (entry, text, quoted) in texts {
        let (parsed, errors) = errors_of(entry, &text);
        let printer = Printer::new(&parsed, &text);
        let from_tokens = errors
            .iter()
            .map(|e| (e.code, printer.message(e), printer.fix(e)));
        let from_parse = errors.iter().map(|error| {
            let message = error.code.message_in(&error.args, &parsed);
            (error.code, message, error.code.fix_in(&error.args, &parsed))
        });
        let from_tokens: Vec<_> = from_tokens.collect();
        assert_eq!(from_tokens, from_parse.collect::<Vec<_>>(), "{text:?}");
        let names = |line: &String| line.contains(quoted);
        assert!(
            from_tokens
                .iter()
                .any(|(_, message, fix)| names(message) || names(fix)),
            "no error of {text:?} quotes {quoted:?}: {from_tokens:?}"
        );
    }
}
