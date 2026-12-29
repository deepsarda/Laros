//! Whether a text in quotes is what a setting takes: an address, a path, a language's tag.

use super::Takes;

/// Whether `takes` takes the text `text`.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "nothing else is written as a text in quotes"
)]
pub(super) fn text_fits(takes: Takes, text: &str) -> bool {
    match takes {
        Takes::Text | Takes::FilledText | Takes::Preset => true,
        Takes::TextUpTo(most) => text.chars().count() <= most,
        // A browser reads both `//` and `/\` as the start of another site's address.
        Takes::Path => text.starts_with('/') && !text[1..].starts_with(['/', '\\']),
        Takes::Link => text_fits(Takes::Path, text) || has_scheme(text),
        Takes::ProjectPath => stays_in_project(text),
        Takes::Address => text
            .strip_prefix("https://")
            .is_some_and(|rest| is_host(rest.strip_suffix('/').unwrap_or(rest))),
        Takes::Url => text
            .split_once("://")
            .is_some_and(|(_, rest)| !rest.is_empty() && !rest.contains(['?', '#', '@'])),
        Takes::StoreAddress => text.split_once("://").is_some_and(|(scheme, rest)| {
            !scheme.is_empty() && !rest.is_empty() && !rest.contains('@')
        }),
        Takes::Host(others) => {
            others.iter().any(|other| text.starts_with(other))
                || text
                    .split_once("://")
                    .is_some_and(|(_, rest)| is_host(rest.strip_prefix("*.").unwrap_or(rest)))
        }
        Takes::Contact => text.starts_with("mailto:") || text.starts_with("https://"),
        Takes::Language => {
            let mut parts = text.split('-');
            parts.next().is_some_and(|language| {
                (2..=3).contains(&language.len())
                    && language.bytes().all(|b| b.is_ascii_alphabetic())
            }) && parts.all(|part| {
                (1..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
            })
        }
        Takes::Colour => match text.strip_prefix('#') {
            Some(digits) => {
                matches!(digits.len(), 3 | 4 | 6 | 8)
                    && digits.bytes().all(|b| b.is_ascii_hexdigit())
            }
            None => text.starts_with(|c: char| c.is_ascii_alphabetic()),
        },
        _ => false,
    }
}

/// Whether `text` is what Laros writes without quotes for `takes`: the `3000` of `"3000"`, or a case.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "only these are offered without the quotes, where that's the whole fix"
)]
pub(super) fn fits_without_quotes(takes: Takes, text: &str) -> bool {
    match takes {
        Takes::Boolean => matches!(text, "true" | "false"),
        Takes::Whole(from, to) => text
            .parse()
            .is_ok_and(|n: u32| n >= from && to.is_none_or(|to| n <= to)),
        Takes::OneOf(cases) => cases.contains(&text),
        Takes::Or(one, other) => {
            fits_without_quotes(*one, text) || fits_without_quotes(*other, text)
        }
        _ => false,
    }
}

/// Whether `text` starts with a scheme, like `https:` or `mailto:`, and goes on after it.
fn has_scheme(text: &str) -> bool {
    text.split_once(':').is_some_and(|(scheme, rest)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
            && !rest.is_empty()
    })
}

/// Whether `host` is a host and maybe a port, with nothing after them.
fn is_host(host: &str) -> bool {
    host.starts_with(|c: char| c.is_alphanumeric() || c == '[')
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
}

/// Whether `path` starts at the project's root and never leaves it.
fn stays_in_project(path: &str) -> bool {
    let mut depth = 0_u32;
    !path.starts_with(['/', '\\'])
        && !path.contains(':')
        && path.split(['/', '\\']).all(|part| match part {
            ".." => depth.checked_sub(1).map(|up| depth = up).is_some(),
            "." | "" => true,
            _ => {
                depth += 1;
                true
            }
        })
}
