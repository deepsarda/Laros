//! A call of a function that JavaScript has everywhere, `parseInt(text)`, or on one of its globals,
//! `Math.max(a, b)`, as the value of a declaration (API reference → 3.10 JavaScript globals and what
//! replaces them, the first table).
//!
//! **Most tell all of the declaration**: Laros has the function under another name, and its name tells
//! the type it gives. That's a [`GlobalCall`]. For the others, like `fetch`, the error says what Laros
//! has in words.

use laros_base::TextRange;
use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::foreign::{NamedCall, call_at, is_foreign_null};
use crate::replaced_globals::{Replacement, replaced_js_global};

/// A call of a global's, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct CallOfGlobal<'a> {
    pub(super) global: &'a str,
    /// The `max` of `Math.max(a, b)`.
    pub(super) member: Option<&'a str>,
    /// All of the function's name.
    pub(super) name: TextRange,
    pub(super) call: NamedCall,
}

/// The call that starts with `first`, of a function by its name alone or by the name of what has it. One that
/// `React` has is named as if it stood alone.
pub(super) fn call_of_global_at<'a>(p: &mut Parser<'a>, first: Ahead) -> Option<CallOfGlobal<'a>> {
    if first.kind != SyntaxKind::NAME {
        return None;
    }
    let text = p.text();
    let dot = code_at(p, first.end);
    let has_member = dot.kind == SyntaxKind::DOT;
    let function = if has_member {
        code_at(p, dot.end)
    } else {
        first
    };
    let call = call_at(p, function.start)?;
    let [global, name] = [first, function].map(|token| &text[token.start..token.end]);
    if has_member && global != "React" {
        return Some(CallOfGlobal {
            global,
            member: Some(name),
            name: range_usize(first.start, function.end),
            call,
        });
    }
    Some(CallOfGlobal {
        global: name,
        member: None,
        name: call.name,
        call,
    })
}

impl CallOfGlobal<'_> {
    /// What Laros has for the function, in words. `None` for one that Laros needs nothing for, and for
    /// one of the browser's objects: `document.body` stays as it is, behind a `dom.`.
    pub(super) fn in_words(&self) -> Option<NoteId> {
        if matches!(
            self.global,
            "document" | "localStorage" | "navigator" | "sessionStorage" | "window"
        ) {
            return None;
        }
        match replaced_js_global(self.global, self.member)? {
            Replacement::Use(note) => Some(note),
            Replacement::UseMember(_) | Replacement::Nothing => None,
        }
    }

    /// Whether it gives a promise. What goes on after it has no form in Laros either.
    pub(super) fn gives_a_promise(&self) -> bool {
        matches!(self.global, "fetch" | "Promise")
    }
}

/// What Laros has for a function of JavaScript's under another name: `math.max` for `Math.max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GlobalCall<'a> {
    /// `math`.
    module: &'static str,
    /// `max`.
    function: &'a str,
    /// The type that it gives.
    pub(super) ty: &'static str,
    takes: Takes,
}

/// Which of the arguments that are written Laros's function takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Takes {
    Nothing,
    One,
    /// At least one.
    All,
    /// A text, and in JavaScript also the base of the number in it, which is 10 in Laros.
    TextInBaseTen,
    /// A value, and in JavaScript also a function that changes it and how far to indent the text.
    ValueAndIndent,
}

/// The functions of `Math` that `math` has by the same name and with the same arguments (API reference →
/// 3.1 `math`).
const OF_MATH: [&str; 22] = [
    "abs", "acos", "asin", "atan", "atan2", "cbrt", "ceil", "cos", "exp", "floor", "hypot", "log",
    "log10", "log2", "max", "min", "pow", "sign", "sin", "sqrt", "tan", "trunc",
];

impl<'a> GlobalCall<'a> {
    /// What Laros has for a call of `global`, or of its `member`.
    pub(super) fn of(global: &str, member: Option<&'a str>) -> Option<Self> {
        let (module, function, ty, takes) = match (global, member) {
            ("Math", Some("random")) => ("random", "number", "number", Takes::Nothing),
            ("Math", Some("round")) => ("math", "round", "number", Takes::One),
            ("Math", Some(function)) if OF_MATH.contains(&function) => {
                ("math", function, "number", Takes::All)
            }
            ("parseInt" | "parseFloat" | "Number", None)
            | ("Number", Some("parseInt" | "parseFloat")) => {
                ("number", "parse", "number?", Takes::TextInBaseTen)
            }
            ("isNaN", None) | ("Number", Some("isNaN")) => ("math", "isNaN", "boolean", Takes::One),
            ("isFinite", None) | ("Number", Some("isFinite")) => {
                ("math", "isFinite", "boolean", Takes::One)
            }
            ("Number", Some("isInteger")) => ("math", "isWhole", "boolean", Takes::One),
            ("JSON", Some("stringify")) => ("json", "stringify", "string", Takes::ValueAndIndent),
            ("Date", Some("now")) => ("time", "now", "Instant", Takes::Nothing),
            ("performance", Some("now")) => ("time", "elapsed", "Duration", Takes::Nothing),
            ("encodeURIComponent", None) => ("Url", "encode", "string", Takes::One),
            ("decodeURIComponent", None) => ("Url", "decode", "string?", Takes::One),
            _ => return None,
        };
        Some(Self {
            module,
            function,
            ty,
            takes,
        })
    }

    /// Whether it may give no value, a `null`, where JavaScript's gives a `NaN` or throws.
    pub(super) fn may_give_null(self) -> bool {
        self.ty.ends_with('?')
    }

    /// The code of its call with `arguments`.
    pub(super) fn with(self, arguments: &str) -> String {
        format!("{}.{}({arguments})", self.module, self.function)
    }

    /// Its call, where the arguments that are written tell nothing.
    pub(super) fn example(self) -> String {
        self.with(if self.takes == Takes::Nothing {
            ""
        } else {
            UNTOLD
        })
    }

    /// The arguments among `written` that Laros's function takes, each with where it ends. `None` where
    /// it has nothing for one of the others.
    pub(super) fn taken(
        self,
        p: &Parser<'_>,
        written: &[(Ahead, usize)],
    ) -> Option<Vec<(Ahead, usize)>> {
        let code = |(first, end): (Ahead, usize)| p.text()[first.start..end].trim();
        match (self.takes, written) {
            (Takes::Nothing, _) => Some(Vec::new()),
            (Takes::All, [_, ..])
            | (Takes::One | Takes::TextInBaseTen | Takes::ValueAndIndent, [_]) => {
                Some(written.to_vec())
            }
            (Takes::TextInBaseTen, &[text, base]) if code(base) == "10" => Some(vec![text]),
            (Takes::ValueAndIndent, &[value, change, ref indent @ ..])
                if is_foreign_null(code(change)) || code(change) == "null" =>
            {
                match *indent {
                    [] => Some(vec![value]),
                    [indent] if indent.0.kind == SyntaxKind::NUMBER => Some(vec![value, indent]),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// What stands before its argument at `index`.
    pub(super) fn label(self, index: usize) -> &'static str {
        if self.takes == Takes::ValueAndIndent && index == 1 {
            "indent: "
        } else {
            ""
        }
    }
}
