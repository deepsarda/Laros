//! Where a `<` in the code a generator wrote opens type arguments and is no less-than (Markup →
//! Where a tag can start).

/// Whether the code ends in a `<` and a list of types, and what stands before the `<` is a value
/// but no name. With a `>` and a `(` after it, that's an error and never two comparisons, as in
/// `a() < Todo > (b)` (rule 3).
pub(super) fn ends_in_misplaced_types(code: &str) -> bool {
    code.rsplit_once('<')
        .is_some_and(|(value, types)| are_types(types) && !ends_in_a_name(value))
}

/// Where the type arguments end that `code` starts with after a type's name, if a name follows them
/// as in a constant's declaration and a lambda's parameter: right after the `>` of
/// `High < Low > b`.
pub(super) fn types_before_a_name(code: &str) -> Option<usize> {
    let (ty, rest) = code.split_once('<')?;
    let (types, name) = rest.split_once('>')?;
    let word = name.trim_start();
    let word = &word[..word.len() - word.trim_start_matches(is_in_a_name).len()];
    let is_declaration = could_be_a_type(ty) && are_types(types) && is_a_name(word);
    is_declaration.then_some(code.len() - name.len())
}

fn are_types(list: &str) -> bool {
    list.split(',').all(could_be_a_type)
}

/// Whether the code is a type by the way its name is spelled.
fn could_be_a_type(code: &str) -> bool {
    let name = code.trim().trim_end_matches('?');
    let is_spelled_so = name.starts_with(|c: char| c.is_ascii_uppercase())
        || ["string", "number", "boolean", "void", "never"].contains(&name);
    is_spelled_so && name.chars().all(|c| is_in_a_name(c) || c == '.')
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
    use super::{ends_in_misplaced_types, types_before_a_name};

    #[test]
    fn a_list_of_types_is_misplaced_after_a_value_that_is_no_name() {
        let misplaced = [
            "a() < Todo",
            "a()\n  < Plan.Pro ",
            "f(a[0] < Low, High",
            "5MB < number",
            "\"text\" < Todo?",
            "nothing < Todo",
        ];
        let fine = [
            "a() < b",
            "a() < Set()",
            "a() < low, High",
            "a() < Todo + 1",
            "a < Todo",
            "a.b < Todo",
            "Set < Todo",
            "a()",
        ];
        assert_eq!(misplaced.map(ends_in_misplaced_types), [true; 6]);
        assert_eq!(fine.map(ends_in_misplaced_types), [false; 8]);
    }

    #[test]
    fn type_arguments_with_a_name_after_them_start_a_declaration() {
        let end = |code: &'static str| types_before_a_name(code).map(|at| &code[..at]);
        assert_eq!(end("High < Low > b"), Some("High < Low >"));
        assert_eq!(
            end("Set<\n  Todo, Plan.Pro> item + 1"),
            Some("Set<\n  Todo, Plan.Pro>")
        );
        let values = [
            "High < task.priority",
            "High < low > b",
            "high < Low > b",
            "High < Low > (b)",
            "High < Low > 5",
            "High < Low > nothing",
            "High < Low >= b",
            "High < Low",
        ];
        assert_eq!(values.map(end), [None; 8]);
    }
}
