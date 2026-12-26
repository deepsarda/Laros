//! A type that allows `null` as Python and Scala write it: `str | None` and `Optional[str]`, which
//! are `string?`.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::Ahead;
use crate::parser::expr::is_type_of_file;

/// Makes of `tokens`, a type's, what TypeScript has for the same: a `null` of each `None` that a `|`
/// joins to a type, and `(T)??` of `Optional[T]`. A case of a union may be called `None` too, but no
/// case is a type.
pub(super) fn read_optional(p: &Parser<'_>, tokens: &mut Vec<Ahead>) {
    let is_foreign = |token: &Ahead, is_meant: fn(&str) -> bool| {
        let name = &p.text()[token.start..token.end];
        token.kind == SyntaxKind::NAME && is_meant(name) && !is_type_of_file(p, name)
    };
    let kind = |tokens: &[Ahead], n: usize| tokens.get(n).map(|token| token.kind);
    for n in 0..tokens.len() {
        let before = n.checked_sub(1).and_then(|n| kind(tokens, n));
        let after = kind(tokens, n + 1);
        let is_joined = match (before, after) {
            (Some(SyntaxKind::PIPE), after) => {
                !matches!(after, Some(SyntaxKind::DOT | SyntaxKind::LT))
            }
            (before, after) => after == Some(SyntaxKind::PIPE) && before != Some(SyntaxKind::DOT),
        };
        if is_joined && is_foreign(&tokens[n], |name| name == "None") {
            tokens[n].kind = SyntaxKind::KW_NULL;
        }
    }
    if !tokens
        .iter()
        .any(|token| is_foreign(token, is_optional_type))
    {
        return;
    }
    let mut read = Vec::with_capacity(tokens.len());
    // For each bracket that's open, whether it's the one of an `Optional`.
    let mut open = Vec::new();
    for (n, &token) in tokens.iter().enumerate() {
        let word = read.last().copied();
        match token.kind {
            SyntaxKind::L_BRACKET => {
                // `Optional[]` is a list, as TypeScript writes one.
                let takes_type = kind(tokens, n + 1) != Some(SyntaxKind::R_BRACKET);
                let word = word.filter(|word| takes_type && is_foreign(word, is_optional_type));
                open.push(word.is_some());
                if let Some(word) = word {
                    read.pop();
                    read.push(Ahead {
                        kind: SyntaxKind::L_PAREN,
                        end: token.end,
                        ..word
                    });
                    continue;
                }
            }
            SyntaxKind::R_BRACKET if open.pop() == Some(true) => {
                // A `??` rather than a `?`, as Laros writes the type another way.
                for kind in [SyntaxKind::R_PAREN, SyntaxKind::QUESTION_QUESTION] {
                    read.push(Ahead { kind, ..token });
                }
                continue;
            }
            _ => {}
        }
        read.push(token);
    }
    *tokens = read;
}

/// The word for a type or nothing, `Optional[str]`, which takes the type in brackets.
fn is_optional_type(word: &str) -> bool {
    matches!(word, "Optional" | "Option")
}
