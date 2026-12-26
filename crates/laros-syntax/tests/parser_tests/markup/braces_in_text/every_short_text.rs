//! Every text of up to four pieces: braces, bare and real, and what may stand beside them. "A bare `{` or
//! `}` in text is an error, since visitors would see it" (Language specification → Markup → Text, rule 1),
//! so none may go without one, and with a `\` before each brace the page is right.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, check};

/// What a text is made of. Only `{` and `}` alone are wrong.
const PIECES: [&str; 10] = [
    "{", "}", "\\{", "\\}", "a", " ", "\n", "@{a}", "<b>c</b>", "if (a) ",
];

const LONGEST: usize = 4;

/// Each text, as the places of its pieces in [`PIECES`].
fn texts() -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    let mut first_of_length = 0;
    for _ in 0..LONGEST {
        let shorter = first_of_length..all.len();
        first_of_length = all.len();
        for nth in shorter {
            for piece in 0..PIECES.len() {
                let mut longer = all[nth].clone();
                longer.push(piece);
                all.push(longer);
            }
        }
    }
    all
}

/// Where the error of the brace at `brace` starts, and its code: at the `if` that lacks its `@`, when its
/// `{` stands behind the parentheses, on that line or below, as it may with the `@`. Such an `if` is the first
/// word of its line, or stands straight behind a tag.
fn error_of_the_brace(input: &str, brace: usize) -> (Code, usize) {
    let head = input[..brace].trim_end().strip_suffix("if (a)");
    let is_first = |head: &&str| head.ends_with('>') || head.trim_end_matches(' ').ends_with('\n');
    match head.filter(is_first) {
        Some(head) if input[brace..].starts_with('{') => (Code::S192, head.len()),
        _ => (Code::S191, brace),
    }
}

/// What's wrong with the errors `found` in a text whose bare braces are at `braces`, if anything.
fn wrong_with(input: &str, braces: &[usize], found: &[Diag]) -> Option<&'static str> {
    let Some(first) = braces.first() else {
        return (!found.is_empty()).then_some("an error with no bare brace");
    };
    let Some(error) = found.first() else {
        return Some("a bare brace with no error");
    };
    let is_at = |error: &Diag, brace: usize| {
        error_of_the_brace(input, brace) == (error.code, error.at.start)
    };
    // Behind the `{` of an `if` stands code, whose mistakes are its own.
    let is_block = |brace: &&usize| error_of_the_brace(input, **brace).0 == Code::S192;
    let code = braces.iter().find(is_block).copied();
    let is_in_code = |error: &Diag| code.is_some_and(|code| code <= error.at.start);
    if !is_at(error, *first) {
        Some("the first bare brace isn't the first error")
    } else if !found
        .iter()
        .all(|error| is_in_code(error) || braces.iter().any(|&brace| is_at(error, brace)))
    {
        Some("an error that's at no bare brace")
    } else {
        None
    }
}

#[test]
fn a_bare_brace_never_goes_without_an_error_and_a_real_one_never_has_one() {
    let texts = texts();
    let mut wrong = Vec::new();
    for pieces in &texts {
        let (mut text, mut real) = (String::from("<p>"), String::from("<p>"));
        let mut braces = Vec::new();
        for &piece in pieces {
            let piece = PIECES[piece];
            if matches!(piece, "{" | "}") {
                braces.push(text.len());
                real.push('\\');
            }
            text.push_str(piece);
            real.push_str(piece);
        }
        for (mut input, braces) in [(text, braces), (real, Vec::new())] {
            input.push_str("</p>\n<i>z</i>\n");
            let found = check(Entry::Content, &input).diags;
            if let Some(what) = wrong_with(&input, &braces, &found) {
                wrong.push(format!("{what}: {input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, 2 * texts.len());
}
