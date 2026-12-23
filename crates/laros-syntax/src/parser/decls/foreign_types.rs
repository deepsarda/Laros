//! A type as other languages write it: `int`, `Array<bool>`, `string[]`, `string | null`. A message
//! that writes out the type that's meant writes it as Laros does, so what it says to write is never
//! refused in turn.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::foreign_words::tokens;

/// What Laros calls the type another language calls `word`.
pub(crate) fn laros_name_of(word: &str) -> Option<&'static str> {
    match word {
        "int" | "integer" | "float" | "double" | "long" | "short" | "decimal" | "num" => {
            Some("number")
        }
        "str" | "char" => Some("string"),
        "bool" => Some("boolean"),
        _ => None,
    }
}

/// The type to write where `word` stands inside a written type, with `<` after it or not. A type of
/// any value is one Laros doesn't have, so a type that could be meant stands for it: `string`, as
/// where none is written.
pub fn laros_name_in_type(word: &str, takes_args: bool) -> Option<&'static str> {
    match word {
        "Array" | "ReadonlyArray" if takes_args => Some("List"),
        _ if takes_args => None,
        "Integer" | "Number" => Some("number"),
        "String" | "any" | "unknown" | "object" => Some("string"),
        "Boolean" => Some("boolean"),
        _ => laros_name_of(word),
    }
}

/// `written`, the text of a type, with Laros's name for each type that another language names in
/// it, at any depth: `Map<string, number>` for `Map<string, int>`. `None` if there's none.
pub(crate) fn names_in_laros(written: &str) -> Option<String> {
    let is_in_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut laros = String::new();
    let mut copied = 0;
    let mut rest = 0;
    while let Some(start) = written[rest..].find(is_in_word).map(|at| rest + at) {
        let len = written[start..].find(|c| !is_in_word(c));
        let end = len.map_or(written.len(), |len| start + len);
        rest = end;
        let after = written[end..].trim_start();
        if written[..start].ends_with('.') || after.starts_with('.') {
            continue; // a package's own type
        }
        if let Some(name) = laros_name_in_type(&written[start..end], after.starts_with('<')) {
            laros.push_str(&written[copied..start]);
            laros.push_str(name);
            copied = end;
        }
    }
    if copied == 0 {
        return None;
    }
    laros.push_str(&written[copied..]);
    Some(laros)
}

/// The type written `ty`, as it's written to allow `null`. A function's `?` stands outside
/// parentheses: the one in `(number) => string?` is its return type's.
pub(crate) fn allowing_null(ty: &str) -> String {
    if ty.starts_with('(') && ty.contains("=>") {
        format!("({ty})?")
    } else if ty.ends_with('?') {
        ty.to_owned()
    } else {
        format!("{ty}?")
    }
}

/// What TypeScript writes after a type and Laros around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Suffix {
    /// `[]`.
    List,
    /// `| null` or `| undefined`.
    OrNull,
    /// The `?` of `string[]?`, which Laros writes as well.
    Question,
}

impl Suffix {
    pub(super) const fn token_count(self) -> usize {
        match self {
            Self::List | Self::OrNull => 2,
            Self::Question => 1,
        }
    }
}

/// The suffix at lookahead token `n`, after a type, on its line.
pub(super) fn suffix_at(p: &mut Parser<'_>, n: usize) -> Option<Suffix> {
    if p.nth_break_before(n) {
        return None;
    }
    if p.nth(n) == SyntaxKind::QUESTION {
        return Some(Suffix::Question);
    }
    if p.nth_break_before(n + 1) {
        return None;
    }
    match (p.nth(n), p.nth(n + 1)) {
        (SyntaxKind::L_BRACKET, SyntaxKind::R_BRACKET) => Some(Suffix::List),
        (SyntaxKind::PIPE, SyntaxKind::KW_NULL) => Some(Suffix::OrNull),
        (SyntaxKind::PIPE, _) => p
            .nth_is_contextual_kw(n + 1, "undefined")
            .then_some(Suffix::OrNull),
        _ => None,
    }
}

/// How many tokens what's written after a type at lookahead token `n` takes, if anything is: `[]`,
/// `| null` or `?`.
pub(crate) fn type_suffix_at(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    suffix_at(p, n).map(Suffix::token_count)
}

/// A type with its suffixes, as Laros writes it.
#[derive(Debug)]
pub(super) struct SuffixedType {
    lists: usize,
    base: String,
    after: String,
    nullable: bool,
}

impl SuffixedType {
    /// The type whose text without its suffixes is `base`.
    pub(super) fn of(base: &str) -> Self {
        Self {
            lists: 0,
            base: names_in_laros(base).unwrap_or_else(|| base.to_owned()),
            after: String::new(),
            nullable: base.ends_with('?'),
        }
    }

    pub(super) fn push(&mut self, suffix: Suffix) {
        match suffix {
            Suffix::List => {
                self.lists += 1;
                self.after.push('>');
                self.nullable = false;
            }
            Suffix::OrNull | Suffix::Question if !self.nullable => {
                self.after.push('?');
                self.nullable = true;
            }
            Suffix::OrNull | Suffix::Question => {}
        }
    }

    pub(super) fn into_text(self) -> String {
        format!("{}{}{}", "List<".repeat(self.lists), self.base, self.after)
    }
}

/// The type at lookahead token `n`, however it's written, as Laros writes it, and the index after
/// it. Only for where nothing but a type goes: in code, a value can start the same way.
pub(super) fn type_at(p: &mut Parser<'_>, n: usize) -> Option<(usize, String)> {
    let mut end = match p.scan_type_lookahead(n) {
        Some(end) => end,
        None => scan_foreign_names(p, n)?,
    };
    let mut ty = SuffixedType::of(tokens(p, n, end - 1));
    while let Some(suffix) = suffix_at(p, end) {
        ty.push(suffix);
        end += suffix.token_count();
    }
    Some((end, ty.into_text()))
}

/// The index after a type with a name in it that no Laros type has, so that the usual scan refuses
/// it: `int`, or `Map<string, int>`.
pub(crate) fn scan_foreign_names(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    /// The most tokens looked at.
    const LONGEST: usize = 24;
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let word = p.nth_text(n);
    if p.nth(n + 1) != SyntaxKind::LT {
        return laros_name_in_type(word, false).map(|_| n + 1);
    }
    if !word.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let mut depth = 0usize;
    for at in n + 1..n + LONGEST {
        match p.nth(at) {
            SyntaxKind::LT => depth += 1,
            SyntaxKind::GT if depth == 1 => return Some(at + 1),
            SyntaxKind::GT => depth -= 1,
            SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_VOID
            | SyntaxKind::DOT
            | SyntaxKind::COMMA
            | SyntaxKind::QUESTION
            | SyntaxKind::L_BRACKET
            | SyntaxKind::R_BRACKET => {}
            _ => return None,
        }
    }
    None
}
