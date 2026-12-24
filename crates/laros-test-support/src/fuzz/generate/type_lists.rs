//! Where a `<` in the code a generator wrote opens type arguments and is no less-than (Markup →
//! Where a tag can start).

/// Whether the code ends in a `<` and a list of types, and what stands before the `<` is a value
/// but no name. With a `>` and a `(` after it, that's an error and never two comparisons, as in
/// `a() < Todo > (b)` (rule 3).
pub(super) fn ends_in_misplaced_types(code: &str) -> bool {
    code.rmatch_indices('<').any(|(at, open)| {
        let after = after_types(&code[at + open.len()..], after_type_argument);
        after.is_some_and(|after| after.is_empty()) && !ends_in_a_name(&code[..at])
    })
}

/// Whether the first thing in `code` that is no comment is a `(`.
pub(super) fn starts_with_a_parenthesis(code: &str) -> bool {
    after_trivia(code).starts_with('(')
}

/// Where the type arguments end that `code` starts with after a type's name, if a name follows them
/// as in a constant's declaration and a lambda's parameter: right after the `>` of
/// `High < Low > b`.
pub(super) fn types_before_a_name(code: &str) -> Option<usize> {
    let after = after_type(code)?;
    let end = code.len() - after.len();
    let word = after_trivia(after);
    let word = &word[..word.len() - word.trim_start_matches(is_in_a_name).len()];
    (code[..end].ends_with('>') && is_a_name(word)).then_some(end)
}

/// What follows the types that `code` starts with, each read by `one`, with a `,` between two of
/// them and maybe after the last.
fn after_types(code: &str, one: fn(&str) -> Option<&str>) -> Option<&str> {
    one(code).map(|after| after_more_types(after, one))
}

/// [`after_types`] of a list whose first type `code` follows.
fn after_more_types(mut code: &str, one: fn(&str) -> Option<&str>) -> &str {
    while let Some(after) = after_trivia(code).strip_prefix(',') {
        code = match one(after) {
            Some(next) => next,
            None => return after_trivia(after),
        };
    }
    after_trivia(code)
}

/// What follows the type argument that `code` starts with: `void` is one too, and no other type.
fn after_type_argument(code: &str) -> Option<&str> {
    after_void(code).or_else(|| after_type(code))
}

fn after_void(code: &str) -> Option<&str> {
    let after = after_trivia(code).strip_prefix("void")?;
    (!after.starts_with(is_in_a_name)).then_some(after)
}

/// What follows the type that `code` starts with, by the way its names are spelled: a name, dotted
/// or not, with type arguments or without; a function's type; or any type in parentheses. Each may
/// have a `?` behind it.
fn after_type(code: &str) -> Option<&str> {
    let code = after_trivia(code);
    let after = match code.strip_prefix('(') {
        Some(inside) => after_parentheses(inside)?,
        None => after_named_type(code)?,
    };
    Some(after_trivia(after).strip_prefix('?').unwrap_or(after))
}

/// What follows the function's type, or the type in parentheses, whose `(` stands before `inside`.
fn after_parentheses(inside: &str) -> Option<&str> {
    let after_first = after_type(inside);
    let is_one = after_first.is_some_and(|after| after_trivia(after).starts_with(')'));
    let after_all = match after_first {
        Some(after) => after_more_types(after, after_type),
        None => after_trivia(inside),
    };
    let after = after_all.strip_prefix(')')?;
    match after_trivia(after).strip_prefix("=>") {
        Some(result) => after_type_argument(result),
        None => is_one.then_some(after),
    }
}

fn after_named_type(code: &str) -> Option<&str> {
    let mut after = code.trim_start_matches(is_in_a_name);
    let mut name = &code[..code.len() - after.len()];
    while let Some(part) = after_trivia(after).strip_prefix('.').map(after_trivia) {
        after = part.trim_start_matches(is_in_a_name);
        name = &part[..part.len() - after.len()];
    }
    let is_type = name.starts_with(|c: char| c.is_ascii_uppercase())
        || ["string", "number", "boolean", "never"].contains(&name);
    if !is_type {
        return None;
    }
    match after_trivia(after).strip_prefix('<') {
        Some(list) => after_types(list, after_type_argument)?.strip_prefix('>'),
        None => Some(after),
    }
}

/// `code` without the white space and the comments that it starts with.
fn after_trivia(code: &str) -> &str {
    let mut code = code.trim_start();
    while code.starts_with("<!--") {
        let mut depth = 0;
        while let Some(c) = code.chars().next() {
            let mark = ["<!--", "-->"]
                .into_iter()
                .find(|mark| code.starts_with(mark));
            code = &code[mark.map_or(c.len_utf8(), str::len)..];
            depth += match mark {
                Some("<!--") => 1,
                Some(_) => -1,
                None => 0,
            };
            if depth == 0 {
                break;
            }
        }
        code = code.trim_start();
    }
    code
}

fn ends_in_a_name(code: &str) -> bool {
    let code = code.trim_end();
    is_a_name(&code[code.trim_end_matches(is_in_a_name).len()..])
}

/// Whether a word that a value starts or ends with is a name: no number and no keyword.
fn is_a_name(word: &str) -> bool {
    const KEYWORDS: &[&str] = &[
        "await", "false", "if", "match", "notFound", "nothing", "null", "self", "true",
    ];
    word.starts_with(|c: char| !c.is_numeric()) && !KEYWORDS.contains(&word)
}

fn is_in_a_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::{ends_in_misplaced_types, starts_with_a_parenthesis, types_before_a_name};

    /// Every form of a type that a value can be written as too, and those that hold one.
    const TYPES: [&str; 23] = [
        "Todo",
        "Plan.Pro ",
        "stripe.Page",
        "stripe\n  .checkout. Session",
        "Low, High",
        "number",
        "Todo?",
        "(Plan.Pro)",
        "((Pro))",
        "( ((Low?)) )?",
        "() => Pro",
        "(Low) => High",
        "(Low, High) => Plan.Pro",
        "(Low, (High)) => () => void",
        "((Low, High) => Pro)?",
        "Low, (Low, High) => Pro, (High)",
        "void",
        "Set<Low>",
        "Map<string, (Low) => List<High?>>?",
        "stripe.Page<Todo>",
        "Low,",
        "<!-- in between --> Low",
        "( <!-- outer <!-- inner --> \"a\" --> Low )\n",
    ];

    /// Values alone, though a type's name or its brackets stand in each.
    const VALUES: [&str; 16] = [
        "b",
        "Set()",
        "low, High",
        "Todo + 1",
        "(low)",
        "(Low, High)",
        "()",
        "(Low) + 1",
        "() => low",
        "(Low, high) => Pro",
        "(Todo a) => Pro",
        "Pro.low",
        "Set<low>",
        "Low High",
        "(void)",
        "\"Low\"",
    ];

    #[test]
    fn a_list_of_types_is_misplaced_after_a_value_that_is_no_name() {
        let values = [
            "a()", "a()\n ", "f(a[0]", "5MB", "\"text\"", "nothing", "css2\"\"",
        ];
        for value in values {
            for types in TYPES {
                let code = format!("{value} < {types}");
                assert!(ends_in_misplaced_types(&code), "{code:?}");
            }
            for other in VALUES {
                let code = format!("{value} < {other}");
                assert!(!ends_in_misplaced_types(&code), "{code:?}");
            }
        }
    }

    #[test]
    fn a_list_of_types_after_a_name_is_a_calls() {
        for code in ["a < Todo", "a.b < (Low) => High", "Set < Todo", "a()"] {
            assert!(!ends_in_misplaced_types(code), "{code:?}");
        }
    }

    #[test]
    fn a_comment_may_stand_before_a_parenthesis() {
        assert!(starts_with_a_parenthesis(" <!-- in between -->\n (a)"));
        assert!(!starts_with_a_parenthesis(" <!-- (a) --> b"));
    }

    #[test]
    fn type_arguments_with_a_name_after_them_start_a_declaration() {
        let end = |code: &'static str| types_before_a_name(code).map(|at| &code[..at]);
        assert_eq!(end("High < Low > b"), Some("High < Low >"));
        assert_eq!(
            end("Set<\n  Todo, Plan.Pro> item + 1"),
            Some("Set<\n  Todo, Plan.Pro>")
        );
        for types in TYPES {
            let declaration = format!("High < {types} > <!-- a --> b");
            let declared = format!("High < {types} >");
            assert_eq!(
                types_before_a_name(&declaration),
                Some(declared.len()),
                "{declaration:?}"
            );
        }
        for value in VALUES {
            let comparison = format!("High < {value} > b");
            assert_eq!(types_before_a_name(&comparison), None, "{comparison:?}");
        }
        assert_eq!(
            end("(Low) => High < Low > b"),
            Some("(Low) => High < Low >")
        );
        let values = [
            "High < task.priority",
            "high < Low > b",
            "High < Low > (b)",
            "High < Low > 5",
            "High < Low > nothing",
            "High < Low >= b",
            "High < Low",
        ];
        assert_eq!(values.map(end), [None; 7]);
    }
}
