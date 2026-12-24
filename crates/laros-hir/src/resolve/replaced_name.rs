//! A name from JavaScript, from React or from another language that the file declares nowhere: the
//! one error says that Laros has no such name, and what to write (Language specification →
//! Modules → Replaced JavaScript built-ins; API reference → 3.10 JavaScript globals and what
//! replaces them). The compiler knows those spellings only where it would otherwise report an
//! unknown name, so one that the file declares or imports is the file's own.

use laros_base::Name;
use laros_diagnostics::{Arg, Code, Diagnostic, Edit, NoteId};
use laros_syntax::SyntaxKind;

use crate::body::{BinaryOp, Expr, ExprId, StrPart};
use crate::item_tree::ItemKind;
use crate::std_lib::{
    InLaros, Replacement, WrittenAs, name_from_elsewhere, name_of_react, own_word_called,
    replaced_js_global,
};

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
    /// a string, from a name that the program means to have and doesn't declare.
    pub(super) fn report_name_from_elsewhere(
        &mut self,
        name: &Name,
        next: Next<'_>,
        at: ResolveAnchor,
    ) -> bool {
        let written = match next {
            Next::Arguments => WrittenAs::Called,
            Next::Text(_) => WrittenAs::Tag,
            Next::Member { .. } | Next::Other => WrittenAs::Value,
        };
        let Some(in_laros) = name_from_elsewhere(name.as_str(), written) else {
            return false;
        };
        let rewritten = match next {
            Next::Text(parts) => with_laros_holes(parts),
            Next::Arguments | Next::Member { .. } | Next::Other => None,
        };
        let (instead, replacement) = match (rewritten, in_laros) {
            (Some(text), _) => (quoted(&text), None),
            // With something after it, that has to change as well.
            (None, InLaros::Code(code)) => (quoted(code), (next == Next::Other).then_some(code)),
            (None, InLaros::Note(note)) => (Arg::Note(note, Box::new([])), None),
            (None, InLaros::New) => (self.instead_of_new(at), None),
            (None, InLaros::This) if self.in_impl() => {
                let member = next.member().filter(|member| !member.is_missing());
                let member = member.map(|member| format!("self.{member}"));
                (quoted(member.as_deref().unwrap_or("self")), Some("self"))
            }
            (None, InLaros::This) => (self.own_name(next, NoteId::UseEachValueByName), None),
            (None, InLaros::Props) if self.is_component() => {
                (self.own_name(next, NoteId::UseEachParameterByName), None)
            }
            (None, InLaros::Props) => return false,
        };
        let anchor = self.anchor(at);
        let mut error = Diagnostic::new(
            Code::F008,
            anchor.clone(),
            [Arg::Name(name.clone()), instead],
        );
        if let Some(code) = replacement {
            error = error.with_edit(Edit::safe_replace(anchor, code));
        }
        self.out.diagnostics.push(error);
        true
    }

    /// Reports a member of `React` where that's found nowhere, `name` at `at` being `React`, and
    /// says whether it is one. A name of React's that Laros has something for gets the error it
    /// gets by itself, at the whole `React.useState`. For any other, Laros has no React.
    pub(super) fn report_member_of_react(
        &mut self,
        name: &Name,
        next: Next<'_>,
        at: ResolveAnchor,
    ) -> bool {
        let Next::Member {
            name: member,
            dotted,
        } = next
        else {
            return false;
        };
        if !is_react(name) || self.names_own_case(name) {
            return false;
        }
        if let Some(note) = name_of_react(member.as_str()) {
            let instead = Arg::Note(note, Box::new([]));
            let args = vec![Arg::Name(member.clone()), instead];
            self.report(Code::F008, ResolveAnchor::Expr(dotted), args);
        } else {
            self.report_react(at);
        }
        true
    }

    /// Reports the `React` at `at`, before a member that Laros has nothing for.
    fn report_react(&mut self, at: ResolveAnchor) {
        let instead = Arg::Note(NoteId::UseStateAndMarkup, Box::new([]));
        let args = vec![Arg::Text(REACT.into()), instead];
        self.report(Code::F008, at, args);
    }

    /// Reports the element `name` at `at` when it's one that people bring along from React, like
    /// `<Fragment>`, and says whether it is.
    pub(super) fn report_element_from_elsewhere(&mut self, name: &Name, at: ResolveAnchor) -> bool {
        let in_laros = name_from_elsewhere(name.as_str(), WrittenAs::Element);
        let Some(InLaros::Note(note)) = in_laros else {
            return false;
        };
        let instead = Arg::Note(note, Box::new([]));
        self.report(Code::F008, at, vec![Arg::Name(name.clone()), instead]);
        true
    }

    /// What to write for the `title` of `this.title` or `props.title`: that name alone, where one
    /// that's in scope or in the body around has it, or what `otherwise` says.
    fn own_name(&self, next: Next<'_>, otherwise: NoteId) -> Arg {
        let member = next.member().filter(|&member| {
            self.scopes.declared(member).is_some() || self.root.all.contains_key(member)
        });
        member.map_or_else(
            || Arg::Note(otherwise, Box::new([])),
            |member| quoted(member.as_str()),
        )
    }

    /// Whether this body is a component's, a page's or a layout's, whose parameters React's
    /// `props` holds.
    const fn is_component(&self) -> bool {
        matches!(
            self.at.item.kind,
            ItemKind::Component | ItemKind::Page | ItemKind::Layout
        )
    }

    /// Reports `name` at `at` when it's one of Laros's own words, called as a function, and says
    /// whether it is: `effect(() => { … })` is `effect { … }`.
    pub(super) fn report_own_word_called(
        &mut self,
        name: &Name,
        next: Next<'_>,
        at: ResolveAnchor,
    ) -> bool {
        let called = (next == Next::Arguments).then(|| own_word_called(name.as_str()));
        let Some(instead) = called.flatten() else {
            return false;
        };
        let args = vec![Arg::Name(name.clone()), Arg::Note(instead, Box::new([]))];
        self.report(Code::F056, at, args);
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

/// The name that React's own names are written after: `React.useState`.
const REACT: &str = "React";

/// Whether `name` is the one that React's own names are written after.
fn is_react(name: &Name) -> bool {
    name.as_str() == REACT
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
pub(super) fn quoted(code: &str) -> Arg {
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
