//! Where the parts of a function stand that's written as in JavaScript or TypeScript, read ahead of
//! the cursor. Its body isn't read, and where brackets close is kept, so asking again costs little.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{call_at, is_declaring_word};
use crate::parser::parts::{after_type, end_of_brackets, end_of_type};

/// A function as JavaScript or TypeScript writes one, by where its parts stand.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScriptFunction {
    pub(in crate::parser::decls) name: TextRange,
    /// Where the type of its constant starts: `const add: Add = …`.
    pub(in crate::parser::decls) constant_type: Option<usize>,
    /// The `<` of its type parameters.
    pub(in crate::parser::decls) type_params: Option<Ahead>,
    /// The `(` of its parameters, or its one parameter in `n => …` and `_ => …`.
    pub(in crate::parser::decls) params: Ahead,
    /// The type it returns, which stands after its parameters.
    pub(super) returns: Option<TextRange>,
    /// Where its header ends.
    pub(super) header_end: usize,
    /// The first token of its body, unless that's missing.
    pub(in crate::parser::decls) body: Option<Ahead>,
    /// Where the `useCallback(…)` around it ends.
    pub(in crate::parser::decls) callback_end: Option<usize>,
}

/// The function called `name`, whose parameters stand after its name. `None` where they're missing
/// or never closed.
pub(in crate::parser::decls) fn declared_at(
    p: &mut Parser<'_>,
    name: TextRange,
) -> Option<ScriptFunction> {
    let mut params = code_at(p, name.end().into());
    let type_params = (params.kind == SyntaxKind::LT).then_some(params);
    if let Some(open) = type_params {
        params = type_params_at(p, open)?.1;
    }
    if params.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let after = after_params(p, params)?;
    Some(ScriptFunction {
        name,
        constant_type: None,
        type_params,
        params,
        returns: after.returns,
        header_end: after.next.start,
        body: Some(after.next).filter(|body| body.kind == SyntaxKind::L_BRACE),
        callback_end: None,
    })
}

/// The function kept in the constant whose `const`, `let` or `var` is lookahead token `n`, when its
/// value starts as a lambda or a function does: `const add = (a, b) => a + b`. React's
/// `useCallback(…)` around one changes nothing.
pub(crate) fn constant_function_at(p: &mut Parser<'_>, n: usize) -> Option<ScriptFunction> {
    if !is_declaring_word(p, n) || p.nth(n + 1) != SyntaxKind::NAME {
        return None;
    }
    let name = p.nth_range(n + 1);
    kept_function_at(p, name)
}

/// The function that the constant called `name` keeps, when its value starts as one.
pub(crate) fn kept_function_at(p: &mut Parser<'_>, name: TextRange) -> Option<ScriptFunction> {
    let mut token = code_at(p, name.end().into());
    let constant_type = (token.kind == SyntaxKind::COLON).then_some(token.end);
    if let Some(ty) = constant_type {
        token = end_of_type(p, ty).next;
    }
    if token.kind != SyntaxKind::EQ {
        return None;
    }
    let callback =
        call_at(p, token.end).filter(|call| call.is_last && &p.text()[call.name] == "useCallback");
    let mut value = code_at(p, callback.map_or(token.end, |call| call.open.end));
    let next = code_at(p, value.end);
    let is_async = &p.text()[value.start..value.end] == "async";
    if is_async && next.kind != SyntaxKind::FAT_ARROW && !next.break_before {
        value = next;
    }
    let is_function = value.kind == SyntaxKind::KW_FUNCTION;
    if is_function {
        value = code_at(p, value.end);
        if value.kind == SyntaxKind::NAME {
            value = code_at(p, value.end);
        }
    }
    let type_params = (value.kind == SyntaxKind::LT).then_some(value);
    if let Some(open) = type_params {
        value = type_params_at(p, open)?.1;
    }
    let is_name_alone = matches!(value.kind, SyntaxKind::NAME | SyntaxKind::UNDERSCORE)
        && !is_function
        && type_params.is_none();
    if !is_name_alone && value.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let after = after_params(p, value)?;
    let header_end = match after.next.kind {
        SyntaxKind::FAT_ARROW => after.next.end,
        SyntaxKind::L_BRACE if !is_name_alone => after.next.start, // of a `function`
        _ => return None,
    };
    let body = code_at(p, header_end);
    Some(ScriptFunction {
        name,
        constant_type,
        type_params,
        params: value,
        returns: after.returns,
        header_end,
        body: Some(body).filter(|&body| !starts_no_body(p, body)),
        callback_end: callback.map(|call| call.end),
    })
}

/// Whether `token`, where a lambda's body goes, starts none: the text ends there, the brackets
/// around it do, or another declaration starts.
fn starts_no_body(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::EOF
        | SyntaxKind::SEMI
        | SyntaxKind::COMMA
        | SyntaxKind::R_PAREN
        | SyntaxKind::R_BRACKET
        | SyntaxKind::R_BRACE
        | SyntaxKind::KW_IMPORT
        | SyntaxKind::KW_EXPORT => true,
        SyntaxKind::KW_FUNCTION => token.break_before,
        SyntaxKind::NAME => {
            let next = code_at(p, token.end);
            match &p.text()[token.start..token.end] {
                "const" | "let" | "var" => matches!(
                    next.kind,
                    SyntaxKind::NAME | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
                ),
                "async" => token.break_before && next.kind == SyntaxKind::KW_FUNCTION,
                _ => false,
            }
        }
        _ => false,
    }
}

/// What follows a function's parameters.
#[derive(Debug, Clone, Copy)]
struct AfterParams {
    /// The type that TypeScript writes there.
    returns: Option<TextRange>,
    /// The token after it.
    next: Ahead,
}

/// What follows the parameters at `params`. `None` where they're never closed.
fn after_params(p: &mut Parser<'_>, params: Ahead) -> Option<AfterParams> {
    let in_parens = params.kind == SyntaxKind::L_PAREN;
    let end = if in_parens {
        end_of_brackets(p, params.start)?
    } else {
        params.end
    };
    let after = code_at(p, end);
    if after.kind != SyntaxKind::COLON || !in_parens {
        return Some(AfterParams {
            returns: None,
            next: after,
        });
    }
    let next = after_type(p, after.end);
    Some(AfterParams {
        returns: Some(range_usize(after.end, next.start)),
        next,
    })
}

/// Where the function ends that starts with `word`, if its body is closed.
pub(in crate::parser::decls) fn end_of_function(p: &mut Parser<'_>, word: Ahead) -> Option<usize> {
    let mut token = code_at(p, word.end);
    while token.kind != SyntaxKind::L_PAREN {
        let goes_on = !token.break_before
            && (matches!(
                token.kind,
                SyntaxKind::NAME | SyntaxKind::QUESTION | SyntaxKind::LT | SyntaxKind::GT
            ) || token.kind.is_reserved_keyword());
        if !goes_on {
            return None;
        }
        token = code_at(p, token.end);
    }
    let body = after_params(p, token)?.next;
    (body.kind == SyntaxKind::L_BRACE)
        .then(|| end_of_brackets(p, body.start))
        .flatten()
}

/// The names of the type parameters that open with `open`, and the token after them. Each may have
/// a bound or a default as in TypeScript: `<T extends Row, U = string>`.
fn type_params_at<'a>(p: &mut Parser<'a>, open: Ahead) -> Option<(Vec<&'a str>, Ahead)> {
    let mut names = Vec::new();
    let mut depth = 1usize;
    let mut before = SyntaxKind::COMMA;
    let mut token = code_at(p, open.end);
    loop {
        let mut end = token.end;
        match token.kind {
            SyntaxKind::GT if depth == 1 => return Some((names, code_at(p, token.end))),
            SyntaxKind::GT => depth -= 1,
            SyntaxKind::LT => depth += 1,
            SyntaxKind::NAME => {
                if depth == 1 && before == SyntaxKind::COMMA {
                    names.push(&p.text()[token.start..token.end]);
                }
            }
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => end = end_of_brackets(p, token.start)?,
            SyntaxKind::COMMA
            | SyntaxKind::DOT
            | SyntaxKind::PIPE
            | SyntaxKind::EQ
            | SyntaxKind::STRING_CLOSE
            | SyntaxKind::KW_NULL
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN => {}
            _ => return None,
        }
        before = token.kind;
        token = code_at(p, end);
    }
}

/// The type parameters of `function`, as Laros writes them: `<T, U>`, or nothing.
pub(in crate::parser::decls) fn type_params_of(
    p: &mut Parser<'_>,
    function: &ScriptFunction,
) -> String {
    let names = function
        .type_params
        .and_then(|open| type_params_at(p, open))
        .map(|(names, _)| names)
        .unwrap_or_default();
    if names.is_empty() {
        String::new()
    } else {
        format!("<{}>", names.join(", "))
    }
}
