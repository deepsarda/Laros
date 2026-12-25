//! A broken construct inside itself, again and again down to 1,000 levels, each on a line of its own:
//! each has the one error its mistake gives (Compiler → 10. The front end → The parser → Recovery), none
//! is lost to the levels around it or told twice, and no stack overflows.

use laros_diagnostics::Code;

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
    code: Code,
    message: &'static str,
    fix: &'static str,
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
                diag(
                    self.code,
                    start..start + self.at.len(),
                    self.at,
                    self.message,
                    self.fix,
                )
            })
            .collect();
        assert_eq!(check(Entry::Body, &input).diags, expected);
    }
}

macro_rules! broken {
    ($($name:ident: $open:literal, $middle:literal, $close:literal, levels $levels:literal,
        $code:ident behind $before:literal at $at:literal, $message:literal, $fix:literal;)*) => {$(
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
                    code: Code::$code,
                    message: $message,
                    fix: $fix,
                }
                .assert_one_error_each();
            });
        }
    )*};
}

broken! {
    elements_never_closed: "<b>\n", "", "", levels 1,
        S082 behind "" at "<b", "<b> is never closed", "Close it with `</b>`.";
    a_stray_operator_in_each_call: "f(1 + *\n", "1", ")", levels 1,
        S065 behind "f(1 +" at "", "a value is missing after `+`", "Write the value, or remove the `+`.";
    a_stray_operator_in_each_pair_of_parens: "(*\n", "1", ")", levels 1,
        S065 behind "(" at "", "a value is missing after `(`", "Write the value, or remove the `(`.";
    a_string_left_open_in_each_call_before_a_lambda: "f(\"abc, () => {\n", "g", "\n})", levels 2,
        S007 behind "f(" at "\"", "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.";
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
            let shown = error.fix.strip_prefix("Write ").unwrap_or_default();
            let deepest = shown.trim_start_matches("if (a) b else ");
            let levels = shown.matches("if (a)").count();
            assert!(
                (1..=5).contains(&levels) && ["….", "1."].contains(&deepest),
                "{shown:?}"
            );
            // All of the ones below it, where they're few.
            let below = times - nth;
            assert_eq!(deepest == "1.", below <= 5 && levels == below, "{shown:?}");
            let message = "`? :` is JavaScript's, and Laros has no such operator";
            let expected = diag(Code::S059, start..start + 1, "?", message, &error.fix);
            assert_eq!(*error, expected);
        }
    });
}
