//! A name that's found nowhere and that the table of words has a row for: one from JavaScript, from React
//! or from another language, or a word of Laros's own that's called as a function (Language specification
//! → Modules → Replaced JavaScript built-ins; API reference → 3.10 JavaScript globals and what replaces
//! them).
//!
//! It's asked only where the one error would be about an unknown name, so a name that the file declares
//! or imports is the file's own.

use laros_base::Name;
use laros_diagnostics::words::{self, Place, RowId, Topic};
use laros_diagnostics::{Diagnostic, Edit};
use laros_syntax::{SyntaxKind, TypeInLaros, foreign_type};

use crate::body::{Expr, ExprId, StrPart};
use crate::item_tree::ItemKind;
use crate::literal::Literal;

use super::ResolveAnchor;
use super::ctx::ResolveCtx;
use super::lookup::{Namespace, Next, first_segment};
use super::misspelled_keyword::Alone;

/// The name that React's own names are written after: `React.useState`.
const REACT: &str = "React";

/// The cases of Laros's own unions that have the name of a JavaScript global, each with its union, as the
/// names table lists them (Language specification → Modules → Replaced JavaScript built-ins, rule 2).
const LAROS_CASES: [(&str, &str); 2] = [("Error", "LogLevel"), ("Symbol", "MoneyDisplay")];

/// Whether `name` is a case of one of Laros's own unions, as well as a JavaScript global.
pub(super) fn is_laros_case(name: &str) -> bool {
    LAROS_CASES.iter().any(|&(case, _)| case == name)
}

/// The row of `word` at `place`, where name lookup can tell that the word is meant.
///
/// `None` it can't: a union that this file never names may have a case of that name. And of the types, it
/// takes JavaScript's globals alone, since [every other one](ResolveCtx::report_foreign_type) has its
/// error by then.
fn row(word: &str, place: Place) -> Option<RowId> {
    let is_global = || matches!(foreign_type(word, None), Some(TypeInLaros::Global { .. }));
    let is_meant = match (place, word) {
        (Place::Name, "None") => false,
        (Place::Type, _) => is_global(),
        _ => true,
    };
    if is_meant {
        words::row(word, place)
    } else {
        None
    }
}

/// Whether `name` has a row for a value, which decides about a capitalized name that would wait as a
/// union's case otherwise.
pub(super) fn is_word(name: &Name) -> bool {
    row(name.as_str(), Place::Name).is_some()
}

impl ResolveCtx<'_> {
    /// Reports `name` at `at`, found nowhere as `namespace` says, when the table of words has a row for
    /// it there, and says whether it has. Of a type, the error marks the name, without its arguments.
    pub(super) fn report_word(
        &mut self,
        name: &Name,
        namespace: Namespace<'_>,
        at: ResolveAnchor,
    ) -> bool {
        let at = first_segment(at);
        let error = match namespace {
            Namespace::Value { next, .. } => self.word_for_a_value(name, next, at),
            Namespace::IsTarget => self.word_at(name.as_str(), &[Place::BehindIs], at),
            Namespace::Type => self.word_at(name.as_str(), &[Place::Type], at),
            Namespace::Component => self.word_at(name.as_str(), &[Place::Element], at),
            Namespace::CasePattern { .. } => None,
        };
        let is_word = error.is_some();
        self.out.diagnostics.extend(error);
        is_word
    }

    /// The error for the global `name` of JavaScript's behind a `dom.`, in a type or in code, where
    /// Laros has something else for it. The names that only a browser has are there, and their rows are
    /// the ones about the browser. What goes in the place of another name takes the `dom.` with it, so
    /// there's no quick fix.
    pub(super) fn report_word_of_dom(&mut self, name: &Name, at: ResolveAnchor) -> bool {
        let places: &[Place] = if matches!(at, ResolveAnchor::TypeSegment { .. }) {
            &[Place::Type, Place::Name]
        } else {
            &[Place::Name]
        };
        let word = name.as_str();
        let found = places.iter().find_map(|&place| row(word, place));
        let Some(row) = found.filter(|row| row.row().topic != Topic::Browser) else {
            return false;
        };
        let error = self.error_of(row, word, at);
        self.out.diagnostics.push(Diagnostic {
            edit: None,
            ..error
        });
        true
    }

    /// The error for `word` at `at`, by the first of `places` that it has a row for.
    fn word_at(&self, word: &str, places: &[Place], at: ResolveAnchor) -> Option<Diagnostic> {
        let found = places.iter().find_map(|&place| row(word, place))?;
        Some(self.error_of(found, word, at))
    }

    /// The error of `row` for `word` at `at`, with its quick fix where that means what it says.
    fn error_of(&self, row: RowId, word: &str, at: ResolveAnchor) -> Diagnostic {
        let error = Diagnostic::of_word(row, word, self.anchor(at));
        let written = row.row().swapped(word);
        if written.is_some_and(|code| self.begins_with_a_name_of_the_readers(&code)) {
            return Diagnostic {
                edit: None,
                ..error
            };
        }
        error
    }

    /// Whether `code`, like `json.stringify`, would read what the program itself declares as `json`: "a
    /// variable called `text` hides the module in its scope" (API reference → 3. The common modules).
    fn begins_with_a_name_of_the_readers(&self, code: &str) -> bool {
        let name = Name::new(code.split('.').next().unwrap_or(code));
        self.scopes.declared(&name).is_some()
            || self.scopes.upcoming(&name).is_some()
            || self.scopes.refuses(&name)
            || self.root.all.contains_key(&name)
            || self.file_scope.bindings.contains_key(&name)
            || self.is_type_param(&name)
    }

    /// The error for `name` where a value goes, `next` being what's written after it. The longest name
    /// says most, so `JSON.parse` comes before `JSON`.
    fn word_for_a_value(
        &self,
        name: &Name,
        next: Next<'_>,
        at: ResolveAnchor,
    ) -> Option<Diagnostic> {
        if name.as_str() == REACT {
            return self.word_of_react(name, next, at);
        }
        if name.as_str() == "props" && !self.is_component() {
            return None;
        }
        if let Next::Member {
            name: member,
            dotted,
        } = next
        {
            let path = format!("{name}.{member}");
            if let Some(found) = row(&path, Place::Name) {
                let at = ResolveAnchor::Expr(dotted);
                let error = self.error_of(found, &path, at);
                return Some(match self.rewritten_member(&path, dotted) {
                    Some(edit) => error.with_edit(edit),
                    None => error,
                });
            }
        }
        let places: &[Place] = match next {
            Next::Arguments => &[Place::CalledName, Place::Name, Place::CalledWord],
            Next::Text { .. } => &[Place::Tag, Place::Name],
            Next::Other if self.is_all_of_its_line(at) => &[Place::Line, Place::Name],
            Next::Member { .. } | Next::Other => &[Place::Name],
        };
        let error = self.word_at(name.as_str(), places, at)?;
        Some(match self.rewritten(name, next, at) {
            Some(edit) => error.with_edit(edit),
            None => error,
        })
    }

    /// Whether the name at `at` is a statement by itself.
    fn is_all_of_its_line(&self, at: ResolveAnchor) -> bool {
        self.standing_alone.is_some_and(|(name, alone)| {
            at == ResolveAnchor::Expr(name) && alone == Alone::Statement
        })
    }

    /// The error for a member of `React`, `name` at `at`: a name of React's own has its row, and stands
    /// in the message as it's written, `React.useState`. By itself, `React` may be a case of a union.
    fn word_of_react(&self, name: &Name, next: Next<'_>, at: ResolveAnchor) -> Option<Diagnostic> {
        let Next::Member {
            name: member,
            dotted,
        } = next
        else {
            return None;
        };
        if self.names_own_case(name) {
            return None;
        }
        let places = [Place::Name, Place::CalledName, Place::Element];
        let found = places.iter().find_map(|&place| row(member.as_str(), place));
        match found {
            Some(row) => {
                let at = ResolveAnchor::Expr(dotted);
                Some(self.error_of(row, &format!("{name}.{member}"), at))
            }
            None => self.word_at(REACT, &[Place::Name], at),
        }
    }

    /// Whether this body is a component's, a page's or a layout's, whose parameters React's `props`
    /// holds. Anywhere else, `props` is an ordinary name.
    const fn is_component(&self) -> bool {
        matches!(
            self.at.item.kind,
            ItemKind::Component | ItemKind::Page | ItemKind::Layout
        )
    }

    /// The edit that writes what Laros has for `path`, like `log.info` for the `console.log` at `dotted`.
    ///
    /// It needs a call with one value, since Laros has a name for each further one. A log's first is a
    /// text that's written out, so `console.log(count)` has no edit. Nor has one where the program has a
    /// `log` or a `json` of its own.
    fn rewritten_member(&self, path: &str, dotted: ExprId) -> Option<Edit> {
        let (called, value) = self.called_with_one?;
        let is_text = || matches!(self.body.exprs[value], Expr::Lit(Literal::String(_)));
        let function = match path {
            "JSON.stringify" => "json.stringify",
            "console.info" | "console.log" if is_text() => "log.info",
            "console.warn" if is_text() => "log.warn",
            "console.error" if is_text() => "log.error",
            _ => return None,
        };
        let is_meant = called == dotted && !self.begins_with_a_name_of_the_readers(function);
        is_meant.then(|| self.replace(ResolveAnchor::Expr(dotted), function))
    }

    /// The edit for a word whose row leaves that to name lookup, since more than the word changes or it
    /// goes by what's declared.
    fn rewritten(&self, name: &Name, next: Next<'_>, at: ResolveAnchor) -> Option<Edit> {
        match (name.as_str(), next) {
            ("this", _) if self.in_impl() => Some(self.replace(at, "self")),
            // `null` has no members, and isn't called.
            ("nil" | "undefined", Next::Other) => Some(self.replace(at, "null")),
            // `this.title` and `props.title` mean what's declared as `title`.
            (
                "this" | "props",
                Next::Member {
                    name: member,
                    dotted,
                },
            ) => {
                let is_declared =
                    self.scopes.declared(member).is_some() || self.root.all.contains_key(member);
                is_declared.then(|| self.replace(ResolveAnchor::Expr(dotted), member.as_str()))
            }
            // An escape would have to be written again.
            (
                "f",
                Next::Text {
                    parts,
                    has_escapes: false,
                    whole,
                },
            ) => {
                let string = with_laros_holes(parts)?;
                let (tag, text) = (
                    self.replace(at, ""),
                    self.replace(ResolveAnchor::Expr(whole), &string),
                );
                Some(Edit {
                    changes: [tag.changes, text.changes].concat().into(),
                    safe: true,
                })
            }
            _ => None,
        }
    }

    fn replace(&self, at: ResolveAnchor, code: &str) -> Edit {
        Edit::safe_replace(self.anchor(at), code)
    }
}

/// The string of `f"hi {name}"`, read as Laros's `parts` with no escape in them, with its holes as Laros
/// writes them: `"hi @{name}"`. `None` where that isn't plain: a hole with more in it than a variable and
/// its members, which may be written otherwise in Laros, or a text that would need an escape.
fn with_laros_holes(parts: &[StrPart]) -> Option<String> {
    let text = match parts {
        [] => "",
        [StrPart::Text(text)] => text.as_str(),
        _ => return None,
    };
    if text.contains(|c: char| c.is_control() || matches!(c, '"' | '`')) {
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
            out.push_str("@{");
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
