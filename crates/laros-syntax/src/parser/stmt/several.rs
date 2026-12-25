//! Several names in one declaration, as other languages let it: `let a = 1, b = 2` in JavaScript,
//! `int a = 1, b = 2` in Java, C# and C (Language specification → Declarations → The order of
//! parts). In Laros each has a declaration of its own, so the one error writes out one for each
//! name.
//!
//! What stands before the names tells how that's seen. Another language's word or type is no
//! declaration of Laros's, so what follows it is [read ahead](Several). After a type of Laros's
//! the first name is declared as ever, and [a `,` after it](First::has_others) tells: no text that
//! is right is read ahead.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, MessageLine, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::{range_usize, starts_hole};
use crate::name_case::name_of_value;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::expect_expr_after;
use crate::parser::foreign::{
    After, Form, Pair, TypeAt, Word, at_foreign_null, is_declaring_word, is_foreign_null,
    parse_type_as_error, words_before,
};
use crate::parser::parts::{
    after_type, end_of_value, is_type_of_file, skip_type, type_of_field, type_with_any_left_out,
};
use crate::parser::stmt::foreign_call::{
    StartingValue, foreign_value_of, form_of, parse_value_of, value_in_laros_at,
};
use crate::parser::stmt::{ValueSite, ends_line, junk, starting_value_example};
use crate::parser::{Checkpoint, CompletedMarker, Parser, decls};

/// A name that's declared, with what TypeScript writes after it, read ahead.
#[derive(Debug, Clone, Copy)]
pub(super) struct Item<'a> {
    pub(super) name: TextRange,
    pub(super) ty: Option<&'a str>,
    /// The first token of its value.
    pub(super) value: Option<Ahead>,
    /// What follows its type, where it has no value.
    after_type: Ahead,
}

/// The name at byte `at`, with its type and its value. `None` where something else stands there.
pub(super) fn item_at<'a>(p: &mut Parser<'a>, at: usize) -> Option<Item<'a>> {
    let name = code_at(p, at);
    if name.kind != SyntaxKind::NAME {
        return None;
    }
    let mut after = code_at(p, name.end);
    let mut ty = None;
    if after.kind == SyntaxKind::COLON {
        let start = after.end;
        after = after_type(p, start);
        ty = Some(p.text()[start..after.start].trim());
    }
    Some(Item {
        name: range_usize(name.start, name.end),
        ty,
        value: (after.kind == SyntaxKind::EQ).then(|| code_at(p, after.end)),
        after_type: after,
    })
}

/// The item after `item`, when a `,` and another name follow it.
fn item_after<'a>(p: &mut Parser<'a>, item: Item<'a>) -> Option<Item<'a>> {
    let comma = match item.value {
        Some(value) => value_from(p, value).1,
        None => item.after_type,
    };
    (comma.kind == SyntaxKind::COMMA)
        .then(|| item_after_comma(p, comma.end))
        .flatten()
}

/// The name to declare that byte `at` stands before, after a `,`.
fn item_after_comma<'a>(p: &mut Parser<'a>, at: usize) -> Option<Item<'a>> {
    let next = item_at(p, at)?;
    // In `@{number a = 1, b}` the last name is the value to insert.
    if next.value.is_none() && is_in_insertion(p) {
        return None;
    }
    let is_item = next.value.is_some()
        || next.after_type.starts_another(SyntaxKind::NAME)
        || matches!(
            next.after_type.kind,
            SyntaxKind::COMMA | SyntaxKind::SEMI | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
    is_item.then_some(next)
}

/// Whether the declaration at the cursor, in Laros's order, has several names: `number a = 1, b`.
pub(crate) fn declares_several(p: &mut Parser<'_>) -> bool {
    if junk::at_text_line(p) && !at_type_of_file(p) {
        return false;
    }
    let ty = usize::from(p.at(SyntaxKind::KW_MUT));
    let Some(name) = p.scan_type_lookahead(ty) else {
        return false;
    };
    let at = p.nth_offset(name);
    let first = item_at(p, at);
    first.and_then(|first| item_after(p, first)).is_some()
}

/// Whether the cursor stands straight in an `@{ }`.
fn is_in_insertion(p: &Parser<'_>) -> bool {
    let brackets = p.nest.iter().rev().find(|open| open.nest.close().is_some());
    brackets.is_some_and(|open| starts_hole(p.text()[open.at].as_bytes()))
}

/// The value of a statement that starts with `first`, and the token after it: the statement goes on
/// there with a `,`, or ends.
fn value_from(p: &mut Parser<'_>, first: Ahead) -> (TextRange, Ahead) {
    let end = end_of_value(p, first);
    (range_usize(first.start, end.last), end.next)
}

/// Whether the names from lookahead token `name` on, with a `,` between them, are all that the
/// statement at the cursor holds, up to one with a value: `a`, `a, b` and `a, b = 1`. A line of text
/// goes on with words.
pub(super) fn has_names_alone(p: &mut Parser<'_>, mut name: usize) -> bool {
    let before = p.last_token_range();
    if is_arrow(p, before) {
        return false;
    }
    loop {
        let is_value = p.nth(name) == SyntaxKind::NAME
            && p.nth_text(name)
                .starts_with(|c: char| c.is_ascii_lowercase());
        match p.nth(name + 1) {
            _ if !is_value => return false,
            SyntaxKind::EQ => return true,
            SyntaxKind::COMMA => name += 2,
            _ => return ends_line(p, name + 1),
        }
    }
}

/// Whether `Todo a` or `Todo a, b` stands at the cursor, with a type that the file declares or
/// imports. With any other name it's a line of text, as `Hello there` is. The `b` may stand below a
/// line that ends a body for the second parse, as [`Shared::parse_others`] reads it.
pub(super) fn at_type_of_file(p: &mut Parser<'_>) -> bool {
    let suspects = std::mem::take(&mut p.open_suspects);
    let has_names = has_names_alone(p, 1);
    p.open_suspects = suspects;
    let name = p.current_range();
    p.at(SyntaxKind::NAME) && has_names && is_type_of_file(p, name)
}

/// What each of the names has before it in Laros.
#[derive(Debug, Clone, Copy)]
struct Shared<'a> {
    /// `export `, or `expose `, for ones that the file shares.
    prefix: &'static str,
    /// The words before the type, like `mut `.
    words: &'static str,
    /// The type that's written before the first name.
    ty: Option<&'a str>,
}

/// Several names that the declaration at the cursor has, read ahead.
#[derive(Debug, Clone, Copy)]
pub(super) struct Several<'a> {
    shared: Shared<'a>,
    /// The `let`, `const` or `var` that declares them, if one does.
    word: Option<TextRange>,
    /// The type before the first name, if one stands there.
    ty: Option<TypeAt>,
    /// The first name's lookahead token.
    name: usize,
    first: Item<'a>,
    second: Item<'a>,
}

/// The names that the `const`, `let` or `var` at the cursor declares, if there's more than one.
pub(super) fn several_at<'a>(p: &mut Parser<'a>, site: ValueSite) -> Option<Several<'a>> {
    if !is_declaring_word(p, 0) || p.nth(1) != SyntaxKind::NAME {
        return None;
    }
    let words = words_for(p, site);
    let word = p.current_range();
    several_from(p, words, Some(word), None, 1)
}

/// What stands before the type of what the `const`, `let` or `var` at the cursor declares. A file's top
/// level holds only constants.
pub(super) fn words_for(p: &mut Parser<'_>, site: ValueSite) -> &'static str {
    if site == ValueSite::Body && p.current_text() != "const" {
        "mut "
    } else {
        ""
    }
}

/// The names that `pair`, at the cursor and out of Laros's order or with another language's type,
/// declares, if there's more than one.
pub(super) fn several_of<'a>(p: &mut Parser<'a>, pair: Pair) -> Option<Several<'a>> {
    let ty = pair.ty.filter(|ty| ty.form != Form::Void)?;
    let before = p.last_token_range();
    if !matches!(pair.after, After::Value | After::Other) || is_arrow(p, before) {
        return None;
    }
    let word = (0..pair.words).find(|&n| pair.word(p, n) == Some(Word::Declares));
    let word = word.map(|n| p.nth_range(n));
    let words = words_before(p, pair);
    several_from(p, words, word, Some(ty), pair.name)
}

/// The names from lookahead token `name` on, after what the rest says, if there's more than one.
fn several_from<'a>(
    p: &mut Parser<'a>,
    words: &'static str,
    word: Option<TextRange>,
    ty: Option<TypeAt>,
    name: usize,
) -> Option<Several<'a>> {
    let at = p.nth_offset(name);
    let first = item_at(p, at)?;
    let second = item_after(p, first)?;
    let before = p.last_token_range();
    let shared = Shared {
        prefix: prefix_of(p, before),
        words,
        ty: ty.map(|ty| {
            let written = ty.range(p);
            &p.text()[written]
        }),
    };
    Some(Several {
        shared,
        word,
        ty,
        name,
        first,
        second,
    })
}

/// Whether the token at `before`, the last one read, is the `=>` of a `match`'s arm, which ends at
/// its `,`.
fn is_arrow(p: &Parser<'_>, before: Option<TextRange>) -> bool {
    before.is_some_and(|before| &p.text()[before] == "=>")
}

/// The word at `before`, the last token read, that shares the declaration after it.
fn prefix_of(p: &Parser<'_>, before: Option<TextRange>) -> &'static str {
    match before.map(|before| &p.text()[before]) {
        Some("export") => "export ",
        Some("expose") => "expose ",
        _ => "",
    }
}

/// Reads the names at the cursor into the error node open around it, with one error over them all.
/// Each is declared.
pub(super) fn parse_several<'a>(p: &mut Parser<'a>, several: Several<'a>) {
    let Several { shared, ty, .. } = several;
    let word = several.word.map(|word| p.quote(word));
    let advice = shared.write_each(p, several.first, several.second);
    let from = p.checkpoint();
    for _ in 0..ty.map_or(several.name, |ty| ty.start) {
        p.bump();
    }
    if let Some(ty) = ty {
        parse_type_as_error(p, ty);
        for _ in ty.end..several.name {
            p.bump(); // a `mut` out of its place
        }
    }
    shared.parse_item(p, several.first);
    shared.parse_others(p);
    if let Some(whole) = p.span_since(from) {
        match word {
            Some(word) => p.error_at(Code::S156, whole, [word, advice]),
            None => p.error_at(Code::S182, whole, [advice]),
        }
    }
}

/// A declaration in Laros's order that was read up to the cursor, with a type and a name.
#[derive(Debug, Clone, Copy)]
pub(super) struct First {
    /// The token before it.
    pub(super) before: Option<TextRange>,
    /// The words before its type, with a space after them.
    pub(super) words: &'static str,
    pub(super) ty: CompletedMarker,
    pub(super) written_ty: TextRange,
    pub(super) name: TextRange,
}

impl First {
    /// Whether another name to declare follows it, after a `,` at the cursor.
    pub(super) fn has_others(self, p: &mut Parser<'_>) -> bool {
        if !p.at(SyntaxKind::COMMA) || is_arrow(p, self.before) {
            return false;
        }
        let comma = p.current_range();
        item_after_comma(p, comma.end().into()).is_some()
    }

    /// The name, with its type and its value.
    fn item<'a>(self, p: &mut Parser<'a>) -> Option<Item<'a>> {
        let ty = &p.text()[self.written_ty];
        let item = item_at(p, self.name.start().into())?;
        Some(Item {
            ty: Some(ty),
            ..item
        })
    }

    /// Whether its value, read up to the cursor, is one of another language's that the error over
    /// [all the names](Self::has_others) writes in Laros: `undefined`, or `useRef(0)`.
    pub(super) fn has_foreign_value(self, p: &mut Parser<'_>) -> bool {
        if !self.has_others(p) {
            return false;
        }
        let Some(item) = self.item(p) else {
            return false;
        };
        if let Some(value) = foreign_value_of(p, item, self.words) {
            return form_of(p, &value).is_some();
        }
        item.value.is_some_and(|value| {
            is_foreign_null(&p.text()[value.start..value.end])
                && code_at(p, value.end).kind == SyntaxKind::COMMA
        })
    }

    /// Reads [the names after it](Self::has_others) into the error node open around it, with one
    /// error over them all, from `from` on. Its own type is part of that.
    pub(super) fn parse_others(self, p: &mut Parser<'_>, from: Checkpoint) {
        self.ty.restate(p, SyntaxKind::ERROR);
        let shared = Shared {
            prefix: prefix_of(p, self.before),
            words: self.words,
            ty: Some(&p.text()[self.written_ty]),
        };
        let comma = p.current_range();
        let first = self.item(p);
        let second = item_after_comma(p, comma.end().into());
        let advice = first
            .zip(second)
            .map(|(first, second)| shared.write_each(p, first, second));
        if let Some(changed) = first.and_then(|first| value_written_anew(p, first)) {
            p.cover(changed);
        }
        shared.parse_others(p);
        if let (Some(whole), Some(advice)) = (p.span_since(from), advice) {
            p.error_at(Code::S182, whole, [advice]);
        }
    }
}

impl<'a> Shared<'a> {
    /// `item`, with the type that all of them have.
    fn typed(self, item: Item<'a>) -> Item<'a> {
        Item {
            ty: item.ty.or(self.ty),
            ..item
        }
    }

    /// "Write a declaration for each", with the declaration of each name: `first`, `second` and
    /// the ones after that, or a `…` for those that a message has no room for.
    fn write_each(self, p: &mut Parser<'a>, first: Item<'a>, second: Item<'a>) -> Arg {
        const BETWEEN: &str = "`, `";
        let mut others = self.in_laros(p, first);
        let mut last = self.in_laros(p, second);
        let mut before = second;
        while let Some(item) = item_after(p, before) {
            let longer = [others.as_str(), last.as_str()].join(BETWEEN);
            if enough_to_show(&longer).chars().count() > MessageLine::Fix.most_chars() {
                decls::UNTOLD.clone_into(&mut last);
                break;
            }
            others = longer;
            last = self.in_laros(p, item);
            before = item;
        }
        let texts = [others, last].map(|text| Arg::Text(text.into()));
        Arg::Note(NoteId::WriteEachDeclaration, texts.into())
    }

    /// The function that `item` keeps, which is a declaration of its own in Laros. A type before
    /// the names is a value's.
    fn kept_function(self, p: &mut Parser<'a>, item: Item<'a>) -> Option<decls::ScriptFunction> {
        if self.ty.is_some() {
            return None;
        }
        decls::kept_function_at(p, item.name)
    }

    /// The declaration of `item` in Laros.
    fn in_laros(self, p: &mut Parser<'a>, item: Item<'a>) -> String {
        let item = self.typed(item);
        let Self { prefix, words, .. } = self;
        if let Some(function) = self.kept_function(p, item) {
            return format!("{prefix}{} {{ … }}", decls::header_of(p, &function));
        }
        let name = &name_of_value(&p.text()[item.name]);
        if let Some(value) = foreign_value_of(p, item, words) {
            return match form_of(p, &value) {
                Some(form) => form.written,
                None => format!("{prefix}{words}{0} {name} = {0}", decls::UNTOLD),
            };
        }
        if let Some(first) = item.value {
            let value = starting_value(p, item, first);
            return format!("{prefix}{words}{} {name} = {}", value.ty, value.text);
        }
        let (ty, or_null) = item
            .ty
            .and_then(|ty| type_of_field(p, ty, name).or_else(|| type_with_any_left_out(p, ty)))
            .unwrap_or_else(|| (decls::UNTOLD.to_owned(), String::new()));
        let start = starting_value_example(&ty, ty == or_null).unwrap_or(decls::UNTOLD);
        format!("{prefix}{words}{ty} {name} = {start}")
    }

    /// Reads each `,` at the cursor with the name after it. That one may stand on the line below,
    /// also where the second parse ends a body with no `{` at that line (Recovery, rule 4).
    fn parse_others(self, p: &mut Parser<'a>) {
        while p.at(SyntaxKind::COMMA) {
            let comma = p.current_range();
            let Some(item) = item_after_comma(p, comma.end().into()) else {
                break;
            };
            let suspects = p.open_suspects;
            if p.nth(1) == SyntaxKind::EOF {
                p.open_suspects = 0;
            }
            p.bump(); // `,`
            self.parse_item(p, item);
            p.open_suspects = suspects;
        }
    }

    /// Reads `item`, which stands at the cursor.
    fn parse_item(self, p: &mut Parser<'a>, item: Item<'a>) {
        let item = self.typed(item);
        if let Some(function) = self.kept_function(p, item) {
            let kept = p.start();
            let _ = decls::parse_kept_function(p, function);
            kept.complete(p, SyntaxKind::FUNCTION_DECL);
            return;
        }
        let value = p.start();
        if let Some(foreign) = foreign_value_of(p, item, self.words) {
            let copied = form_of(p, &foreign).and_then(|form| form.copied);
            parse_name_and_type(p);
            value.complete(p, SyntaxKind::VALUE_DECL);
            parse_value_of(p, foreign, copied);
            return;
        }
        let starting = item.value.map(|first| starting_value(p, item, first));
        parse_name_and_type(p);
        if starting.as_ref().is_some_and(|value| value.is_null) && at_foreign_null(p, 1) {
            p.bump(); // `=`
            let err = p.start();
            p.bump(); // the advice has a `null` for it
            err.complete(p, SyntaxKind::ERROR);
        } else if p.eat(SyntaxKind::EQ) {
            let _ = expect_expr_after(p, "=");
        }
        if let Some(copied) = starting.and_then(|value| value.copied) {
            p.cover(copied);
        }
        value.complete(p, SyntaxKind::VALUE_DECL);
    }
}

/// The value of `item`, where the advice writes it another way than it's written: `"x"` for `'x'`.
fn value_written_anew<'a>(p: &mut Parser<'a>, item: Item<'a>) -> Option<TextRange> {
    if let Some(value) = foreign_value_of(p, item, "") {
        return form_of(p, &value)?.copied;
    }
    let value = starting_value(p, item, item.value?);
    value
        .copied
        .filter(|&copied| p.text()[copied] != value.text)
}

/// The value of `item` that starts with `first`.
fn starting_value<'a>(p: &mut Parser<'a>, item: Item<'a>, first: Ahead) -> StartingValue {
    let (value, _) = value_from(p, first);
    value_in_laros_at(p, Some(value), item.ty, &p.text()[item.name])
}

/// Reads the name at the cursor, and the type that TypeScript writes after it, as an error node.
pub(super) fn parse_name_and_type(p: &mut Parser<'_>) {
    decls::parse_name_def(p);
    let ty = p.start();
    skip_type(p);
    ty.complete_unless_empty(p, SyntaxKind::ERROR);
}
