//! Formatted `laros explain` pages for `app.config.lr` settings from [`SETTINGS`].

use std::fmt::Write as _;

use super::{Default as SettingDefault, SETTINGS, SettingRow};

/// Formats matching `app.config.lr` setting rows from [`SETTINGS`].
///
/// Accepts either an unqualified setting name (e.g. `"publicUrl"`) or a block-qualified name
/// (e.g. `"cookies.sameSite"`).
#[must_use]
pub fn explain_setting(asked: &str) -> Option<String> {
    let qualified = asked.split_once('.');
    let matches: Vec<&SettingRow> = SETTINGS
        .iter()
        .filter(|row| match qualified {
            Some((block, name)) => row.block == block && row.name == name,
            None => row.name == asked,
        })
        .collect();

    if matches.is_empty() {
        return None;
    }

    let mut sections = Vec::with_capacity(matches.len());
    for row in matches {
        sections.push(format_setting(row));
    }
    Some(sections.join("\n\n"))
}

fn format_setting(row: &SettingRow) -> String {
    let mut out = String::new();
    let heading = if row.block == "config" {
        row.name.to_owned()
    } else {
        format!("{}.{}", row.block, row.name)
    };
    let status = if row.is_later() {
        " (not built yet)"
    } else {
        ""
    };
    let _ = writeln!(out, "{heading}{status}: {}", row.about);
    let _ = writeln!(out, "Takes: {}.", row.takes.words(row.env));

    let default = match row.default {
        SettingDefault::Required => String::from("required"),
        SettingDefault::Leading => String::from("required (first argument, unnamed)"),
        SettingDefault::Is(value) => format!("`{value}`"),
        SettingDefault::Nothing => String::from("none"),
    };
    let _ = writeln!(out, "Default: {default}.");

    if let Some(env) = row.env {
        let _ = writeln!(out, "Env: `{env}`.");
    }
    let _ = writeln!(out, "\n  {}", row.example);
    if !row.elsewhere.is_empty() {
        let _ = writeln!(out, "\nAlso called: {}.", row.elsewhere.join(", "));
    }
    out.trim_end().to_owned()
}
