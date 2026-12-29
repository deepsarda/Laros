//! What each setting takes, with its limits: every value of [`super::each_setting`] is tried.

use laros_diagnostics::messages::{G003, G005};
use laros_hir::{SETTINGS as SETTINGS_TABLE, SettingDefault, SettingRow};

use super::BESIDE;
use super::each_setting::{CUSTOM, SETTINGS};
use crate::{Expected, compare, error};

/// Around each setting: what its values name.
const AROUND: &str = r#"
import appIcon from "./app-icon.png"
import tailwindcss from "@tailwindcss/vite"
import { host, address } from "~/lib/hosts"
config {
  §
  env {
    public string siteUrl
    public string pushKey
    @masked string key
    string apiHost
    number serverPort
    Percent share = 10pct
    LogLevel level = Info
  }
}
"#;

/// One setting of [`SETTINGS`], with the lines of each word below it.
pub(super) struct Row<'t> {
    written: &'t str,
    lines: Vec<(&'t str, &'t str)>,
}

impl<'t> Row<'t> {
    fn read(text: &'t str) -> Self {
        let mut lines = text.lines();
        let written = lines.next().expect("a setting");
        let lines = lines.map(|line| line.trim().split_once(' ').expect("a word and its text"));
        Self {
            written,
            lines: lines.collect(),
        }
    }

    fn all(&self, word: &'static str) -> impl Iterator<Item = &'t str> {
        self.lines
            .iter()
            .filter(move |(w, _)| *w == word)
            .map(|(_, text)| *text)
    }

    fn one(&self, word: &'static str) -> &'t str {
        let found = self.all(word).next();
        found.unwrap_or_else(|| panic!("`{}` has no `{word}`", self.written))
    }

    /// The word before the value, `keptPages: §` or `Bearer(§`.
    fn name(&self) -> &'t str {
        let before = self.written.split('§').next().unwrap_or_default();
        let before = before.trim_end_matches([':', ' ', '(', '"']);
        before.rsplit([' ', '(', '"']).next().unwrap_or_default()
    }

    /// The setting with the first value it takes.
    pub(super) fn with_a_right_value(&self) -> String {
        let value = self.one("right").split(" | ").next().unwrap_or_default();
        self.written.replace('§', value)
    }

    pub(super) fn example(&self) -> &'t str {
        match self.one("like") {
            "CUSTOM" => CUSTOM,
            example => example,
        }
    }

    /// The error of a value from a line of `word`, which `fixed` is what to write for.
    fn wrong_value(&self, word: &str, fixed: Option<&str>) -> Expected {
        let name = self.name();
        match (word, fixed) {
            ("secret", _) => error(G003::Secret {}),
            ("public", _) => error(G003::PublicKey { name }),
            ("picture", _) => error(G003::Picture { name }),
            (_, Some(value)) => error(G003::InQuotes { name, value }).rewritten_as(value),
            _ => error(G003::Value {
                name,
                takes: self.one("takes"),
                example: self.example(),
            }),
        }
    }

    /// What differs when `value`, marked where it's wrong, is written for the setting.
    fn difference(&self, value: &str, expected: &[Expected]) -> Option<String> {
        let config = AROUND.replace('§', &self.written.replace('§', value));
        let mut files = BESIDE.to_vec();
        files.push(("app.config.lr", &config));
        let (found, expected) = compare(&files, expected);
        let written = self.written;
        (found != expected).then(|| {
            format!("{written}\n  {value}\n  found:    {found:?}\n  expected: {expected:?}")
        })
    }
}

pub(super) fn rows() -> impl Iterator<Item = Row<'static>> {
    SETTINGS.trim().split("\n\n").map(Row::read)
}

#[track_caller]
fn assert_none(differences: impl Iterator<Item = String>) {
    let differences: Vec<String> = differences.collect();
    assert!(differences.is_empty(), "{}", differences.join("\n\n"));
}

#[test]
fn each_value_that_a_setting_takes_has_no_error_up_to_its_limits() {
    assert_none(rows().flat_map(|row| {
        let right = row.all("right").flat_map(|values| values.split(" | "));
        let differences = right.filter_map(|value| row.difference(value, &[]));
        differences.collect::<Vec<_>>()
    }));
}

/// Each value from a line of one of `words` is one error, and none once its quick fix is made.
#[track_caller]
fn assert_wrong(words: &[&'static str]) {
    assert_none(rows().flat_map(|row| {
        let wrong = words.iter().copied();
        let wrong = wrong.flat_map(|word| row.all(word).map(move |values| (word, values)));
        let wrong = wrong.flat_map(|(word, values)| values.split(" | ").map(move |it| (word, it)));
        let differences = wrong.filter_map(|(word, value)| {
            let (value, fixed) = match value.split_once(" => ") {
                Some((value, fixed)) => (value, Some(fixed)),
                None => (value, None),
            };
            let whole = format!("«{value}»");
            let marked = if value.contains('«') { value } else { &whole };
            row.difference(marked, &[row.wrong_value(word, fixed)])
                .or_else(|| row.difference(fixed?, &[]))
        });
        differences.collect::<Vec<_>>()
    }));
}

#[test]
fn each_value_that_a_setting_does_not_take_is_one_error_that_says_what_it_takes() {
    assert_wrong(&["wrong", "secret", "public", "picture"]);
}

/// "A setting is a value, not code … No call, no other name from another file" (Guide → Rules for the
/// config file). `vite { }` takes both.
#[test]
fn code_where_a_setting_takes_a_value_is_one_error_that_says_what_it_takes() {
    assert_wrong(&["code"]);
}

/// "Every other setting is read when you build, so it's written out. `env` there is a compile error,
/// for a `public` variable too" (Guide → Rules for the config file).
#[test]
fn a_variable_is_an_error_for_each_setting_that_is_read_when_you_build() {
    assert_none(rows().filter_map(|row| {
        let takes_one = row.all("right").any(|values| values.contains("env."));
        if takes_one || row.all("env").next().is_some() {
            return None;
        }
        let e = error(G005 {
            name: row.name(),
            example: row.example(),
        });
        row.difference("«env.siteUrl»", &[e])
    }));
}

/// What stands inside a setting's block or call counts too, when a row writes it or takes it.
#[test]
fn each_setting_of_this_version_is_tried() {
    let has = |text: &str, setting: &SettingRow| {
        if setting.block == "config" {
            return text.split([':', ' ']).next() == Some(setting.name);
        }
        let opened = ["(", " { "].map(|open| format!("{}{open}", setting.block));
        let inside = opened
            .iter()
            .find_map(|opened| Some(text.split_once(opened)?.1));
        inside.is_some_and(|inside| {
            if setting.default == SettingDefault::Leading {
                return inside.starts_with('§');
            }
            let mut words = inside.split(' ');
            words.any(|word| word.strip_suffix(':') == Some(setting.name))
        })
    };
    let is_tried = |setting: &SettingRow| {
        rows().any(|row| {
            let mut texts = row.all("right").chain([row.written]);
            texts.any(|text| has(text, setting))
        })
    };
    let of_this_version = SETTINGS_TABLE.iter().filter(|setting| !setting.is_later());
    let not_tried = of_this_version.filter(|setting| !is_tried(setting));
    let not_tried: Vec<_> = not_tried.map(|it| (it.block, it.name)).collect();
    // What stands in `env` is a variable, and `variables.rs` tries those.
    assert_eq!(not_tried, [("config", "env")]);
}
