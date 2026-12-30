//! The texts that are one name of a list, like the `"button"` of an `AriaRole` and the
//! `"Asia/Kolkata"` of a `TimeZone`.

use laros_diagnostics::{Message, messages::T040, nearest_name};

const ROLES: &str = include_str!("roles.list");
const TIME_ZONES: &str = include_str!("time_zones.list");

/// The names in `list`, whose lines with a `#` in front say where it's from.
fn names(list: &str) -> impl Iterator<Item = &str> {
    let lines = list.lines().filter(|line| !line.starts_with('#'));
    lines.flat_map(str::split_whitespace)
}

/// What's wrong with `name`, which stands where an `AriaRole` goes.
pub(super) fn mistake_in_role(name: &str) -> Option<Message> {
    if names(ROLES).any(|role| role == name) {
        return None;
    }
    let near = nearest_name(name, names(ROLES));
    Some(near.map_or_else(
        || T040::NoRole { name }.into(),
        |near| T040::NearRole { name, near }.into(),
    ))
}

/// What's wrong with `name`, which stands where a time zone goes.
pub(super) fn mistake_in_zone(name: &str) -> Option<Message> {
    if names(TIME_ZONES).any(|zone| zone == name) {
        return None;
    }
    // The short names look like each other: whoever writes `PST` doesn't mean `EST`.
    let near = nearest_name(name, names(TIME_ZONES).filter(|zone| zone.contains('/')));
    Some(near.map_or_else(
        || T040::NoZone { name }.into(),
        |near| T040::NearZone { name, near }.into(),
    ))
}
