//! A value that a function, a word or a string of another language gives, where Laros has other code
//! for it: `xs.length` for `len(xs)`, `!done` for `not done`, `"hi @{name}"` for `f"hi {name}"` (API
//! reference → 3.10 JavaScript globals and what replaces them). So is `math.max(a, b)` for
//! [`Math.max(a, b)`](GlobalCall).
//!
//! **Its name tells its type**, which no other call does. It goes by the name alone, even where the
//! file has a function called that: a `const` before it is an error in any case.

use laros_base::TextRange;
use laros_diagnostics::enough_to_show;

use crate::SyntaxKind;
use crate::lexer::{format_string_in_laros, holds_hole, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::expr::{
    Compared, UnreadValue, is_name_of_file, is_operand, literal_in_laros, parse_expr,
};
use crate::parser::foreign::{NamedCall, is_foreign_null};
use crate::parser::parts::{end_of_part, end_of_unit, end_of_value};
use crate::parser::stmt::foreign_call::global_call::{CallOfGlobal, GlobalCall, call_of_global_at};
use crate::parser::stmt::foreign_call::parse_arguments;

/// What such a value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gives<'a> {
    /// `len(xs)`.
    Length,
    /// `range(3)`.
    Numbers,
    /// `str(x)`.
    Text,
    /// `not(done)`.
    Opposite,
    /// `typeof(x)`. JavaScript [compares](Compared) the text that it gives with a type's name, and
    /// Laros tests the type itself.
    TypeTest,
    /// `f"hi {name}"`.
    TextWithHoles,
    /// `Math.max(a, b)`.
    Global(GlobalCall<'a>),
    /// `JSON.parse(text)`. JavaScript's gives a value of any type, and Laros reads the text as the one
    /// that's written.
    Decoded,
}

impl<'a> Gives<'a> {
    /// What the function `name` gives.
    pub(super) fn by_call_of(name: &str) -> Option<Self> {
        Some(match name {
            "len" => Self::Length,
            "range" => Self::Numbers,
            "str" => Self::Text,
            "not" => Self::Opposite,
            "typeof" => Self::TypeTest,
            _ => return None,
        })
    }

    /// Its type in Laros.
    fn ty(self) -> &'static str {
        match self {
            Self::Length => "number",
            Self::Numbers => "List<number>",
            Self::Text | Self::TextWithHoles => "string",
            Self::Opposite | Self::TypeTest => "boolean",
            Self::Global(call) => call.ty,
            Self::Decoded => "Result<…, DecodeError>",
        }
    }

    /// Whether it may be no value, or an error, where the other language's always gives one.
    fn may_fail(self) -> bool {
        match self {
            Self::Decoded => true,
            Self::Global(call) => call.may_give_null(),
            _ => false,
        }
    }

    /// Its type, and `code`, which is it in Laros, where the declaration may say that it's `written`. **One
    /// that [may fail](Self::may_fail) keeps its own type**: `number.parse(text)` gives no `number`.
    pub(super) fn declared_as(self, written: Option<String>, code: String) -> (String, String) {
        match (self, written) {
            (Self::Decoded, Some(ty)) => (
                self.ty().replacen(UNTOLD, &ty, 1),
                code.replacen(UNTOLD, &ty, 1),
            ),
            (_, Some(ty)) if !self.may_fail() => (ty, code),
            _ => (self.ty().to_owned(), code),
        }
    }

    /// The code for one of these in Laros, where what's written doesn't tell it. A `…` stands for each part, since
    /// any name could be the one that's declared: `number x = x.length`.
    pub(super) fn example(self) -> String {
        let example = match self {
            Self::Length => "….length",
            Self::Numbers => "List.range(…)",
            Self::Text => "\"@{…}\"",
            Self::Opposite => "!…",
            Self::TypeTest => "… is …",
            Self::TextWithHoles => "\"…@{…}\"",
            Self::Global(call) => return call.example(),
            Self::Decoded => "json.parse<…>(…)",
        };
        example.to_owned()
    }
}

/// How such a value is written.
#[derive(Debug, Clone, Copy)]
enum Written {
    /// `len(xs)`.
    Call(NamedCall),
    /// `not done`: the word, and the value after it, which ends at `end`.
    Word { value: Ahead, end: usize },
    /// `f"hi {name}"`: the string, without the `f` where that's a word of its own.
    String(Ahead),
}

/// Such a value, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct GivenValue<'a> {
    pub(super) gives: Gives<'a>,
    written: Written,
    /// What the text that a `typeof` gives is compared with.
    compared: Option<Compared<'a>>,
    start: usize,
    end: usize,
}

/// The value at byte `at`, when it's one of these and all that stands there: the `len(xs)` of
/// `len(xs) + 1` is a part of another. `typeof x === "string"` is all one test.
pub(super) fn given_value_at<'a>(p: &mut Parser<'a>, at: usize) -> Option<GivenValue<'a>> {
    let first = code_at(p, at);
    let (gives, written, end) = string_at(p, first)
        .or_else(|| called_at(p, first))
        .or_else(|| after_word_at(p, first))?;
    // Laros has no test for `"function"` or `"object"`.
    let compared = Compared::at(p, end)
        .filter(|compared| gives == Gives::TypeTest && compared.test_of("").is_some());
    let end = compared.map_or(end, |compared| compared.at.end().into());
    let is_all = end_of_value(p, first).last == end;
    is_all.then_some(GivenValue {
        gives,
        written,
        compared,
        start: first.start,
        end,
    })
}

/// Python's `f"hi {name}"` or `f'hi {name}'`.
fn string_at<'a>(p: &Parser<'a>, first: Ahead) -> Option<(Gives<'a>, Written, usize)> {
    let text = &p.text()[first.start..first.end];
    let string = match text {
        "f" | "F" => code_at(p, first.end),
        _ if text.starts_with("f'") || text.starts_with("F'") => first,
        _ => return None,
    };
    let is_tagged = string.start == first.start || string.start == first.end;
    if string.kind != SyntaxKind::STRING_CLOSE || !is_tagged {
        return None;
    }
    Some((Gives::TextWithHoles, Written::String(string), string.end))
}

/// `len(xs)`, or `Math.max(a, b)`.
fn called_at<'a>(p: &mut Parser<'a>, first: Ahead) -> Option<(Gives<'a>, Written, usize)> {
    let CallOfGlobal {
        global,
        member,
        call,
        name,
    } = call_of_global_at(p, first)?;
    // Nothing of these is React's.
    if usize::from(name.start()) != first.start {
        return None;
    }
    let gives = match (global, member) {
        ("JSON", Some("parse")) => Gives::Decoded,
        _ => match GlobalCall::of(global, member) {
            Some(call) => Gives::Global(call),
            None => Gives::by_call_of(global).filter(|_| member.is_none())?,
        },
    };
    Some((gives, Written::Call(call), call.end))
}

/// `not done` and `typeof x`, before a value that they take in whole: `not a == b` is `!(a == b)`,
/// and `typeof x === "string"` compares what `typeof` gives.
fn after_word_at<'a>(p: &mut Parser<'a>, word: Ahead) -> Option<(Gives<'a>, Written, usize)> {
    let gives = match &p.text()[word.start..word.end] {
        "not" => Gives::Opposite,
        "typeof" => Gives::TypeTest,
        _ => return None,
    };
    let value = code_at(p, word.end);
    let starts_operand = matches!(value.kind, SyntaxKind::NAME | SyntaxKind::KW_SELF);
    if !starts_operand || value.break_before {
        return None;
    }
    let end = end_of_operand(p, value);
    Some((gives, Written::Word { value, end }, end))
}

/// Where the value ends that starts with `first`, up to an operator.
fn end_of_operand(p: &mut Parser<'_>, first: Ahead) -> usize {
    let mut end = end_of_unit(p, first);
    loop {
        let next = code_at(p, end);
        end = match next.kind {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => code_at(p, next.end).end,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET if !next.break_before => {
                end_of_unit(p, next)
            }
            _ => return end,
        };
    }
}

/// How many of these inside one another are written in Laros, `str(len(range(3)))`.
const MOST_DEPTH: usize = 8;

/// More arguments than a call has that a message shows.
const MOST_ARGUMENTS: usize = 32;

impl GivenValue<'_> {
    /// Where it stands.
    pub(super) fn range(self) -> TextRange {
        range_usize(self.start, self.end)
    }

    /// It as Laros writes it, with what the code has in it. `None` where that has another form in
    /// Laros, or where a message has no room for it.
    pub(super) fn in_laros(self, p: &mut Parser<'_>) -> Option<String> {
        self.at_depth(p, MOST_DEPTH)
    }

    fn at_depth(self, p: &mut Parser<'_>, depth: usize) -> Option<String> {
        let mut arguments = self.arguments(p)?;
        if let Gives::Global(call) = self.gives {
            arguments = call.taken(p, &arguments)?;
        }
        let mut given = Vec::new();
        for argument in arguments {
            given.push(argument_in_laros(p, argument, depth)?);
        }
        let code = match (self.gives, given.as_slice()) {
            (Gives::Length, [list]) => format!("{}.length", list.operand()),
            (Gives::Numbers, [to]) => format!("List.range(0, {})", to.code),
            (Gives::Numbers, [from, to]) => format!("List.range({}, {})", from.code, to.code),
            // Another string in one would be the same.
            (Gives::Text, [text]) if text.kind == Some(SyntaxKind::STRING_EXPR) => {
                text.code.clone()
            }
            (Gives::Text, [value]) => {
                let text = format!("\"@{{{}}}\"", value.code);
                // Not all code can stand in a string.
                p.kind_of_inserted(&text).map(|_| text)?
            }
            (Gives::Opposite, [value]) => format!("!{}", value.operand()),
            (Gives::TypeTest, [value]) => {
                let value = value.operand();
                match self.compared {
                    Some(compared) => compared.test_of(&value)?,
                    None => format!("{value} is string"),
                }
            }
            (Gives::TextWithHoles, []) => self.string_in_laros(p)?,
            (Gives::Global(call), given) => {
                let written = given.iter().enumerate();
                let written =
                    written.map(|(at, value)| format!("{}{}", call.label(at), value.code));
                call.with(&written.collect::<Vec<_>>().join(", "))
            }
            (Gives::Decoded, [text]) => format!("json.parse<{UNTOLD}>({})", text.code),
            _ => return None,
        };
        let is_shown = enough_to_show(&code).len() == code.len();
        is_shown.then_some(code)
    }

    /// The first token of each value that it's made of, and where that value ends. `None` where an
    /// argument is missing.
    fn arguments(self, p: &mut Parser<'_>) -> Option<Vec<(Ahead, usize)>> {
        let call = match self.written {
            Written::Call(call) => call,
            Written::Word { value, end } => return Some(vec![(value, end)]),
            Written::String(_) => return Some(Vec::new()),
        };
        let mut arguments = Vec::new();
        let mut first = code_at(p, call.open.end);
        while first.kind != SyntaxKind::R_PAREN {
            let end = end_of_part(p, first.start);
            if arguments.len() == MOST_ARGUMENTS || end.last == first.start {
                return None;
            }
            arguments.push((first, end.last));
            if end.next.kind != SyntaxKind::COMMA {
                break;
            }
            first = code_at(p, end.next.end);
        }
        Some(arguments)
    }

    /// The string of an `f"hi {name}"`.
    fn string_in_laros(self, p: &Parser<'_>) -> Option<String> {
        let Written::String(string) = self.written else {
            return None;
        };
        let written = &p.text()[string.start..string.end];
        // What it is in Laros is the lexer's advice for one in single quotes.
        if !written.starts_with('"') {
            return literal_in_laros(p, range_usize(string.start, string.end));
        }
        // One of several lines starts with three. In Python the `$` of a `${name}` is text, and so is an
        // `@` there. Whoever writes either may mean the sign of a hole just as well.
        let inside = written.strip_prefix('"')?.strip_suffix('"')?;
        if inside.starts_with('"') || holds_hole(inside) {
            return None;
        }
        format_string_in_laros(p.file(), inside)
    }

    /// Reads it at the cursor into the node open around it. Its name is none to look up. Neither is
    /// that of another of these in it where `is_told`, since the error writes out both in Laros.
    pub(super) fn parse(self, p: &mut Parser<'_>, is_told: bool) {
        match self.written {
            Written::Call(_) => {
                while !p.at(SyntaxKind::EOF) && !p.at(SyntaxKind::L_PAREN) {
                    p.bump_unit(); // the name, and its type arguments
                }
                if p.at(SyntaxKind::L_PAREN) {
                    parse_arguments(p, is_told);
                }
                while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < self.end {
                    p.bump_unit(); // what it's compared with
                }
            }
            Written::Word { .. } => {
                p.bump();
                let _ = parse_expr(p); // with what it's compared with
            }
            Written::String(string) => {
                if p.nth_offset(0) < string.start {
                    p.bump(); // the `f`
                }
                let _ = parse_expr(p);
                p.cover(self.range()); // the example has the right quotes
            }
        }
    }
}

/// The value from its first token to byte `end`, one of the values in another, as Laros writes it.
/// `None` for no value at all, `str(undefined)`, which none of them is of any use with.
fn argument_in_laros(
    p: &mut Parser<'_>,
    (first, end): (Ahead, usize),
    depth: usize,
) -> Option<UnreadValue> {
    let given = nested_value_at(p, first).filter(|value| value.end == end);
    let value = match given {
        // One more may be missing here than the function takes.
        Some(value) if value.gives.may_fail() => return None,
        Some(value) => {
            let code = value.at_depth(p, depth.checked_sub(1)?)?;
            let kind = p.kind_of_inserted(&code);
            UnreadValue { code, kind }
        }
        None => part_in_laros(p, first, end, depth)?,
    };
    let is_null = value.kind == Some(SyntaxKind::NULL_EXPR) || is_foreign_null(&value.code);
    // With a mistake in it, only one that goes on from a name is read for certain.
    let is_shown = value.kind.is_some()
        || first.kind == SyntaxKind::NAME && given.is_none() && end_of_operand(p, first) == end;
    (is_shown && !is_null).then_some(value)
}

/// Such a value inside another, which starts with `first`. A function that the file has itself is its own
/// there.
pub(super) fn nested_value_at<'a>(p: &mut Parser<'a>, first: Ahead) -> Option<GivenValue<'a>> {
    let name = &p.text()[first.start..first.end];
    if is_name_of_file(p, name) {
        return None;
    }
    given_value_at(p, first.start)
}

/// The value from its first token to byte `end`, which isn't [such a value](GivenValue) itself, as Laros
/// writes it. Calls of these functions in it, as in `Math.random() * 10`, are written in Laros too.
fn part_in_laros(
    p: &mut Parser<'_>,
    first: Ahead,
    end: usize,
    depth: usize,
) -> Option<UnreadValue> {
    let span = range_usize(first.start, end);
    let written = &p.text()[span];
    if enough_to_show(written).len() < written.len() {
        return None;
    }
    let mut code = String::new();
    let mut from = first.start;
    let mut before = SyntaxKind::L_PAREN;
    let mut token = first;
    while token.start < end && token.kind != SyntaxKind::EOF {
        let call = (before != SyntaxKind::DOT).then_some(token);
        if let Some(call) = call.and_then(|name| call_in_part(p, name)) {
            code.push_str(&p.text()[from..token.start]);
            code.push_str(&call.at_depth(p, depth.checked_sub(1)?)?);
            from = call.end;
            before = SyntaxKind::R_PAREN;
        } else {
            before = token.kind;
        }
        token = code_at(p, token.end.max(from));
    }
    if from == first.start {
        return p.unread_value(span);
    }
    code.push_str(&p.text()[from..end]);
    p.unread_code(&code)
}

/// The call at `name` in a value, where Laros has one operand for it.
fn call_in_part<'a>(p: &mut Parser<'a>, name: Ahead) -> Option<GivenValue<'a>> {
    if is_name_of_file(p, &p.text()[name.start..name.end]) {
        return None;
    }
    let (gives, written, end) = called_at(p, name)?;
    let is_operand = !matches!(gives, Gives::Opposite | Gives::TypeTest) && !gives.may_fail();
    is_operand.then_some(GivenValue {
        gives,
        written,
        compared: None,
        start: name.start,
        end,
    })
}

impl UnreadValue {
    /// It with something that binds as tightly as a `.` before or after it.
    fn operand(&self) -> String {
        if self.kind.is_none_or(is_operand) {
            self.code.clone()
        } else {
            format!("({})", self.code)
        }
    }
}
