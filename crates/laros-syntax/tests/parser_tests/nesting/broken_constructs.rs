//! A broken construct inside itself, again and again down to 1,000 levels, each on a line of its own:
//! each has the one error its mistake gives (Compiler → 10. The front end → The parser → Recovery), none
//! is lost to the levels around it or told twice, and no stack overflows.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S007, S059, S065, S082},
};

use super::on_small_stack;
use crate::{Diag, Entry, check, diag};

/// As deep as code may nest.
const DEEPEST: usize = 1_000;

/// One construct that holds itself, with a mistake in its `open`, which is a line.
struct Broken {
    open: &'static str,
    middle: &'static str,
    close: &'static str,
    /// The brackets and elements `open` leaves open.
    levels: usize,
    /// The text of `open` before what the error marks.
    before: &'static str,
    /// The text that it marks: none where something is missing.
    at: &'static str,
    message: Message,
}

impl Broken {
    /// Asserts that `open`, repeated down to the deepest level, has one error each time, in the
    /// order they're written, and no other.
    fn assert_one_error_each(&self) {
        let times = DEEPEST / self.levels;
        let before = "x = ";
        let input = format!(
            "{before}{}{}{}\ny = 1\n",
            self.open.repeat(times),
            self.middle,
            self.close.repeat(times)
        );
        let of_open = self.open.strip_prefix(self.before);
        assert!(of_open.is_some_and(|rest| rest.starts_with(self.at)));
        let in_open = self.before.len();
        let expected: Vec<Diag> = (0..times)
            .map(|nth| before.len() + nth * self.open.len() + in_open)
            .map(|start| {
                let marked = start..start + self.at.len();
                diag(self.message.clone(), marked, self.at)
            })
            .collect();
        assert_eq!(check(Entry::Body, &input).diags, expected);
    }
}

macro_rules! broken {
    ($($name:ident: $open:literal, $middle:literal, $close:literal, levels $levels:literal,
        $message:expr, behind $before:literal at $at:literal;)*) => {$(
        #[test]
        fn $name() {
            on_small_stack(|| {
                Broken {
                    open: $open,
                    middle: $middle,
                    close: $close,
                    levels: $levels,
                    before: $before,
                    at: $at,
                    message: $message.into(),
                }
                .assert_one_error_each();
            });
        }
    )*};
}

broken! {
    elements_never_closed: "<b>\n", "", "", levels 1,
        S082 { name: "b" }, behind "" at "<b";
    a_stray_operator_in_each_call: "f(1 + *\n", "1", ")", levels 1,
        S065 { sign: "+", what: NoteId::MissingValue }, behind "f(1 +" at "";
    a_stray_operator_in_each_pair_of_parens: "(*\n", "1", ")", levels 1,
        S065 { sign: "(", what: NoteId::MissingValue }, behind "(" at "";
    a_string_left_open_in_each_call_before_a_lambda: "f(\"abc, () => {\n", "g", "\n})", levels 2,
        S007 {}, behind "f(" at "\"";
}

/// The advice for each writes the ones in it too, so what's nested deeper than it shows is a `…`: a
/// thousand of them are no advice of a thousand `if`s.
#[test]
fn a_ternary_in_each_ternary() {
    on_small_stack(|| {
        let (open, times) = ("(a ? b :\n", DEEPEST);
        let before = "x = ";
        let nested = format!("{}1{}", open.repeat(times), ")".repeat(times));
        let input = format!("{before}{nested}\ny = 1\n");
        let found = check(Entry::Body, &input).diags;
        assert_eq!(found.len(), times);
        for (nth, error) in found.iter().enumerate() {
            let start = before.len() + nth * open.len() + "(a ".len();
            // All of the ones below it, where they're few.
            let (below, levels) = (times - nth, error.fix.matches("if (a)").count());
            let deepest = if below <= 5 {
                assert_eq!(levels, below);
                "1"
            } else {
                assert!((1..=5).contains(&levels), "{error:?}");
                "…"
            };
            let instead = format!("{}{deepest}", "if (a) b else ".repeat(levels));
            let expected = diag(S059 { instead }, start..start + 1, "?");
            assert_eq!(*error, expected);
        }
    });
}
