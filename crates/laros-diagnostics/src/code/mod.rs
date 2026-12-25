//! Diagnostic codes: the code table's rows, severity settlement, and printing a code's message
//! and fix from its arguments.

use std::fmt;

use crate::text::{Source, fill};
use crate::{Arg, MessageLine, NoSource};

/// Severity declared on a [`CodeRow`]. Settled per command via [`Severity::settle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// Error in every command (cannot be silenced by `@allow`).
    Error,
    /// Warning in every command (lints with a name can be silenced by `@allow`).
    Warning,
    /// Warning in editor/`check`/`dev`/`test`; error in `laros build` (e.g. `todo()`).
    ErrorInBuild,
}

/// The command settling diagnostic severities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandKind {
    Check,
    Build,
    Dev,
    Lsp,
    Test,
}

/// Final settled severity shown to the user or evaluated by the lowering gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettledSeverity {
    Error,
    Warning,
}

impl Severity {
    /// Settles a diagnostic's severity for the given command.
    #[must_use]
    pub const fn settle(self, command: CommandKind) -> SettledSeverity {
        match (self, command) {
            (Self::Error, _) | (Self::ErrorInBuild, CommandKind::Build) => SettledSeverity::Error,
            (
                Self::Warning,
                CommandKind::Check
                | CommandKind::Build
                | CommandKind::Dev
                | CommandKind::Lsp
                | CommandKind::Test,
            )
            | (
                Self::ErrorInBuild,
                CommandKind::Check | CommandKind::Dev | CommandKind::Lsp | CommandKind::Test,
            ) => SettledSeverity::Warning,
        }
    }
}

impl SettledSeverity {
    /// Lowercase string label (`"error"` or `"warning"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }

    /// LSP numeric severity (`1` = Error, `2` = Warning).
    #[must_use]
    pub const fn lsp_code(self) -> u8 {
        match self {
            Self::Error => 1,
            Self::Warning => 2,
        }
    }
}

/// One row of the code table: a code's words and severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeRow {
    /// The area's letter, then three digits: `"H002"`.
    pub code: &'static str,
    pub severity: Severity,
    /// The name `@allow` and `laros explain` take, for a lint (and a few errors).
    pub lint: Option<&'static str>,
    /// The text names the merged count itself, so no `and N more` line is printed.
    pub count_in_text: bool,
    /// The first line, with a hole `{N}` for each argument.
    pub text: &'static str,
    /// What to do, with holes like the text's: a line for each thing that the reader could have meant,
    /// the likeliest first, and a `\n` between two.
    pub fix: &'static str,
    /// The end of the fix line when the nearest-name rule found a name, like
    /// ``"Did you mean `{1}`?"``: its one hole is the argument after the text's and the fix's,
    /// given only when a name was found. With none close enough, the line is left out
    /// (Compiler → 12. Diagnostics → A nearest name: every "Did you mean" line).
    pub near: Option<&'static str>,
    /// The page `laros explain` prints.
    pub explain: &'static str,
}

/// Declares the code table: the [`Code`] enum, [`Code::ALL`] in table order, each code's
/// [`CodeRow`] and its `codes.list` meaning, all from one row per code.
///
/// It's the last link of a chain: each area's file defines a macro that appends its rows to
/// the ones it's given and calls the next macro named, so the rows reach this one in table
/// order, after the `;`.
macro_rules! define_codes {
    (; $(
        $(#[$area:meta])*
        $code:ident {
            meaning: $meaning:literal,
            severity: $severity:ident,
            lint: $lint:expr,
            count_in_text: $count_in_text:literal,
            text: $text:literal,
            fix: $fix:literal,
            $(near: $near:literal,)?
            explain: $explain:literal $(,)?
        }
    )*) => {
        /// Every diagnostic code the compiler makes. A code never changes meaning and is never
        /// reused.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Code {
            $($code,)*
        }

        impl Code {
            /// Every code, in table order.
            pub const ALL: &'static [Self] = &[$(Self::$code,)*];

            /// This code's row of the code table.
            #[must_use]
            pub const fn row(self) -> $crate::CodeRow {
                match self {
                    $(Self::$code => $crate::CodeRow {
                        code: stringify!($code),
                        severity: $crate::Severity::$severity,
                        lint: $lint,
                        count_in_text: $count_in_text,
                        text: $text,
                        fix: $fix,
                        near: define_codes!(@near $($near)?),
                        explain: $explain,
                    },)*
                }
            }

            /// What this code means: its line in `codes.list`.
            #[must_use]
            pub const fn meaning(self) -> &'static str {
                match self {
                    $(Self::$code => $meaning,)*
                }
            }
        }
    };
    (@near) => { None };
    (@near $near:literal) => { Some($near) };
}

// The table's rows, one file per area (several for S), in table order. Each defines the macro
// that links it into the chain below.
#[macro_use]
mod syntax_s001_to_s046;
#[macro_use]
mod syntax_s047_to_s092;
#[macro_use]
mod syntax_s100_to_s119;
#[macro_use]
mod syntax_s120_to_s139;
#[macro_use]
mod syntax_s140_to_s149;
#[macro_use]
mod syntax_s150_to_s159;
#[macro_use]
mod syntax_s160_to_s169;
#[macro_use]
mod syntax_s170_to_s179;
#[macro_use]
mod syntax_s180_to_s189;
#[macro_use]
mod syntax_s190_to_s199;
#[macro_use]
mod files_and_names;
#[macro_use]
mod file_contents;
#[macro_use]
mod config;
#[macro_use]
mod markup;

syntax_codes_s001_to_s046! {
    syntax_codes_s047_to_s092, syntax_codes_s100_to_s119, syntax_codes_s120_to_s139,
    syntax_codes_s140_to_s149, syntax_codes_s150_to_s159, syntax_codes_s160_to_s169,
    syntax_codes_s170_to_s179, syntax_codes_s180_to_s189, syntax_codes_s190_to_s199,
    file_and_name_codes, file_content_codes, config_codes, markup_codes, define_codes ;
}

impl Code {
    /// The 4-character code (`"S001"`, `"H002"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.row().code
    }

    /// The message's first line, its holes filled from `args`, with no tree at hand: a quote
    /// prints as `…`. Placing a diagnostic prints its quotes through [`Code::message_in`].
    #[must_use]
    pub fn message(self, args: &[Arg]) -> String {
        self.message_in(args, &NoSource)
    }

    /// The message's first line, its holes filled from `args`, quotes printed from `source`.
    #[must_use]
    pub fn message_in(self, args: &[Arg], source: &dyn Source) -> String {
        fill(
            self.template(self.row().text, args),
            args,
            source,
            MessageLine::First,
        )
    }

    /// The fix line, its holes filled from `args`, with no tree at hand.
    #[must_use]
    pub fn fix(self, args: &[Arg]) -> String {
        self.fix_in(args, &NoSource)
    }

    /// The fix line, its holes filled from `args`, quotes printed from `source`, and ended by
    /// the row's nearest-name line when `args` holds the name it names.
    #[must_use]
    pub fn fix_in(self, args: &[Arg], source: &dyn Source) -> String {
        let row = self.row();
        let fix = fill(self.template(row.fix, args), args, source, MessageLine::Fix);
        match row.near {
            Some(near) if args.len() > self.arg_count() => {
                format!("{fix} {}", fill(near, args, source, MessageLine::Fix))
            }
            Some(_) | None => fix,
        }
    }

    /// The text that `args` fill: this code's own `text`, or, for a word of the
    /// [table](crate::words), nothing around what its row says. A code like `F034` has errors of both
    /// kinds.
    const fn template(self, text: &'static str, args: &[Arg]) -> &'static str {
        if matches!(args, [Arg::Word(..)]) {
            "{0}"
        } else {
            text
        }
    }

    /// How many arguments this code's message and fix take: one more than the highest
    /// `{N}` either template names (`{{` and `}}` are escaped braces, not placeholders). A row
    /// with a nearest-name line takes one more when a name was found.
    #[must_use]
    pub const fn arg_count(self) -> usize {
        let row = self.row();
        let text = template_arg_count(row.text.as_bytes());
        let fix = template_arg_count(row.fix.as_bytes());
        if text > fix { text } else { fix }
    }

    /// Checks, in debug builds, that `given` arguments fill exactly this code's
    /// placeholders, the nearest name included when its row has that line: a missing one
    /// would render as a literal `{N}`, and an extra one is text no one sees.
    pub fn debug_assert_arg_count(self, given: usize) {
        let count = self.arg_count();
        let near = self.row().near.is_some();
        debug_assert!(
            given == count || (near && given == count + 1),
            "{self} takes {count} arguments{}, and {given} were given",
            if near {
                " (one more with a nearest name)"
            } else {
                ""
            }
        );
    }
}

/// One more than the highest `{N}` in `template`, read the way `render_text` reads it.
const fn template_arg_count(template: &[u8]) -> usize {
    let mut count = 0;
    let mut i = 0;
    while i < template.len() {
        if template[i] == b'{' && i + 1 < template.len() && template[i + 1] == b'{' {
            i += 2;
            continue;
        }
        if template[i] == b'{' {
            let mut j = i + 1;
            let mut index = 0;
            while j < template.len() && template[j].is_ascii_digit() {
                index = index * 10 + (template[j] - b'0') as usize;
                j += 1;
            }
            if j > i + 1 && j < template.len() && template[j] == b'}' {
                if index + 1 > count {
                    count = index + 1;
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    count
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const VALID_AREAS: &[u8] = b"STRALDPHCFNGVX";

    #[test]
    fn codes_list_matches_code_table_exactly_with_no_duplicates() {
        let list_text = include_str!("../../codes.list");
        let mut active_in_list: Vec<&str> = Vec::new();
        let mut all_in_list: HashSet<&str> = HashSet::new();
        let mut meanings: Vec<(&str, &str)> = Vec::new();

        for (idx, raw) in list_text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let code = line
                .split_whitespace()
                .next()
                .unwrap_or_else(|| panic!("malformed codes.list line {}", idx + 1));
            assert_eq!(code.len(), 4, "code `{code}` must be 4 chars");
            let bytes = code.as_bytes();
            assert!(
                VALID_AREAS.contains(&bytes[0]),
                "code `{code}` has unknown area letter"
            );
            assert!(
                bytes[1..].iter().all(u8::is_ascii_digit),
                "code `{code}` must end in 3 ASCII digits"
            );
            assert!(
                all_in_list.insert(code),
                "duplicate code `{code}` in codes.list"
            );

            let is_retired = line.split_whitespace().last() == Some("retired");
            if !is_retired {
                active_in_list.push(code);
                let meaning = line[code.len()..].trim();
                meanings.push((code, meaning));
            }
        }

        for (&code, (listed, meaning)) in Code::ALL.iter().zip(&meanings) {
            assert_eq!(
                (code.as_str(), code.meaning()),
                (*listed, *meaning),
                "a code's meaning in the table must be its line in codes.list, unchanged"
            );
        }

        let mut active_in_enum: Vec<&str> = Vec::new();
        let mut seen_enum: HashSet<&str> = HashSet::new();
        let mut seen_lints: HashSet<&str> = HashSet::new();

        for &code in Code::ALL {
            let row = code.row();
            assert!(
                seen_enum.insert(row.code),
                "duplicate code `{}` in Code::ALL",
                row.code
            );
            if let Some(lint) = row.lint {
                assert!(
                    seen_lints.insert(lint),
                    "duplicate lint name `{lint}` in code table"
                );
            }
            assert!(!row.text.is_empty(), "empty text on {}", row.code);
            assert!(!row.fix.is_empty(), "empty fix on {}", row.code);
            assert!(!row.explain.is_empty(), "empty explain on {}", row.code);
            active_in_enum.push(row.code);
        }

        assert_eq!(
            active_in_enum, active_in_list,
            "Code::ALL and non-retired entries in codes.list must match 1:1 in order"
        );
    }

    /// The `{N}` holes of `template`, read independently of `template_arg_count`:
    /// `{{`/`}}` are escaped braces, and `{` followed by digits and `}` is a hole.
    fn holes(template: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut rest = template;
        while let Some(at) = rest.find('{') {
            let after = &rest[at + 1..];
            if let Some(escaped) = after.strip_prefix('{') {
                rest = escaped;
                continue;
            }
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            if !digits.is_empty() && after[digits.len()..].starts_with('}') {
                out.push(digits.parse().unwrap());
                rest = &after[digits.len() + 1..];
            } else {
                rest = after;
            }
        }
        out
    }

    #[test]
    fn every_code_uses_holes_numbered_contiguously_from_zero() {
        for &code in Code::ALL {
            let row = code.row();
            let mut used: Vec<usize> = holes(row.text);
            used.extend(holes(row.fix));
            used.sort_unstable();
            used.dedup();
            let expected: Vec<usize> = (0..code.arg_count()).collect();
            assert_eq!(
                used,
                expected,
                "{code}'s message and fix must use exactly the holes {{0}}..{{{}}}",
                code.arg_count()
            );
        }
    }

    #[test]
    fn arg_count_reads_the_highest_hole_of_message_or_fix() {
        let cases = [
            (Code::S019, 0),
            (Code::S031, 1),
            (Code::S034, 1),
            (Code::S035, 1),
            (Code::S022, 2),
            (Code::S002, 1),
            (Code::S021, 2),
            (Code::F010, 3),
            (Code::F015, 3),
            (Code::F020, 3),
            (Code::F014, 4),
            (Code::S018, 4),
            (Code::S025, 6),
        ];
        for (code, count) in cases {
            assert_eq!(code.arg_count(), count, "{code}");
        }
        assert_eq!(template_arg_count(b"no holes"), 0);
        assert_eq!(template_arg_count(b"{{0}} is escaped"), 0);
        assert_eq!(template_arg_count(b"{} {x} {1"), 0);
        assert_eq!(template_arg_count(b"{2} and {{ {0}"), 3);
        assert_eq!(template_arg_count(b"{10}"), 11);
    }

    #[test]
    fn every_code_renders_with_exactly_its_arg_count_and_leaves_no_hole() {
        for &code in Code::ALL {
            let row = code.row();
            let args: Vec<crate::Arg> = (0..code.arg_count())
                .map(|i| crate::Arg::Text(format!("ARG{i}").into()))
                .collect();
            code.debug_assert_arg_count(args.len());
            let text = crate::render_text(row.text, &args);
            let fix = crate::render_text(row.fix, &args);
            for i in 0..code.arg_count() {
                let filled = format!("ARG{i}");
                assert!(
                    text.contains(&filled) || fix.contains(&filled),
                    "{code}: argument {i} appears in neither its message nor its fix"
                );
            }
            for rendered in [&text, &fix] {
                assert!(
                    holes(rendered).is_empty(),
                    "{code} left a hole unfilled: {rendered:?}"
                );
            }
        }
    }

    /// The panic message of `code.debug_assert_arg_count(given)`, or `None` when it accepts
    /// `given`.
    #[cfg(debug_assertions)]
    fn arg_count_panic(code: Code, given: usize) -> Option<String> {
        std::panic::catch_unwind(|| code.debug_assert_arg_count(given))
            .err()
            .map(|caught| caught.downcast::<String>().map(|s| *s).unwrap_or_default())
    }

    #[test]
    #[cfg(debug_assertions)]
    fn a_wrong_arg_count_is_caught_in_debug_builds() {
        for &code in Code::ALL {
            let count = code.arg_count();
            let near = code.row().near.is_some();
            // A row with a nearest-name line takes one more argument when a name was found.
            let accepted: Vec<usize> = if near {
                vec![count, count + 1]
            } else {
                vec![count]
            };
            for &given in &accepted {
                assert_eq!(arg_count_panic(code, given), None, "{code} with {given}");
            }
            let too_many = accepted.last().copied().unwrap_or(count) + 1;
            for wrong in [Some(too_many), count.checked_sub(1)].into_iter().flatten() {
                let suffix = if near {
                    " (one more with a nearest name)"
                } else {
                    ""
                };
                assert_eq!(
                    arg_count_panic(code, wrong),
                    Some(format!(
                        "{code} takes {count} arguments{suffix}, and {wrong} were given"
                    )),
                );
            }
        }
    }

    #[test]
    fn the_rows_with_a_nearest_name_line_are_the_lookups_that_can_suggest_one() {
        let near: Vec<(Code, &str)> = Code::ALL
            .iter()
            .filter_map(|&code| code.row().near.map(|near| (code, near)))
            .collect();
        // F002: "Check the path. The folder holds todo-item.component.lr." (Modules → Imports,
        // under Where a file is found). F028: "It shares Todo and NewTodo. Did you mean Todo?"
        // (Modules → What a module shares). F007 and F034: a name found nowhere, in code or as
        // a type (Declarations → Scope, "no type named Ordr is declared or imported"); F034's {1}
        // is its fix, which may be Laros's own name for the type instead. F036: a
        // dotted type's first part, which names a module (Types → Writing types, rule 6). F038:
        // a `where` name, which is one of the function's own type parameters (Types → Generics,
        // rule 2).
        assert_eq!(
            near,
            vec![
                (Code::F002, "The folder holds {2}."),
                (Code::F007, "Did you mean `{1}`?"),
                (Code::F028, "Did you mean {3}?"),
                (Code::F034, "Did you mean {2}?"),
                (Code::F036, "Did you mean {1}?"),
                (Code::F038, "Did you mean {1}?"),
            ]
        );
    }

    #[test]
    fn severity_settlement_respects_command_kind() {
        for cmd in [
            CommandKind::Check,
            CommandKind::Build,
            CommandKind::Dev,
            CommandKind::Lsp,
            CommandKind::Test,
        ] {
            assert_eq!(Severity::Error.settle(cmd), SettledSeverity::Error);
            assert_eq!(Severity::Warning.settle(cmd), SettledSeverity::Warning);
        }

        assert_eq!(
            Severity::ErrorInBuild.settle(CommandKind::Build),
            SettledSeverity::Error
        );
        for cmd in [
            CommandKind::Check,
            CommandKind::Dev,
            CommandKind::Lsp,
            CommandKind::Test,
        ] {
            assert_eq!(Severity::ErrorInBuild.settle(cmd), SettledSeverity::Warning);
        }

        assert_eq!(SettledSeverity::Error.as_str(), "error");
        assert_eq!(SettledSeverity::Warning.as_str(), "warning");
        assert_eq!(SettledSeverity::Error.lsp_code(), 1);
        assert_eq!(SettledSeverity::Warning.lsp_code(), 2);
    }
}
