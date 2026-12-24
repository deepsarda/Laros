//! Follows an error's advice as a person does: takes the code out of its fix line, and puts it in
//! place of what was written. "What the advice writes has to compile" (Language specification →
//! Declarations → The order of parts), so the text has no error then, and what stands around it
//! stays as it is.

use crate::around::differs;
use crate::{Diag, Entry, check};

/// A mistake, and the code that its one error tells to write.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slip<'a> {
    /// What's written at the `§` of a place.
    pub(crate) written: &'a str,
    /// The code in the error's fix line.
    pub(crate) shown: &'a str,
    /// What stands at the `§` once that's followed: `shown`, with the code it leaves out in place of
    /// each `…`, and what's written around it.
    pub(crate) followed: &'a str,
}

impl<'a> Slip<'a> {
    /// A mistake whose advice stands in place of all of it.
    pub(crate) const fn whole(written: &'a str, right: &'a str) -> Self {
        Self {
            written,
            shown: right,
            followed: right,
        }
    }
}

/// The code that a fix line tells to write, if it has any: `a: 1` of "Write a: 1.", `if (a) b else
/// c` of "Write `if (a) b else c` instead.", and `union A = B` of "Write a union, like union A =
/// B."
pub(crate) fn code_in(fix: &str) -> Option<&str> {
    let fix = fix.strip_suffix(" laros fix writes it.").unwrap_or(fix);
    let bare = fix
        .strip_prefix("Write ")
        .filter(|rest| !rest.starts_with('`'));
    let Some(rest) = bare else {
        return fix.split('`').nth(1);
    };
    let code = rest.split_once(", like ").map_or(rest, |(_, code)| code);
    let code = code
        .split_once(" on a line of its own")
        .map_or(code, |(code, _)| code);
    Some(code.strip_suffix('.').unwrap_or(code).trim_matches('`'))
}

/// Whether `followed` has the code `shown`, with some code in place of each `…`: "a whole part that
/// stays as it was written may stand as `…`" (Compiler → 12. Diagnostics → How a message's text is
/// put together, step 4).
fn follows(followed: &str, shown: &str) -> bool {
    let mut rest = followed;
    shown.split('…').all(|part| {
        let Some((_, after)) = rest.split_once(part) else {
            return part.is_empty();
        };
        rest = after;
        true
    })
}

/// What's wrong with the advice for `slip` in the `§` of `place`, if anything: there's another error
/// than `expected`, which is given where the slip starts, its fix line shows other code, or what
/// stands around the slip reads otherwise than it does once the advice is followed. The followed
/// advice has no error.
#[track_caller]
pub(crate) fn misleads(
    place: (Entry, &str),
    slip: Slip<'_>,
    expected: impl Fn(usize) -> Diag,
) -> Option<String> {
    let Slip {
        written,
        shown,
        followed,
    } = slip;
    assert!(
        follows(followed, shown),
        "{followed:?} doesn't follow {shown:?}"
    );
    let input = place.1.replace('§', written);
    if let [error] = &check(place.0, &input).diags[..]
        && code_in(&error.fix) != Some(shown)
    {
        return Some(format!(
            "{input:?}\n  shows {:?}\n  meant {shown:?}",
            error.fix
        ));
    }
    differs(place, written, followed, expected)
}

#[test]
fn advice_is_followed_by_its_code_with_something_for_each_part_left_out() {
    for (followed, shown) in [
        ("f() { return a }", "{ return a }"),
        ("{ return a }", "{ return … }"),
        ("{ a; b; c }", "{ a; … }"),
        ("{ number a; b }", "{ … a; b }"),
    ] {
        assert!(follows(followed, shown), "{followed:?} {shown:?}");
    }
    for (followed, shown) in [
        ("{ return b }", "{ return a }"),
        ("{ a }", "{ return … }"),
        ("{ b; a }", "{ a; … b }"),
    ] {
        assert!(!follows(followed, shown), "{followed:?} {shown:?}");
    }
}

#[test]
fn the_code_of_a_fix_line_is_what_it_tells_to_write() {
    for (fix, code) in [
        ("Write a: 1.", "a: 1"),
        ("Write \"a. b\". laros fix writes it.", "\"a. b\""),
        ("Write `if (a) b else c` instead.", "if (a) b else c"),
        ("Write a union, like union A = B | C.", "union A = B | C"),
        (
            "Write it before the name, like `function void g()`.",
            "function void g()",
        ),
        (
            "Write a = 1 on a line of its own, and use `a` here.",
            "a = 1",
        ),
        ("Add `{` here.", "{"),
    ] {
        assert_eq!(code_in(fix), Some(code), "{fix:?}");
    }
    assert_eq!(code_in("Remove it."), None);
}
