//! A value declared with what a function of React's or of Node's gives: `const [count, setCount] =
//! useState(0)`, `const box = useRef(null)`, `const fs = require("fs")`. Or with one of Laros's own
//! words, called as if it were a function: `const count = ref(0)` (Language specification →
//! Declarations → The order of parts; API reference → 3.10 JavaScript globals and what replaces
//! them).
//!
//! Laros has another form for each of them, so the declaration and the call are one mistake with
//! one error, which writes that form out. Where the code doesn't tell all of it, the error says in
//! words what Laros has for the function.
//!
//! So are those of other languages whose names tell what they give: [a value](given_value) that has
//! a type of its own, as in `const n = len(xs)`, or nothing, as in `const t = useEffect(…)`, where the
//! call's statement is all there is to write. And so are [JavaScript's own](global_call), `Math.max(a, b)`,
//! `setTimeout(…)` and `fetch(url)`.

mod advice;
mod given_value;
mod global_call;
mod require;
mod state;

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S156};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::expr::parse_expr;
use crate::parser::foreign::{NamedCall, at_foreign_null, call_at, is_declaring_word};
use crate::parser::parts::{self, Names, end_of_part, end_of_unit, opens_at};
use crate::parser::stmt::ValueSite;
use crate::parser::stmt::decl::parse_stmt_value;
use crate::parser::stmt::foreign_call::advice::{Advice, advice_for, left_out_of};
use crate::parser::stmt::foreign_call::given_value::{GivenValue, given_value_at, nested_value_at};
use crate::parser::stmt::foreign_call::global_call::{CallOfGlobal, call_of_global_at};
use crate::parser::stmt::several::{Item, item_at, parse_name_and_type, words_for};
use crate::parser::{ListItemEnd, Nest, Parser};

pub(super) use self::advice::form_of;
pub(super) use self::state::{StartingValue, value_in_laros_at};

/// A function whose value a declaration of another form stands for in Laros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Function {
    UseState,
    UseReducer,
    UseRef,
    UseMemo,
    UseCallback,
    UseContext,
    CreateContext,
    Require,
    /// Laros's own `derived`, called.
    Derived,
    /// Laros's own `ref`, called as in Vue.
    Ref,
}

impl Function {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "useState" => Self::UseState,
            "useReducer" => Self::UseReducer,
            "useRef" => Self::UseRef,
            "useMemo" => Self::UseMemo,
            "useCallback" => Self::UseCallback,
            "useContext" => Self::UseContext,
            "createContext" => Self::CreateContext,
            "require" => Self::Require,
            "derived" => Self::Derived,
            "ref" => Self::Ref,
            _ => return None,
        })
    }

    /// Whether it's one of Laros's own words, so an error can't say that Laros has none.
    const fn is_own_word(self) -> bool {
        matches!(self, Self::Derived | Self::Ref)
    }
}

/// A function that gives nothing. In Laros it's a statement, which declares no value. Each has what Laros
/// has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Statement {
    /// One whose function is a block in Laros: `useEffect(…)`, `setTimeout(…)`.
    WithABlock(NoteId),
    /// `print("a")`, `console.log("a")`.
    Log(NoteId),
}

impl Statement {
    fn by_call_of(global: &str, member: Option<&str>) -> Option<Self> {
        Some(match (global, member) {
            ("useEffect" | "useLayoutEffect" | "onMount", None) => {
                Self::WithABlock(NoteId::UseEffectOrMount)
            }
            ("setTimeout", None) => Self::WithABlock(NoteId::UseAfter),
            ("setInterval", None) => Self::WithABlock(NoteId::UseEvery),
            ("requestAnimationFrame", None) => Self::WithABlock(NoteId::UseEveryFrame),
            ("print" | "println" | "printf", None) | ("console", Some("log" | "info")) => {
                Self::Log(NoteId::UseLogInfo)
            }
            ("console", Some(_)) => Self::Log(NoteId::UseLog),
            _ => return None,
        })
    }

    /// What it is in Laros.
    const fn in_laros(self) -> NoteId {
        match self {
            Self::WithABlock(note) | Self::Log(note) => note,
        }
    }
}

/// What the declaration names.
#[derive(Debug, Clone, Copy)]
pub(super) enum Declared<'a> {
    One {
        name: &'a str,
        /// The type after it, as TypeScript writes one.
        ty: Option<&'a str>,
    },
    /// The parts of the value, in the brackets that open at this byte.
    Parts(usize),
}

/// A declaration for whose value Laros has one of another form, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct ForeignCall<'a> {
    function: Function,
    declared: Declared<'a>,
    call: NamedCall,
}

/// A declaration whose value has another form in Laros, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) struct WithGivenValue<'a> {
    /// What stands before its type, like `mut `.
    words: &'static str,
    name: &'a str,
    /// The type that's written, as TypeScript writes one.
    ty: Option<&'a str>,
    value: GivenValue<'a>,
}

/// A declaration whose value a call of another language's gives, or a word or a string that stands for
/// one, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
pub(super) enum ForeignValue<'a> {
    /// `const count = useState(0)`.
    OfAnotherForm(ForeignCall<'a>),
    /// `const n = len(xs)`.
    Given(WithGivenValue<'a>),
    /// `const t = useEffect(…)`, which has none.
    Nothing(WithoutValue<'a>),
    /// `const response = fetch(url)`.
    InWords(ValueInWords<'a>),
}

/// A declaration whose value is a call that gives none.
#[derive(Debug, Clone, Copy)]
pub(super) struct WithoutValue<'a> {
    statement: Statement,
    declared: Declared<'a>,
    called: CallOfGlobal<'a>,
}

/// A declaration whose value has a form in Laros that the code doesn't tell, so the error says it in words.
#[derive(Debug, Clone, Copy)]
pub(super) struct ValueInWords<'a> {
    /// What stands before its type, like `mut `.
    words: &'static str,
    name: &'a str,
    /// The type that's written, where Laros's value may be of that one.
    ty: Option<&'a str>,
    /// What Laros has.
    instead: NoteId,
}

/// The declaration at the cursor with such a value, if one stands there.
pub(super) fn foreign_value_at<'a>(
    p: &mut Parser<'a>,
    site: ValueSite,
) -> Option<ForeignValue<'a>> {
    if !is_declaring_word(p, 0) {
        return None;
    }
    let first = p.nth_offset(1);
    if opens_at(p, 1) {
        let value = parts::value_after(p, 1)?;
        let declared = Declared::Parts(first);
        return value_by_call(p, declared, value).or_else(|| statement_at(p, declared, value));
    }
    let words = words_for(p, site);
    let item = item_at(p, first)?;
    if let Some(value) = foreign_value_of(p, item, words) {
        return Some(value);
    }
    let value = item.value?;
    let name = &p.text()[item.name];
    let declared = Declared::One { name, ty: item.ty };
    statement_at(p, declared, value.start)
        .or_else(|| value_in_words(p, item, words).map(ForeignValue::InWords))
}

/// The declaration of `item`, with `words` before its type, when it has such a value.
pub(super) fn foreign_value_of<'a>(
    p: &mut Parser<'a>,
    item: Item<'a>,
    words: &'static str,
) -> Option<ForeignValue<'a>> {
    let Item { name, ty, .. } = item;
    let name = &p.text()[name];
    let at = item.value?.start;
    if let Some(value) = given_value_at(p, at) {
        return Some(ForeignValue::Given(WithGivenValue {
            words,
            name,
            ty,
            value,
        }));
    }
    value_by_call(p, Declared::One { name, ty }, at)
}

/// The declaration of what's `declared`, when a call at byte `value` tells what stands for it in
/// Laros.
fn value_by_call<'a>(
    p: &mut Parser<'a>,
    declared: Declared<'a>,
    value: usize,
) -> Option<ForeignValue<'a>> {
    let call = call_at(p, value)?;
    let function = Function::named(&p.text()[call.name])?;
    // Node's `require("http").createServer()` goes on with what the module has.
    let is_one = call.is_last || function == Function::Require;
    is_one.then_some(ForeignValue::OfAnotherForm(ForeignCall {
        function,
        declared,
        call,
    }))
}

/// The declaration of what's `declared`, when the call at byte `value` gives none.
fn statement_at<'a>(
    p: &mut Parser<'a>,
    declared: Declared<'a>,
    value: usize,
) -> Option<ForeignValue<'a>> {
    let first = code_at(p, value);
    let called = call_of_global_at(p, first).filter(|called| called.call.is_last)?;
    let statement = Statement::by_call_of(called.global, called.member)?;
    Some(ForeignValue::Nothing(WithoutValue {
        statement,
        declared,
        called,
    }))
}

/// The declaration of `item`, when its value is a call that Laros has something else for, with an `await`
/// before it or without.
fn value_in_words<'a>(
    p: &mut Parser<'a>,
    item: Item<'a>,
    words: &'static str,
) -> Option<ValueInWords<'a>> {
    let first = item.value?;
    let is_awaited = &p.text()[first.start..first.end] == "await";
    let function = if is_awaited {
        code_at(p, first.end)
    } else {
        first
    };
    let called = call_of_global_at(p, function)?;
    let instead = called.in_words()?;
    (called.gives_a_promise() || called.call.is_last).then(|| ValueInWords {
        words,
        name: &p.text()[item.name],
        ty: item.ty.filter(|_| !called.gives_a_promise()),
        instead,
    })
}

impl<'a> ForeignValue<'a> {
    const fn declared(&self) -> Declared<'a> {
        match *self {
            Self::OfAnotherForm(ForeignCall { declared, .. })
            | Self::Nothing(WithoutValue { declared, .. }) => declared,
            Self::Given(WithGivenValue { name, ty, .. })
            | Self::InWords(ValueInWords { name, ty, .. }) => Declared::One { name, ty },
        }
    }

    /// Whether its function has a row in the table of words, so its name is read as any other: the row
    /// is the line's error, once name lookup finds nothing of that name.
    const fn has_a_row(&self) -> bool {
        match self {
            Self::OfAnotherForm(ForeignCall { function, .. }) => !function.is_own_word(),
            Self::InWords(_) => true,
            Self::Given(_) | Self::Nothing(_) => false,
        }
    }
}

/// Reads the [declaration at the cursor](foreign_value_at) into the error node open around it. Its
/// names are declared. A function that [has a row](ForeignValue::has_a_row) is a name to look up. Any
/// other is none, since the one error is about it, and what it's given is read as any value.
pub(super) fn parse_foreign_value<'a>(p: &mut Parser<'a>, declaration: ForeignValue<'a>) {
    let Advice {
        at,
        instead,
        copied,
    } = advice_for(p, &declaration);
    p.error_at(
        S156 {
            word: p.quote(at),
            fix: instead,
        },
        at,
    );
    p.bump(); // `const`
    match declaration.declared() {
        Declared::Parts(_) => {
            parts::parse_parts(p, Names::Values);
            parts::skip_type(p);
        }
        Declared::One { .. } => {
            let value = p.start();
            parse_name_and_type(p);
            if declaration.has_a_row() {
                parse_value_of(p, declaration, copied);
                value.complete(p, SyntaxKind::VALUE_DECL);
                return;
            }
            value.complete(p, SyntaxKind::VALUE_DECL);
        }
    }
    parse_value_of(p, declaration, copied);
}

/// Reads the `=` at the cursor and the value after it. What's `copied` into its error is written
/// there as Laros does.
pub(super) fn parse_value_of(
    p: &mut Parser<'_>,
    declaration: ForeignValue<'_>,
    copied: Option<TextRange>,
) {
    let (call, left_out) = match declaration {
        ForeignValue::Given(WithGivenValue { value, .. }) => {
            // Whatever is wrong in it is right in the advice, where that reads without an error.
            let told = copied.and_then(|_| value.in_laros(p));
            let is_mended = told.is_some_and(|told| p.kind_of_inserted(&told).is_some());
            p.bump(); // `=`
            value.parse(p, copied.is_some());
            match copied {
                Some(copied) if is_mended => p.make_part_of_error([copied]),
                Some(copied) => p.cover(copied),
                None => {}
            }
            return;
        }
        ForeignValue::OfAnotherForm(declaration) => {
            (declaration.call, left_out_of(p, &declaration))
        }
        ForeignValue::Nothing(WithoutValue {
            statement, called, ..
        }) => {
            if matches!(statement, Statement::WithABlock(_)) {
                leave_lambda_heads_out(p, called.call);
            }
            (called.call, None)
        }
        ForeignValue::InWords(_) => {
            parse_named_value(p);
            return;
        }
    };
    if declaration.has_a_row() {
        parse_named_value(p);
    } else {
        parse_call(p, call);
    }
    for range in [copied, left_out].into_iter().flatten() {
        p.cover(range);
    }
    if !call.is_last {
        p.skip_rest_of_line();
    }
}

/// Reads the `=` at the cursor and the value behind it, whose names are looked up.
fn parse_named_value(p: &mut Parser<'_>) {
    if p.eat(SyntaxKind::EQ) {
        parse_stmt_value(p, "=");
    }
}

/// Reads the `=` at the cursor and the `call` behind it.
fn parse_call(p: &mut Parser<'_>, call: NamedCall) {
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < call.open.start {
        p.bump_unit(); // the `=`, the function's name and its type arguments
    }
    if p.at(SyntaxKind::L_PAREN) {
        parse_arguments(p, false);
    }
}

/// Makes what stands before the block of each lambda that `call` is given a part of the error about
/// `call`: an `effect { … }` has the block alone.
fn leave_lambda_heads_out(p: &mut Parser<'_>, call: NamedCall) {
    let mut heads = Vec::new();
    let mut at = call.open.end;
    while at < call.end {
        let end = end_of_part(p, at);
        let first = code_at(p, at);
        let mut token = first;
        while token.start < end.last {
            let is_function = token.kind == SyntaxKind::KW_FUNCTION;
            if is_function || token.kind == SyntaxKind::FAT_ARROW {
                heads.push(range_usize(first.start, token.end));
                break;
            }
            let unit = end_of_unit(p, token);
            token = code_at(p, unit);
        }
        at = end.next.end.max(at + 1);
    }
    p.make_part_of_error(heads);
}

/// Reads the `(…)` at the cursor, each argument straight into the node open around it. Where `are_given`,
/// the error writes out one that's [another such value](given_value) in Laros.
fn parse_arguments(p: &mut Parser<'_>, are_given: bool) {
    let _ = p.nested(Nest::Paren, |p| {
        p.bump(); // `(`
        let mut end = ListItemEnd::End;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            end = p.list_item(SyntaxKind::R_PAREN, |p| {
                let first = p.nth_offset(0);
                let first = code_at(p, first);
                if let Some(value) = nested_value_at(p, first).filter(|_| are_given) {
                    value.parse(p, true);
                    return;
                }
                let is_foreign_null = at_foreign_null(p, 0);
                let is_claimed = p.nth(1) == SyntaxKind::BANG
                    && matches!(p.nth(2), SyntaxKind::COMMA | SyntaxKind::R_PAREN);
                // The advice has a `null` for `undefined`, and for TypeScript's `null!`.
                if is_foreign_null {
                    p.bump();
                } else if is_claimed && p.at(SyntaxKind::KW_NULL) {
                    let null = p.start();
                    p.bump();
                    null.complete(p, SyntaxKind::NULL_EXPR);
                } else {
                    let _ = parse_expr(p);
                    return;
                }
                if is_claimed {
                    p.bump(); // `!`
                }
            });
            if end != ListItemEnd::Next {
                break;
            }
        }
        p.close_list(end)
    });
}
