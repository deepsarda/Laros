//! The declarations a message writes out for a type that needs one.

/// The most parts a message writes out: a `…` stands for more.
pub(crate) const MOST_PARTS: usize = 4;

/// `union Color = Red | Green`, or two cases that stand for any.
pub(crate) fn union_example(name: &str, cases: &[String]) -> String {
    if cases.is_empty() {
        return format!("union {name} = First | Second");
    }
    format!("union {name} = {}", first_of(cases, " | "))
}

/// `record Size { number width; number height }`.
pub(crate) fn record_example(name: &str, fields: &[String]) -> String {
    format!("record {name} {{ {} }}", first_of(fields, "; "))
}

fn first_of(parts: &[String], between: &str) -> String {
    let mut written = parts[..parts.len().min(MOST_PARTS)].join(between);
    if parts.len() > MOST_PARTS {
        written.push_str(between);
        written.push('…');
    }
    written
}
