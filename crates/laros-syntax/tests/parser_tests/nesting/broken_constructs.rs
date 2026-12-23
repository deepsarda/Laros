//! A broken construct inside itself, again and again down to 1,000 levels: each has the one error
//! its mistake gives (Compiler → 10. The front end → The parser → Recovery), none is lost to the
//! levels around it or told twice, and no stack overflows.

use laros_diagnostics::Code;

use super::on_small_stack;
use crate::{Diag, Entry, check, diag};

/// As deep as code may nest.
const DEEPEST: usize = 1_000;

/// One construct that holds itself, with a mistake in its `open`.
struct Broken {
    open: &'static str,
    middle: &'static str,
    close: &'static str,
    /// The brackets and elements `open` leaves open.
    levels: usize,
    /// The text of `open` the error covers.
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
        let in_open = self.open.find(self.at).expect("the error's text");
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
        $code:ident at $at:literal, $message:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            on_small_stack(|| {
                Broken {
                    open: $open,
                    middle: $middle,
                    close: $close,
                    levels: $levels,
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
    elements_never_closed: "<b>", "", "", levels 1,
        S082 at "<b", "<b> is never closed", "Close it with `</b>`.";
    a_stray_operator_in_each_call: "f(1 + * ", "1", ")", levels 1,
        S065 at "*", "a value is missing after `+`", "Write the value, or remove the `+`.";
    a_stray_operator_in_each_pair_of_parens: "(* ", "1", ")", levels 1,
        S065 at "*", "a value is missing after `(`", "Write the value, or remove the `(`.";
    a_ternary_in_each_ternary: "(a ? b : ", "1", ")", levels 1,
        S059 at "?", "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
        "Write if (c) a else b.";
    a_string_left_open_in_each_call_before_a_lambda: "f(\"abc, () => {\n", "g", "\n})", levels 2,
        S007 at "\"", "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.";
}
