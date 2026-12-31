//! Diagnostic codes: the code table's rows, and severity settlement. What the errors of a code say is
//! in [`messages`](crate::messages).

use std::fmt;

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

/// One row of the code table: a code's severity, and its page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeRow {
    /// The area's letter, then three digits: `"H002"`.
    pub code: &'static str,
    pub severity: Severity,
    /// The name `@allow` and `laros explain` take, for a lint (and a few errors).
    pub lint: Option<&'static str>,
    /// The text names the merged count itself, so no `and N more` line is printed.
    pub count_in_text: bool,
    /// The page `laros explain` prints.
    pub explain: &'static str,
}

/// What a row says, or else what it means when it leaves that out.
macro_rules! given_or {
    ($left_out:expr) => {
        $left_out
    };
    ($left_out:expr, $given:expr) => {
        $given
    };
}

/// Declares the code table: the [`Code`] enum, [`Code::ALL`] in table order, each code's
/// [`CodeRow`] and its `codes.list` meaning, all from one row per code.
///
/// A row names its `lint` and its `count_in_text` only where it has one.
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
            $(lint: $lint:literal,)?
            $(count_in_text: $count_in_text:literal,)?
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
                        lint: given_or!(None $(, Some($lint))?),
                        count_in_text: given_or!(false $(, $count_in_text)?),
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
}

// The table's rows, one file per area (several for S), in table order. Each defines the macro
// that links it into the chain below.
#[macro_use]
mod syntax_s001_to_s046;
#[macro_use]
mod syntax_s048_to_s097;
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
mod syntax_s200_to_s209;
#[macro_use]
mod files_and_names;
#[macro_use]
mod file_contents;
#[macro_use]
mod config;
#[macro_use]
mod markup;
#[macro_use]
mod types;
#[macro_use]
mod labels;
#[macro_use]
mod access;
#[macro_use]
mod effects;
#[macro_use]
mod failures;

syntax_codes_s001_to_s046! {
    syntax_codes_s048_to_s097, syntax_codes_s100_to_s119, syntax_codes_s120_to_s139,
    syntax_codes_s140_to_s149, syntax_codes_s150_to_s159, syntax_codes_s160_to_s169,
    syntax_codes_s170_to_s179, syntax_codes_s180_to_s189, syntax_codes_s190_to_s199,
    syntax_codes_s200_to_s209, file_and_name_codes, file_content_codes, config_codes, markup_codes,
    type_codes, label_codes, access_codes, effect_codes, failure_codes, define_codes ;
}

impl Code {
    /// The 4-character code (`"S001"`, `"H002"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.row().code
    }

    /// Whether it's about a name, or a file: an `F`.
    #[must_use]
    pub fn is_of_names(self) -> bool {
        self.as_str().starts_with('F')
    }

    /// Whether it comes from the types: a `T`, or an `L`, which is about the type of a label.
    #[must_use]
    pub fn is_of_types(self) -> bool {
        self.as_str().starts_with(['T', 'L'])
    }

    /// Whether it's about what code may do where it runs: an `E`.
    #[must_use]
    pub fn is_of_effects(self) -> bool {
        self.as_str().starts_with('E')
    }

    /// Whether it's about a call that can fail, and what becomes of that: an `R`.
    #[must_use]
    pub fn is_of_failures(self) -> bool {
        self.as_str().starts_with('R')
    }

    /// Whether it's about how the code is written, and not about what it means: an `S`.
    #[must_use]
    pub fn is_syntax(self) -> bool {
        self.as_str().starts_with('S')
    }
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

    const VALID_AREAS: &[u8] = b"STRALDPHCFNGVXE";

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
            assert!(!row.explain.is_empty(), "empty explain on {}", row.code);
            active_in_enum.push(row.code);
        }

        assert_eq!(
            active_in_enum, active_in_list,
            "Code::ALL and non-retired entries in codes.list must match 1:1 in order"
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
