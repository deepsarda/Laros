//! The types that a declaration extends, as in TypeScript, `interface Props extends Base { … }`,
//! or, as C#, Kotlin and Swift write it, `interface Props : Base { … }`.
//!
//! Nothing inherits in Laros (Language specification → Types → Interfaces): what those types hold
//! is written in the declaration too. An advice that only leaves the words out would lose it, so
//! each one here names them.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S198},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::UNTOLD;
use crate::parser::decls::interface::fields_from;
use crate::parser::decls::script_function::{bump_to, end_of_bounds, end_of_type_params, skip_to};
use crate::parser::foreign::{
    close_of_type_args, list_to_write, quote_line, record_example, written_in,
};
use crate::parser::lines::first_line_of;
use crate::parser::parts::{end_of_brackets, end_of_type};
use crate::parser::stmt::ends_line;
use crate::parser::{Parser, quoted, token};

/// What stands before the types that an interface extends.
pub(super) const OF_INTERFACE: &[&str] = &["extends", "implements", ":"];

/// What stands before the types that a record extends. After an `implements`, or a `:` as in C#, an
/// interface may stand, which has no fields.
pub(super) const OF_RECORD: &[&str] = &["extends"];

/// What stands before the types that a class extends, and has the functions of, in TypeScript.
pub(super) const OF_CLASS: &[&str] = &["extends", "implements"];

/// The types that a declaration extends, read ahead of the cursor.
#[derive(Debug)]
pub(super) struct Heritage {
    /// From its word to the last of the types.
    pub(super) written: TextRange,
    pub(super) bases: Bases,
    /// The token after them, or, where the declaration's body follows, after its bounds too.
    pub(super) next: Ahead,
}

impl Heritage {
    /// The one that starts at byte `at`, after a declaration's name and its type parameters, with
    /// one of `signs` before its types.
    pub(super) fn at(p: &mut Parser<'_>, at: usize, signs: &[&str]) -> Option<Self> {
        let sign = code_at(p, at);
        let mut bases = Bases::default();
        let mut end = sign.end;
        let mut next = sign;
        while signs.contains(&&p.text()[next.start..next.end])
            || (next.kind == SyntaxKind::COMMA && !bases.0.is_empty())
        {
            let first = code_at(p, next.end);
            if first.kind != SyntaxKind::NAME {
                return None;
            }
            let ty = end_of_type(p, first.start);
            bases.0.push(range_usize(first.start, ty.last));
            (end, next) = (ty.last, ty.next);
        }
        (!bases.0.is_empty()).then(|| Self {
            written: range_usize(sign.start, end),
            bases,
            next,
        })
    }

    /// [`Heritage::at`], where the declaration's body follows it. The bounds of its type
    /// parameters may stand before that, as in C#.
    pub(super) fn before_body(p: &mut Parser<'_>, at: usize, signs: &[&str]) -> Option<Self> {
        let mut types = Self::at(p, at, signs)?;
        if let Some(end) = end_of_bounds(p, types.next.start) {
            types.next = code_at(p, end);
        }
        (types.next.kind == SyntaxKind::L_BRACE).then_some(types)
    }

    /// Takes it at the cursor, up to the `{` after it, as one error node with one error, whose
    /// advice is `fix`.
    pub(super) fn refuse(&self, p: &mut Parser<'_>, fix: Arg) {
        let found = quoted(quote_line(p, self.written));
        p.error_at(
            S020 {
                expected: token("{"),
                found,
                fix,
            },
            self.written,
        );
        self.skip(p);
    }

    /// Takes it at the cursor, up to the `{` after it, as a part of another error.
    pub(super) fn skip(&self, p: &mut Parser<'_>) {
        skip_to(p, self.next.start);
    }
}

/// Where what C#, Kotlin, Swift and Rust write after a declaration's name or its fields ends, which
/// starts at byte `at`: the types that it extends, and the bounds of its type parameters, `: Base,
/// INamed where T : class`. Each may start a line of its own. `None` where neither stands there.
pub(crate) fn end_of_heritage(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    end_of_heritage_after(p, at, OF_INTERFACE)
}

/// [`end_of_heritage`], with one of `signs` before its types.
fn end_of_heritage_after(p: &mut Parser<'_>, at: usize, signs: &[&str]) -> Option<usize> {
    let types = Heritage::at(p, at, signs);
    let after = types.as_ref().map_or(at, |types| types.next.start);
    end_of_bounds(p, after).or_else(|| types.map(|types| types.written.end().into()))
}

/// Takes what [`end_of_heritage`] reads from the cursor on into the node open around it, an error
/// node, and returns whether it took any. What's read ahead goes on past the end of a hole that a
/// line break cuts off, and nothing there is the hole's to take.
pub(crate) fn bump_heritage(p: &mut Parser<'_>) -> bool {
    // A `:` on the name's line may have a block below it, as in Python.
    let signs = if p.current_break_before() {
        OF_INTERFACE
    } else {
        OF_CLASS
    };
    let from = p.checkpoint();
    let at = p.nth_offset(0);
    if let Some(end) = end_of_heritage_after(p, at, signs) {
        bump_to(p, end);
    }
    p.consumed_since(from)
}

/// Takes the type parameters at the cursor, after a declaration's name, and what stands after them
/// into the node open around it, an error node. Each may stand on lines of its own, as Prettier and
/// C# lay them out.
pub(crate) fn bump_types_after_name(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::LT) && !p.current_break_before() {
        let open = p.nth_offset(0);
        let end = end_of_type_params(p, open).unwrap_or(open);
        bump_to(p, end);
    }
    bump_heritage(p);
}

/// Whether a line, or what's left of one, starts with some of it at the cursor.
fn at_heritage(p: &mut Parser<'_>) -> bool {
    let is_sign = p.at(SyntaxKind::COLON) && !p.nth_break_before(1);
    let is_word =
        p.at(SyntaxKind::NAME) && matches!(p.current_text(), "extends" | "implements" | "where");
    (is_sign || is_word) && p.nth(1) == SyntaxKind::NAME
}

/// Takes all of it at the cursor, on this line and those below, up to the `end` behind it, into the
/// node open around it, an error node.
pub(crate) fn skip_heritage(p: &mut Parser<'_>, end: SyntaxKind) {
    while at_heritage(p) {
        p.bump();
        while !(p.at(end) || at_end_of_types(p)) {
            p.skip_construct();
        }
    }
}

/// Whether the types behind an `extends` or the like end at the cursor. A `,` or a sign like it goes on
/// on the next line.
fn at_end_of_types(p: &mut Parser<'_>) -> bool {
    let goes_on = p
        .last_token_range()
        .is_some_and(|last| matches!(&p.text()[last], "," | "&" | "+" | ":" | "where"));
    (p.current_break_before() && !goes_on)
        || matches!(
            p.current(),
            SyntaxKind::L_BRACE | SyntaxKind::R_BRACE | SyntaxKind::SEMI | SyntaxKind::EOF
        )
        || p.at_enclosing_close_bracket()
}

/// Refuses it at the cursor, up to the `end` behind it, and returns whether some stood there.
pub(super) fn refuse_heritage(p: &mut Parser<'_>, end: SyntaxKind) -> bool {
    if !at_heritage(p) {
        return false;
    }
    if p.at_contextual_kw("where") {
        refuse_limit(p, end);
        return true;
    }
    let is_said = p.said_at_cursor();
    let from = p.checkpoint();
    let err = p.start();
    skip_heritage(p, end);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(written) = p.span_since(from).filter(|_| !is_said) {
        p.error_at(S198::Extends {}, written);
    }
    true
}

/// Refuses the `where T is Comparable` at the cursor, up to the `end` behind it: only a function has one.
fn refuse_limit(p: &mut Parser<'_>, end: SyntaxKind) {
    let before = p.last_token_range().map(TextRange::end);
    let name = p.nth_range(1);
    let from = p.checkpoint();
    let err = p.start();
    skip_heritage(p, end);
    err.complete(p, SyntaxKind::ERROR);
    if let (Some(before), Some(written)) = (before, p.span_since(from)) {
        let message = S198::LimitElsewhere {
            name: p.quote(name),
        };
        let taken_out = TextRange::new(before, written.end());
        p.error_with_wider_fix(message, written, taken_out, "");
    }
}

/// The types whose fields, or whose functions, belong in a declaration too.
#[derive(Debug, Default)]
pub(crate) struct Bases(Vec<TextRange>);

impl Bases {
    pub(super) fn first(&self) -> Option<TextRange> {
        self.0.first().copied()
    }

    /// The advice to write the record `head`, `Props<T>`, with these `fields` and the ones that the
    /// types have. `export` is what stands before it: `export `, or nothing.
    pub(crate) fn record(
        &self,
        p: &Parser<'_>,
        export: &str,
        head: &str,
        mut fields: Vec<String>,
    ) -> Arg {
        let is_whole = self.0.is_empty();
        if !is_whole {
            fields.push(UNTOLD.to_owned());
        }
        let example = format!("{export}{}", record_example(head, &fields));
        if is_whole {
            written_in(NoteId::WriteType, example)
        } else {
            self.advice(p, NoteId::WithTheFieldsOf, example)
        }
    }

    /// The advice to write the interface `name` with the functions that the types have.
    pub(super) fn interface(&self, p: &Parser<'_>, export: &str, name: &str) -> Arg {
        let example = format!("{export}interface {name} {{ … }}");
        self.advice(p, NoteId::WithTheFunctionsOf, example)
    }

    /// The advice for the interface `name` where only the types tell whether they have fields:
    /// those belong in the record `head`.
    pub(super) fn record_or_interface(
        &self,
        p: &Parser<'_>,
        export: &str,
        head: &str,
        name: &str,
    ) -> Arg {
        let record = format!("{export}{}", record_example(head, &[UNTOLD.to_owned()]));
        let interface = format!("{export}interface {name} {{ … }}");
        let args = [
            Arg::Text(record.into()),
            self.names(p),
            Arg::Text(interface.into()),
        ];
        Arg::Note(NoteId::WithTheFieldsOrTheFunctionsOf, args.into())
    }

    fn advice(&self, p: &Parser<'_>, advice: NoteId, example: String) -> Arg {
        Arg::Note(advice, [Arg::Text(example.into()), self.names(p)].into())
    }

    /// `` `A`, `B` and `C` ``, up to as many of them as a message has room for.
    fn names(&self, p: &Parser<'_>) -> Arg {
        let [others @ .., last] = &*self.0 else {
            return Arg::Text("".into());
        };
        let last = quote_line(p, *last);
        if others.is_empty() {
            return quoted(last);
        }
        let others: Vec<_> = others
            .iter()
            .map(|name| p.text()[first_line_of(p.text(), *name)].to_owned())
            .collect();
        let others = Arg::Text(list_to_write(&others, "`, `").into());
        Arg::Note(NoteId::QuotedAnd, [others, last].into())
    }
}

/// Types that a `&` joins into one, as TypeScript does: `Base & { title: string }`.
#[derive(Debug, Default)]
pub(crate) struct JoinedTypes {
    /// The fields written out among them, in Laros, if a message can write each.
    pub(crate) fields: Vec<String>,
    /// The ones by name.
    pub(crate) named: Bases,
}

impl JoinedTypes {
    /// The ones at lookahead token `n`, when nothing else stands up to their line's end.
    pub(crate) fn at(p: &mut Parser<'_>, mut n: usize) -> Option<Self> {
        let mut named = Bases::default();
        // The first token in the braces of each that has no name.
        let mut unnamed = Vec::new();
        // The first may have a `&` before it, on a line of its own.
        if p.nth(n) == SyntaxKind::REFUSED_BIT_AND {
            n += 1;
        }
        loop {
            let start = p.nth_offset(n);
            let end = match p.nth(n) {
                SyntaxKind::L_BRACE => {
                    unnamed.push(n + 1);
                    end_of_brackets(p, start)?
                }
                SyntaxKind::NAME => {
                    let end = end_of_named_type(p, start)?;
                    named.0.push(range_usize(start, end));
                    end
                }
                _ => return None,
            };
            while p.nth(n) != SyntaxKind::EOF && p.nth_offset(n) < end {
                n += 1;
            }
            if p.nth(n) != SyntaxKind::REFUSED_BIT_AND {
                break;
            }
            n += 1;
        }
        if named.0.len() + unnamed.len() < 2 || !ends_line(p, n) {
            return None;
        }
        let fields = fields_of_all(p, &unnamed).unwrap_or_default();
        let has_some = !(fields.is_empty() && named.0.is_empty());
        has_some.then_some(Self { fields, named })
    }
}

/// The fields in the braces whose first tokens are these. `None` where something else stands in
/// some too, or a type that has to be declared first.
fn fields_of_all(p: &mut Parser<'_>, braces: &[usize]) -> Option<Vec<String>> {
    let mut all = Vec::new();
    for &first in braces {
        for field in fields_from(p, first)? {
            if field.declares {
                return None;
            }
            all.push(field.written);
        }
    }
    Some(all)
}

/// Where the type at byte `at` ends that a name and its type arguments are: `React.Ref<T>`.
fn end_of_named_type(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let mut name = code_at(p, at);
    let mut next = code_at(p, name.end);
    while next.kind == SyntaxKind::DOT {
        name = code_at(p, next.end);
        next = code_at(p, name.end);
    }
    if next.kind == SyntaxKind::LT {
        return Some(close_of_type_args(p, next)?.end);
    }
    (name.kind == SyntaxKind::NAME).then_some(name.end)
}
