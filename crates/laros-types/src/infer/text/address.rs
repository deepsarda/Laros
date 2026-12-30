//! An address in quotes: a text where a `Link` is expected, like an `href` or the one of `redirect("/blog")`
//! (Language specification → Markup → Links). Whether a page is there depends on the project's routes, and isn't
//! asked here.

use laros_diagnostics::{Message, messages::T039};

use super::VALUE;

/// What's wrong with the address `text`, if it leads neither to a place in the app or on the page, nor to another
/// site.
pub(super) fn mistake_in_address(text: &str) -> Option<Message> {
    // A browser skips the white space in front of an address, and each line break and tab in it.
    let text = text.replace(['\t', '\n', '\r'], "");
    let address = text.trim_start_matches(|c: char| c <= ' ');
    if address.starts_with(['/', '#', '?']) {
        return None;
    }
    match scheme_of(address) {
        Some(scheme) if scheme.eq_ignore_ascii_case("javascript") => Some(T039::RunsCode {}.into()),
        Some(_) => None,
        None if address == VALUE => Some(T039::OneValue {}.into()),
        None => {
            let steps = address
                .split('/')
                .skip_while(|it| matches!(*it, "." | ".."));
            let path = Vec::from_iter(steps).join("/");
            let address = if address.is_empty() { "\"\"" } else { address };
            Some(
                T039::LeadsNowhere {
                    address,
                    path: path.as_str(),
                }
                .into(),
            )
        }
    }
}

/// The scheme that `address` starts with: the `mailto` of `mailto:hi@example.com`.
fn scheme_of(address: &str) -> Option<&str> {
    let (scheme, _) = address.split_once(':')?;
    let goes_on = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-');
    let is_one =
        scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.bytes().all(goes_on);
    is_one.then_some(scheme)
}
