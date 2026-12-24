//! Reads the rows of a table of words from the parser's source, for a test to say that it has a case
//! for each: a `match` can't be gone through as an array can.

/// The strings in the function `name` of `source`, in the order they're written.
#[track_caller]
pub(crate) fn strings_in<'a>(source: &'a str, name: &str) -> Vec<&'a str> {
    let (_, function) = source
        .split_once(&format!("fn {name}"))
        .unwrap_or_else(|| panic!("no function `{name}`"));
    let (body, _) = function.split_once("\n}\n").expect("the function's end");
    body.split('"').skip(1).step_by(2).collect()
}
