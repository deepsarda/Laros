//! A name from JavaScript, from React or from another language that the file declares nowhere: the
//! one error says that Laros has no such name, and what to write (Language specification →
//! Modules → Replaced JavaScript built-ins; API reference → 3.10 JavaScript globals and what
//! replaces them). The compiler knows those spellings only where it would otherwise report an
//! unknown name, so one that the file declares or imports is the file's own.

use laros_base::Name;
use laros_diagnostics::{Arg, Code, Diagnostic, Edit, NoteId};
use laros_syntax::SyntaxKind;

use crate::body::{BinaryOp, Expr, ExprId, StrPart};
use crate::std_lib::{InLaros, Replacement, WrittenAs, name_from_elsewhere, replaced_js_global};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::Next;

impl ResolveCtx<'_> {
    /// Reports `name` at `at` when it's a JavaScript global Laros replaces, and says whether it
    /// is: `F008` with what to write instead, or `F035` where Laros needs nothing in its place.
    /// `member` is the name written after it.
    pub(super) fn report_replaced_js(
        &mut self,
        name: &Name,
        member: Option<&Name>,
        at: ResolveAnchor,
    ) -> bool {
        let Some(replacement) = replaced_js_global(name.as_str(), member.map(Name::as_str)) else {
            return false;
        };
        let written = Arg::Name(name.clone());
        let use_instead = |note, holes: Vec<Arg>| Arg::Note(note, holes.into());
        let (code, args) = match replacement {
            Replacement::Use(note) => (Code::F008, vec![written, use_instead(note, Vec::new())]),
            Replacement::UseMember(note) => {
                let member = Arg::Name(member.cloned().unwrap_or_else(Name::missing));
                (Code::F008, vec![written, use_instead(note, vec![member])])
            }
            Replacement::Nothing => (Code::F035, vec![written]),
        };
        self.report(code, at, args);
        true
    }

    /// Reports `name` at `at` when people bring it along from React or from another language, and
    /// says whether they do. What's `next` after it tells a function of theirs, or the `f` before
    /// a string, from a name that the program means to have and doesn't declare. One that its
    /// declaration's error [writes in Laros](crate::body::Body::corrected_values) has none here.
    pub(super) fn report_name_from_elsewhere(
        &mut self,
        name: &Name,
        next: Next<'_>,
        at: ResolveAnchor,
    ) -> bool {
        let written = match next {
            Next::Arguments => WrittenAs::Called,
            Next::Text(_) => WrittenAs::Tag,
            Next::Member(_) | Next::Other => WrittenAs::Value,
        };
        let Some(in_laros) = name_from_elsewhere(name.as_str(), written) else {
            return false;
        };
        if let ResolveAnchor::Expr(value) = at
            && self.body.corrected_values.contains(&value)
        {
            return true;
        }
        let rewritten = match next {
            Next::Text(parts) => with_laros_holes(parts),
            Next::Arguments | Next::Member(_) | Next::Other => None,
        };
        let instead = match (rewritten, in_laros) {
            (Some(text), _) => quoted(&text),
            (None, InLaros::Code(code)) => quoted(code),
            (None, InLaros::Note(note)) => Arg::Note(note, Box::new([])),
        };
        let anchor = self.anchor(at);
        let mut error = Diagnostic::new(
            Code::F008,
            anchor.clone(),
            [Arg::Name(name.clone()), instead],
        );
        // With something after it, that has to change as well.
        if let InLaros::Code(code) = in_laros
            && next == Next::Other
        {
            error = error.with_edit(Edit::safe_replace(anchor, code));
        }
        self.out.diagnostics.push(error);
        true
    }

    /// Reports `name` at `at`, on the right of `is`, when it's another language's name for a value
    /// of Laros's, and says whether it is. Laros's `is` takes no value, so `tested`, on its left,
    /// is compared instead: `x is undefined` is `x == null` (Expressions → is, rule 1).
    pub(super) fn report_test_from_elsewhere(
        &mut self,
        name: &Name,
        tested: ExprId,
        at: ResolveAnchor,
    ) -> bool {
        let Some(InLaros::Code(value)) = name_from_elsewhere(name.as_str(), WrittenAs::Value)
        else {
            return false;
        };
        let comparison = if self.needs_brackets(tested) {
            NoteId::UseComparisonOfBrackets
        } else {
            NoteId::UseComparison
        };
        let tested = Arg::Quote(self.anchor(ResolveAnchor::Expr(tested)));
        let instead = Arg::Note(comparison, Box::new([tested, Arg::Text(value.into())]));
        self.report(Code::F008, at, vec![Arg::Name(name.clone()), instead]);
        true
    }

    /// Whether `tested`, the left side of an `is`, needs brackets as the left side of a `==`. The
    /// tree keeps none, so what needs them is told by what it is (Expressions → Precedence): an
    /// operator that binds less tightly than `is`, or an end that would take the `==` in as well,
    /// like the last branch of an `if`.
    fn needs_brackets(&self, tested: ExprId) -> bool {
        if let Expr::Binary { op, .. } = &self.body.exprs[tested]
            && binds_less_than_is(*op)
        {
            return true;
        }
        let mut end = tested;
        loop {
            end = match &self.body.exprs[end] {
                Expr::Binary { rhs, .. } => *rhs,
                Expr::Unary { operand, .. } => *operand,
                Expr::If { .. } | Expr::Lambda(_) | Expr::Raise(_) | Expr::Refused { .. } => {
                    return true;
                }
                Expr::Missing
                | Expr::Path(_)
                | Expr::Lit(_)
                | Expr::Call { .. }
                | Expr::Field { .. }
                | Expr::Index { .. }
                | Expr::ChainEnd(_)
                | Expr::Is { .. }
                | Expr::Try(_)
                | Expr::Match { .. }
                | Expr::Block(_)
                | Expr::List(_)
                | Expr::Map(_)
                | Expr::EmptyBraces
                | Expr::Record { .. }
                | Expr::Braces(_)
                | Expr::Str { .. }
                | Expr::Element(_)
                | Expr::Timer { .. }
                | Expr::NotFound
                | Expr::Nothing
                | Expr::Null
                | Expr::SelfValue => return false,
            };
        }
    }
}

/// Whether `op` binds less tightly than `is` (Expressions → Precedence), so that a value it makes
/// stands on the left of one only in brackets. An operator of JavaScript's may be either.
const fn binds_less_than_is(op: BinaryOp) -> bool {
    match op {
        BinaryOp::Mul
        | BinaryOp::Div
        | BinaryOp::Rem
        | BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Lt
        | BinaryOp::Le
        | BinaryOp::Gt
        | BinaryOp::Ge => false,
        BinaryOp::Eq
        | BinaryOp::Ne
        | BinaryOp::And
        | BinaryOp::Or
        | BinaryOp::Nullish
        | BinaryOp::Invalid => true,
    }
}

/// `code` as a message writes it.
fn quoted(code: &str) -> Arg {
    Arg::Note(NoteId::Quoted, Box::new([Arg::Text(code.into())]))
}

/// The longest text of a string that a message writes out, in bytes.
const LONGEST_TEXT: usize = 60;

/// The string of `f"hi {name}"`, read as Laros's `parts`, with its holes as Laros writes them:
/// `"hi ${name}"`. `None` where that isn't plain: a hole with more in it than a variable and its
/// members, which may be written otherwise in Laros, or a text with an escape in it.
fn with_laros_holes(parts: &[StrPart]) -> Option<String> {
    let text = match parts {
        [] => "",
        [StrPart::Text(text)] => text.as_str(),
        _ => return None,
    };
    let is_escaped = |c: char| c.is_control() || matches!(c, '"' | '\\' | '`' | '$');
    if text.len() > LONGEST_TEXT || text.contains(is_escaped) {
        return None;
    }
    let mut out = String::from("\"");
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        let (before, tail) = rest.split_at(at);
        out.push_str(before);
        // `{{` is a brace of the text.
        if let Some(after) = tail.strip_prefix("{{") {
            out.push('{');
            rest = after;
        } else if let Some(after) = tail.strip_prefix("}}") {
            out.push('}');
            rest = after;
        } else {
            let (value, after) = tail.strip_prefix('{')?.split_once('}')?;
            let mut names = value.split('.');
            if !names.next().is_some_and(is_variable) || !names.all(is_name) {
                return None;
            }
            out.push_str("${");
            out.push_str(value);
            out.push('}');
            rest = after;
        }
    }
    out.push_str(rest);
    out.push('"');
    Some(out)
}

/// Whether `text`, a name in Python, can name a value in Laros too: none of Laros's keywords but
/// `self`, and none of the values that only Python has.
fn is_variable(text: &str) -> bool {
    let is_keyword = SyntaxKind::from_keyword(text).is_reserved_keyword();
    is_name(text) && (text == "self" || !is_keyword) && !matches!(text, "None" | "True" | "False")
}

fn is_name(text: &str) -> bool {
    text != "_"
        && text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
