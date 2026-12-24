//! Type parameters, read ahead of the cursor with what other languages write after the name of one:
//! a bound, `<T extends Named>` or `<T: Named>`, and a default, `<T = string>`. In Laros a function
//! has its bounds in a clause, `where T is Named`. Nothing else has any, and there are no defaults
//! (Language specification → Types → Generics).
//!
//! A bound that names no interface, like `string` or `{ id: string }`, can't be written in Laros,
//! so no advice has it.

use std::borrow::Cow;

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::ahead::ScriptFunction;
use crate::parser::foreign::close_of_type_args;
use crate::parser::parts::{end_of_type, end_of_unit};

/// The type parameters of a declaration.
#[derive(Debug, Clone, Default)]
pub(in crate::parser::decls) struct TypeParams<'a> {
    params: Vec<TypeParam<'a>>,
    bounds: Vec<Bound<'a>>,
    /// Whether a `>` closes them.
    pub(in crate::parser::decls) is_closed: bool,
}

/// One type parameter, by where it stands.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser::decls) struct TypeParam<'a> {
    /// Where it starts, in bytes: at a word before its name, or at that.
    pub(in crate::parser::decls) start: usize,
    pub(in crate::parser::decls) name: TextRange,
    text: &'a str,
    /// Its bound and its default.
    pub(in crate::parser::decls) refused: Option<TextRange>,
}

/// `T is Named`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bound<'a> {
    param: &'a str,
    interface: &'a str,
}

impl<'a> TypeParams<'a> {
    pub(in crate::parser::decls) fn iter(&self) -> std::slice::Iter<'_, TypeParam<'a>> {
        self.params.iter()
    }

    fn has(&self, name: &str) -> bool {
        self.params.iter().any(|param| param.text == name)
    }

    /// `<T, U>`, or nothing.
    pub(in crate::parser::decls) fn names(&self) -> String {
        if self.params.is_empty() {
            return String::new();
        }
        let names: Vec<_> = self.params.iter().map(|param| param.text).collect();
        format!("<{}>", names.join(", "))
    }

    /// ` where T is Named, U is Comparable`, as a function has it after its parameters, or nothing.
    pub(in crate::parser::decls) fn clause(&self) -> String {
        clause_of(&self.bounds)
    }

    /// The header of the function called `name` that has them: `function T first<T>(List<T> l) where T
    /// is Named`.
    pub(in crate::parser::decls) fn header(
        &self,
        returned: &str,
        name: &str,
        params: &str,
    ) -> String {
        let (names, clause) = (self.names(), self.clause());
        format!("function {returned} {name}{names}({params}){clause}")
    }

    /// Where each bound and each default stands.
    pub(in crate::parser::decls) fn refused(&self) -> impl Iterator<Item = TextRange> {
        self.params.iter().filter_map(|param| param.refused)
    }

    /// Takes the bounds of `clause` that are on one of these.
    pub(super) fn take_bounds(&mut self, clause: WhereClause<'a>) {
        for bound in clause.bounds {
            if self.has(bound.param) && !self.bounds.contains(&bound) {
                self.bounds.push(bound);
            }
        }
    }

    /// Leaves out the bounds that Rust, Swift and Kotlin have for what a value of any type does in
    /// Laros, or for what no type of it says.
    pub(super) fn leave_traits_out(&mut self) {
        self.bounds.retain(|bound| {
            !matches!(
                bound.interface,
                "Any"
                    | "Clone"
                    | "Copy"
                    | "Debug"
                    | "Default"
                    | "Display"
                    | "Eq"
                    | "Equatable"
                    | "Hash"
                    | "Hashable"
                    | "PartialEq"
                    | "Send"
                    | "Sendable"
                    | "Sized"
                    | "Sync"
            )
        });
    }
}

fn clause_of(bounds: &[Bound<'_>]) -> String {
    if bounds.is_empty() {
        return String::new();
    }
    let bounds: Vec<_> = bounds
        .iter()
        .map(|Bound { param, interface }| format!("{param} is {interface}"))
        .collect();
    format!(" where {}", bounds.join(", "))
}

/// The type parameters that open with `open`, and the token after them. Where one has a bound, the
/// `>` may be missing before the `(`.
pub(in crate::parser::decls) fn type_params_at<'a>(
    p: &mut Parser<'a>,
    open: Ahead,
) -> Option<(TypeParams<'a>, Ahead)> {
    let mut read = TypeParams::default();
    let mut token = code_at(p, open.end);
    loop {
        match token.kind {
            SyntaxKind::GT => {
                read.is_closed = true;
                return Some((read, code_at(p, token.end)));
            }
            SyntaxKind::COMMA => token = code_at(p, token.end),
            SyntaxKind::NAME => {
                let (param, next) = type_param_at(p, token, &mut read.bounds);
                read.params.push(param);
                match next.kind {
                    SyntaxKind::COMMA | SyntaxKind::GT => token = next,
                    SyntaxKind::L_PAREN if param.refused.is_some() => return Some((read, next)),
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
}

/// The type parameter that starts with `first`, whose bounds go into `bounds`, and the token after
/// it.
fn type_param_at<'a>(
    p: &mut Parser<'a>,
    first: Ahead,
    bounds: &mut Vec<Bound<'a>>,
) -> (TypeParam<'a>, Ahead) {
    let mut name = first;
    let mut next = code_at(p, name.end);
    let is_word = matches!(
        &p.text()[name.start..name.end],
        "const" | "in" | "out" | "reified"
    );
    if is_word && next.kind == SyntaxKind::NAME {
        (name, next) = (next, code_at(p, next.end));
    }
    let text = &p.text()[name.start..name.end];
    let more = next.start;
    let mut end = name.end;
    if starts_bound(p, next) {
        let read = bounds_after(p, next, text, bounds);
        (end, next) = (read.end, read.next);
    }
    if next.kind == SyntaxKind::EQ {
        let value = code_at(p, next.end);
        let default = end_of_type(p, value.start);
        let is_missing = default.last <= value.start;
        end = if is_missing { next.end } else { default.last };
        next = default.next;
    }
    let param = TypeParam {
        start: first.start,
        name: range_usize(name.start, name.end),
        text,
        refused: (end > name.end).then(|| range_usize(more, end)),
    };
    (param, next)
}

/// Whether `token`, after a type parameter's name, stands before a bound.
fn starts_bound(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::COLON | SyntaxKind::KW_IS => true,
        SyntaxKind::NAME => matches!(
            &p.text()[token.start..token.end],
            "extends" | "implements" | "super"
        ),
        _ => false,
    }
}

/// The bounds of one type parameter, read ahead of the cursor.
#[derive(Debug, Clone, Copy)]
struct ReadBounds {
    /// Where they end, in bytes.
    end: usize,
    /// The token after them.
    next: Ahead,
    /// The first `&` that joins two of them, or what stands for one.
    joint: Option<TextRange>,
}

/// Reads the bounds of `param` after `word`, which a `&` or a `+` may join, into `bounds`.
fn bounds_after<'a>(
    p: &mut Parser<'a>,
    word: Ahead,
    param: &'a str,
    bounds: &mut Vec<Bound<'a>>,
) -> ReadBounds {
    let is = code_at(p, word.end);
    // `T: is Named` has two words for it.
    let start = if word.kind == SyntaxKind::COLON && is.kind == SyntaxKind::KW_IS {
        is.end
    } else {
        word.end
    };
    joined_bounds_at(p, start, param, bounds)
}

/// Reads the bounds of `param` that start at byte `end` into `bounds`.
fn joined_bounds_at<'a>(
    p: &mut Parser<'a>,
    mut end: usize,
    param: &'a str,
    bounds: &mut Vec<Bound<'a>>,
) -> ReadBounds {
    let mut joint = None;
    let mut before = None;
    loop {
        let first = code_at(p, end);
        let named = interface_at(p, first);
        let next = named.map(|(_, end)| (end, code_at(p, end)));
        let Some((named_end, next)) = next.filter(|(_, next)| !goes_on(*next)) else {
            let ty = end_of_type(p, first.start);
            let is_missing = ty.last <= first.start;
            return ReadBounds {
                end: if is_missing { end } else { ty.last },
                next: ty.next,
                joint,
            };
        };
        joint = joint.or(before);
        let interface = named.map_or("", |(name, _)| name);
        let bound = Bound { param, interface };
        if !bounds.contains(&bound) {
            bounds.push(bound);
        }
        if !is_joint(p, next) || starts_bounded_name(p, next.end) {
            return ReadBounds {
                end: named_end,
                next,
                joint,
            };
        }
        before = Some(range_usize(next.start, next.end));
        end = next.end;
    }
}

/// Whether `token`, after a bound, joins another one to it: `T extends A & B` as in TypeScript, or
/// `T: A + B` as in Rust.
fn is_joint(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::REFUSED_BIT_AND | SyntaxKind::PLUS | SyntaxKind::AMP_AMP => true,
        SyntaxKind::NAME => &p.text()[token.start..token.end] == "and",
        _ => false,
    }
}

/// Whether a type parameter's name stands at byte `at` with a bound of its own after it: `U is
/// Named`.
fn starts_bounded_name(p: &Parser<'_>, at: usize) -> bool {
    let name = code_at(p, at);
    name.kind == SyntaxKind::NAME && starts_bound(p, code_at(p, name.end))
}

/// Whether `next`, after a type's name, makes another type of it: `A | B`, `A[]`, `A?`.
fn goes_on(next: Ahead) -> bool {
    matches!(
        next.kind,
        SyntaxKind::PIPE | SyntaxKind::L_BRACKET | SyntaxKind::QUESTION
    )
}

/// The interface that `first` names or starts to, as Laros calls it, and where its type arguments
/// end, which one has none of there.
fn interface_at<'a>(p: &mut Parser<'a>, first: Ahead) -> Option<(&'a str, usize)> {
    let mut name = first;
    let mut next = code_at(p, name.end);
    while name.kind == SyntaxKind::NAME && next.kind == SyntaxKind::DOT {
        name = code_at(p, next.end);
        next = code_at(p, name.end);
    }
    let is_type = name.kind == SyntaxKind::NAME
        && p.text()[name.start..].starts_with(|c: char| c.is_ascii_uppercase());
    if !is_type {
        return None;
    }
    let mut end = name.end;
    if next.kind == SyntaxKind::LT {
        end = close_of_type_args(p, next)?.end;
    }
    let interface = match &p.text()[first.start..name.end] {
        "Ord" | "PartialOrd" | "IComparable" => "Comparable",
        written => written,
    };
    Some((interface, end))
}

/// The type parameters of `function`.
pub(in crate::parser::decls) fn type_params_of<'a>(
    p: &mut Parser<'a>,
    function: &ScriptFunction,
) -> TypeParams<'a> {
    let read = function
        .type_params
        .and_then(|open| type_params_at(p, open));
    read.map(|(params, _)| params).unwrap_or_default()
}

/// The type parameters after `name`, if some stand there, and the token after them.
pub(in crate::parser::decls) fn after_type_params<'a>(
    p: &mut Parser<'a>,
    name: TextRange,
) -> (TypeParams<'a>, Ahead) {
    let next = code_at(p, name.end().into());
    let read = if next.kind == SyntaxKind::LT && !next.break_before {
        type_params_at(p, next)
    } else {
        None
    };
    read.unwrap_or_else(|| (TypeParams::default(), next))
}

/// The type parameters after `name`, as Laros writes them, `<T, U>`, or nothing, and the byte that
/// they end at.
pub(crate) fn type_params_after(p: &mut Parser<'_>, name: TextRange) -> (String, usize) {
    let (params, next) = after_type_params(p, name);
    (params.names(), next.start)
}

/// Where the token stands that follows the type parameters which open at byte `open`.
pub(crate) fn end_of_type_params(p: &mut Parser<'_>, open: usize) -> Option<usize> {
    let open = code_at(p, open);
    Some(type_params_at(p, open)?.1.start)
}

/// A `where` as another language writes it, `where T: Named, U: Ord`, or with one `T is` for
/// several interfaces.
#[derive(Debug)]
pub(in crate::parser::decls) struct WhereClause<'a> {
    bounds: Vec<Bound<'a>>,
    /// The first `:`, or the word in the place of one, or the `&` that joins two bounds, or the
    /// interface that lacks its `T is`.
    pub(in crate::parser::decls) sign: TextRange,
    /// What Laros has there: `is`, a `,`, or `T is`.
    pub(in crate::parser::decls) meant: Cow<'static, str>,
    /// Where it ends, in bytes.
    pub(in crate::parser::decls) end: usize,
}

impl WhereClause<'_> {
    /// It as Laros writes it, or nothing where none of its bounds names an interface.
    pub(in crate::parser::decls) fn in_laros(&self) -> String {
        clause_of(&self.bounds).trim_start().to_owned()
    }
}

/// What a `where` that ends at byte `at` says, of the declaration called `declared`. `None` for one
/// of Laros's own, which has an `is` for each bound and a `,` between them.
pub(in crate::parser::decls) fn where_clause_at<'a>(
    p: &mut Parser<'a>,
    at: usize,
    declared: Option<TextRange>,
) -> Option<WhereClause<'a>> {
    let mut bounds = Vec::new();
    let (end, sign) = read_bounds(p, at, declared, &mut bounds);
    sign.map(|(sign, meant)| WhereClause {
        bounds,
        sign,
        meant,
        end,
    })
}

/// Where a sign stands that isn't Laros's, and what Laros has there.
type ForeignSign = (TextRange, Cow<'static, str>);

/// Reads into `bounds` what stands after a `where` that ends at byte `at`, in any language. Returns
/// the byte where that ends, `at` itself where no bound follows, and the first sign in it that is
/// another language's.
fn read_bounds<'a>(
    p: &mut Parser<'a>,
    at: usize,
    declared: Option<TextRange>,
    bounds: &mut Vec<Bound<'a>>,
) -> (usize, Option<ForeignSign>) {
    let mut sign: Option<ForeignSign> = None;
    let mut params = None;
    let mut end = at;
    loop {
        let name = code_at(p, end);
        let is = code_at(p, name.end);
        if name.kind != SyntaxKind::NAME || !starts_bound(p, is) {
            break;
        }
        if is.kind != SyntaxKind::KW_IS {
            sign.get_or_insert((range_usize(is.start, is.end), "is".into()));
        }
        let param = &p.text()[name.start..name.end];
        let mut read = bounds_after(p, is, param, bounds);
        if let Some(joint) = read.joint {
            sign.get_or_insert((joint, ",".into()));
        }
        // C# has a `,` between the ones of one type parameter: `where T : Named, new()`.
        while read.next.kind == SyntaxKind::COMMA {
            let other = code_at(p, read.next.end);
            if other.kind != SyntaxKind::NAME || starts_bounded_name(p, other.start) {
                break;
            }
            // After an `is`, one of the declaration's own type parameters may be the next bound's.
            if is.kind != SyntaxKind::COLON {
                let Some(declared) = declared else { break };
                let own = params.get_or_insert_with(|| after_type_params(p, declared).0);
                if own.has(&p.text()[other.start..other.end]) || interface_at(p, other).is_none() {
                    break;
                }
                let lacks = format!("{param} is").into();
                sign.get_or_insert((range_usize(other.start, other.end), lacks));
            }
            read = joined_bounds_at(p, other.start, param, bounds);
        }
        end = read.end;
        let next = read.next;
        // `T is Named && U is Named`.
        if is_joint(p, next) && starts_bounded_name(p, next.end) {
            sign.get_or_insert((range_usize(next.start, next.end), ",".into()));
        } else if next.kind != SyntaxKind::COMMA && &p.text()[next.start..next.end] != "where" {
            break;
        }
        // Rust may end the last one with a `,`, and C# has a `where` for each.
        end = next.end;
    }
    (end, sign)
}

/// Where the `where` ends that starts at byte `at`, after the header of a type. No type has one, so
/// it may be written in Laros's way or in another: `where T : class, new() where K : struct`.
pub(in crate::parser::decls) fn end_of_bounds(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let word = code_at(p, at);
    if &p.text()[word.start..word.end] != "where" {
        return None;
    }
    let end = read_bounds(p, word.end, None, &mut Vec::new()).0;
    (end > word.end).then_some(end)
}

/// The most tokens and brackets between a function's parameters and its `where` that are read.
const MOST_UNITS: usize = 16;

/// The `where` of another language that stands after the parameters of the function called `name`,
/// which end at byte `at`, with the type that it returns before it or none.
pub(super) fn where_clause_after<'a>(
    p: &mut Parser<'a>,
    mut at: usize,
    name: TextRange,
) -> Option<WhereClause<'a>> {
    for _ in 0..MOST_UNITS {
        let token = code_at(p, at);
        let ends = matches!(
            token.kind,
            SyntaxKind::L_BRACE
                | SyntaxKind::SEMI
                | SyntaxKind::EQ
                | SyntaxKind::FAT_ARROW
                | SyntaxKind::EOF
        );
        if &p.text()[token.start..token.end] == "where" {
            return where_clause_at(p, token.end, Some(name));
        }
        if ends || token.break_before {
            return None;
        }
        at = end_of_unit(p, token);
    }
    None
}
