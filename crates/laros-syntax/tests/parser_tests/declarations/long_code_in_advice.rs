//! How much code a fix line shows: "code it tells you to write stands there whole, up to 300 characters,
//! since people copy it; longer code is cut there with `…`". "An `Edit` is never cut" (Compiler → 12.
//! Diagnostics → How a message's text is put together, rules 1 and 4).

use laros_diagnostics::messages::S104;

use crate::around::assert_none;
use crate::{Entry, check, diag};

/// The start of `code` up to 300 characters, and a `…` where there's more of it.
fn shown(code: &str) -> String {
    match code.char_indices().nth(300) {
        Some((end, _)) => format!("{}…", &code[..end]),
        None => code.to_owned(),
    }
}

/// The lengths put the code to write just below the limit, at it and above it, and far above.
#[test]
fn advised_code_is_whole_up_to_300_characters_and_an_edit_has_all_of_it() {
    let lengths = [99_usize, 100, 101, 299, 300, 301, 302, 2000];
    let mut wrong = Vec::new();
    for length in lengths {
        let name = "n".repeat(length - "string ".len());
        let (written, right) = (format!("{name}: string"), format!("string {name}"));
        let found = check(Entry::Body, &format!("{written} = \"\"\n")).diags;
        let message = S104::Variable {
            right: shown(&right),
        };
        if found != [diag(message, 0..written.len(), &written).safe(&right)] {
            wrong.push(format!("with {length} characters\n  {found:?}"));
        }
    }
    assert_none(&wrong, lengths.len());
}
