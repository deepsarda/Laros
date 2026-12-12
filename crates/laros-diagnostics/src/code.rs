//! Diagnostic code table and severity settlement.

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

/// Metadata row for a single diagnostic [`Code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeRow {
    pub code: &'static str,
    pub severity: Severity,
    pub lint: Option<&'static str>,
    pub count_in_text: bool,
    pub text: &'static str,
    pub fix: &'static str,
    pub explain: &'static str,
}

/// Every active diagnostic code in the compiler.
///
/// Codes are permanent and never reused (verified against `codes.list` by unit tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Code {
    // S — Syntax (lexical, parser, structural validation)
    S001,
    S002,
    S003,
    S004,
    S005,
    S006,
    S007,
    S008,
    S009,
    S010,
    S011,
    S012,
    S013,
    S014,
    S015,
    S016,
    S017,
    S018,
    S019,
    S020,
    S021,
    S022,
    S023,
    S024,
    S025,
    S026,
    S027,
    S028,
    S029,
    S030,
    S031,
    S032,

    // F — Files, routes, imports, and name resolution
    F001,
    F002,
    F003,
    F004,
    F005,
    F006,
    F007,
    F008,
    F009,

    // H — Markup and accessibility
    H002,
}

impl Code {
    /// Complete ordered list of all active diagnostic codes.
    pub const ALL: &'static [Self] = &[
        Self::S001,
        Self::S002,
        Self::S003,
        Self::S004,
        Self::S005,
        Self::S006,
        Self::S007,
        Self::S008,
        Self::S009,
        Self::S010,
        Self::S011,
        Self::S012,
        Self::S013,
        Self::S014,
        Self::S015,
        Self::S016,
        Self::S017,
        Self::S018,
        Self::S019,
        Self::S020,
        Self::S021,
        Self::S022,
        Self::S023,
        Self::S024,
        Self::S025,
        Self::S026,
        Self::S027,
        Self::S028,
        Self::S029,
        Self::S030,
        Self::S031,
        Self::S032,
        Self::F001,
        Self::F002,
        Self::F003,
        Self::F004,
        Self::F005,
        Self::F006,
        Self::F007,
        Self::F008,
        Self::F009,
        Self::H002,
    ];

    /// Looks up the static [`CodeRow`] for this diagnostic code.
    #[must_use]
    pub const fn row(self) -> CodeRow {
        match self {
            Self::S001 => CodeRow {
                code: "S001",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this file isn't valid UTF-8: byte {0} at line {1} isn't part of any character",
                fix: "Save the file as UTF-8. Each such byte reads as U+FFFD until then.",
                explain: "Laros source files must be encoded as valid UTF-8.",
            },
            Self::S002 => CodeRow {
                code: "S002",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} can't stand in code{1}",
                fix: "{2}",
                explain: "Only characters belonging to valid Laros tokens may appear outside strings, comments, and markup text.",
            },
            Self::S003 => CodeRow {
                code: "S003",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix: "Put the text between <!-- and -->. `laros fix` does this.",
                explain: "Laros uses HTML-style `<!-- -->` comments everywhere: in code, markup, and style blocks.",
            },
            Self::S004 => CodeRow {
                code: "S004",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this <!-- is never closed, so the comment runs to the end of the file",
                fix: "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
                explain: "Comments nest in Laros and every `<!--` must be matched by a closing `-->`.",
            },
            Self::S005 => CodeRow {
                code: "S005",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "--> ends a comment, and no comment is open here",
                fix: "Remove it, or add the <!-- it was meant to close.",
                explain: "Outside markup text, `-->` is only valid as the closing delimiter of an open `<!--` comment.",
            },
            Self::S006 => CodeRow {
                code: "S006",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses {1}",
                fix: "Write {2}. laros fix writes it.",
                explain: "Laros strings always use double quotes (`\"...\"` or `\"\"\"...\"\"\"`).",
            },
            Self::S007 => CodeRow {
                code: "S007",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Single-line strings and `${ }` interpolation holes must close before the end of the line.",
            },
            Self::S008 => CodeRow {
                code: "S008",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} {1}",
                fix: "Write a character's code point, from 1 to 6 hex digits, at most 10FFFF and outside D800 to DFFF.",
                explain: "Unicode escapes `\\u{...}` must specify 1 to 6 hex digits representing a valid Unicode scalar value.",
            },
            Self::S009 => CodeRow {
                code: "S009",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} isn't an escape",
                fix: "Write \\{0} for a backslash and {1}. The escapes are \\\\, \\\", \\$, \\n, \\r, \\t, \\0 and \\u{{…}}.",
                explain: "Only the standard Laros escape sequences are recognized inside string literals.",
            },
            Self::S010 => CodeRow {
                code: "S010",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Number literals cannot have leading zeros, uppercase base prefixes, or unknown/mis-cased unit suffixes.",
            },
            Self::S011 => CodeRow {
                code: "S011",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has a `_` that isn't between two digits",
                fix: "Write `{1}`.",
                explain: "Numeric separators `_` may appear only between two digits.",
            },
            Self::S012 => CodeRow {
                code: "S012",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` needs a digit {1} its decimal point",
                fix: "Write `{2}`.",
                explain: "Decimal number literals require at least one digit on both sides of `.`.",
            },
            Self::S013 => CodeRow {
                code: "S013",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a name. A name holds the letters a to z and A to Z, digits and `_`",
                fix: "Rename it using ASCII letters, digits, and `_`.",
                explain: "Laros identifiers are restricted to ASCII letters, digits, and underscores.",
            },
            Self::S014 => CodeRow {
                code: "S014",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Laros omits error-prone JavaScript operators such as `===`, `!==`, `++`, `--`, `**`, bitwise operators, and `? :`.",
            },
            Self::S015 => CodeRow {
                code: "S015",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "a < in text always starts a tag or a comment, and this one starts neither",
                fix: "Write &lt; for the character.",
                explain: "A literal `<` inside markup text must be written as `&lt;`.",
            },
            Self::S016 => CodeRow {
                code: "S016",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Unquoted CSS `url(...)` tokens must close on the same line and cannot contain spaces, quotes, or `(`.",
            },
            Self::S017 => CodeRow {
                code: "S017",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this line starts with `-`, which could subtract from the line above or start a new value",
                fix: "Put the `-` at the end of the line above, or write `(-{0})`.",
                explain: "Because line breaks terminate statements, a leading `-` after a complete statement is ambiguous.",
            },
            Self::S018 => CodeRow {
                code: "S018",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`??` mixed with `{0}` needs parentheses",
                fix: "Add parentheses around either the `??` expression or the `{0}` expression.",
                explain: "Laros requires explicit parentheses when combining `??` with `&&` or `||`.",
            },
            Self::S019 => CodeRow {
                code: "S019",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this code nests more than 1,000 levels deep, counting brackets, blocks and elements together",
                fix: "Move part of it into a function or a component of its own.",
                explain: "Nesting of brackets, blocks, type arguments, elements, and holes is bounded at 1,000 levels.",
            },
            Self::S020 => CodeRow {
                code: "S020",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "An expected token, expression, pattern, type, or declaration part was missing or unexpected.",
            },
            Self::S021 => CodeRow {
                code: "S021",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} is never closed{1}",
                fix: "{2}",
                explain: "Every opening bracket, block brace, or non-void element tag must be closed.",
            },
            Self::S022 => CodeRow {
                code: "S022",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} closes nothing{1}",
                fix: "{2}",
                explain: "A closing delimiter or closing tag appeared with no matching opening construct.",
            },
            Self::S023 => CodeRow {
                code: "S023",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this place is code already, so @{ } isn't needed here",
                fix: "Write the expression directly without `@{ }`.",
                explain: "`@{ }` switches from markup to code and is only valid inside markup content or quoted attribute values.",
            },
            Self::S024 => CodeRow {
                code: "S024",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is text in the wrong place: a body's top level is code",
                fix: "Put it inside a tag, like <p>{0}</p>, or write it as a string: \"{0}\".",
                explain: "Top-level bodies of components, pages, and layouts are code mode; raw text must be inside an element or string.",
            },
            Self::S025 => CodeRow {
                code: "S025",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` looks like an @{1} without {2}",
                fix: "Write `{3}`. To show the text \"@{1}\", write `@@{1}`.",
                explain: "In markup content, `@if`, `@else`, `@for`, `@match`, and `@catch` must be followed by their control-flow syntax or escaped with `@@`.",
            },
            Self::S026 => CodeRow {
                code: "S026",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "this @else doesn't follow an @if or @else if block, so there's nothing for it to continue",
                fix: "Put it after the closing } of an @if, with no text between them. To show the text \"@else\", write `@@else`.",
                explain: "An `@else` block can only immediately follow an `@if` or `@else if` block.",
            },
            Self::S027 => CodeRow {
                code: "S027",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "head must come first in a page's or a layout's body, and here something stands above it",
                fix: "Move the `head { ... }` block to the very top of the body.",
                explain: "A page or layout body may contain at most one `head` block, and it must come first.",
            },
            Self::S028 => CodeRow {
                code: "S028",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "A component, page, or layout body may have at most one `style` block, and it must appear last.",
            },
            Self::S029 => CodeRow {
                code: "S029",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "a page or layout can have only one `head` block",
                fix: "Merge the entries into a single `head { ... }` block at the top of the body.",
                explain: "Only one `head` block is allowed per page or layout body.",
            },
            Self::S030 => CodeRow {
                code: "S030",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Multi-line `\"\"\"` strings start on the line after `\"\"\"`, end on a line starting with `\"\"\"`, and use consistent indentation.",
            },
            Self::S031 => CodeRow {
                code: "S031",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "a @{ } block holds constants and then its value, so `{0}` can't stand here. Code inside markup can't change variables",
                fix: "Compute what you need above the markup, or change it in a handler.",
                explain: "Code inside `@{ }` is pure and allows only constant declarations followed by a final value expression.",
            },
            Self::S032 => CodeRow {
                code: "S032",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no starting value",
                fix: "Give `{0}` an initializer: `= ...`.",
                explain: "Every value declaration except `url mut` requires an explicit starting value.",
            },
            Self::F001 => CodeRow {
                code: "F001",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Laros file kinds (`page.lr`, `layout.lr`, `*.component.lr`, `*.server.lr`, `db/*.lr`, etc.) have fixed locations and exact casing.",
            },
            Self::F002 => CodeRow {
                code: "F002",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "no file `{0}` exists in the project",
                fix: "{1}",
                explain: "Every local import path must resolve to an existing file in the project.",
            },
            Self::F003 => CodeRow {
                code: "F003",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "{0} names the file {1} in another letter case",
                fix: "Write \"{2}\". laros fix writes it.",
                explain: "Import paths are compared in exact letter case on every OS.",
            },
            Self::F004 => CodeRow {
                code: "F004",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't exported by `{1}`",
                fix: "{2}",
                explain: "Only declarations shared by the target file kind (`export`, `expose`, or shared types) can be imported.",
            },
            Self::F005 => CodeRow {
                code: "F005",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is already declared in this scope",
                fix: "Rename one of the declarations of `{0}`.",
                explain: "Laros forbids shadowing or redeclaring an existing name in the same or enclosing scope.",
            },
            Self::F006 => CodeRow {
                code: "F006",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't declared yet",
                fix: "Move the declaration of `{0}` above this use.",
                explain: "Values and locals must be declared before they are referenced.",
            },
            Self::F007 => CodeRow {
                code: "F007",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't declared",
                fix: "{1}",
                explain: "Every identifier must refer to a parameter, local, declaration, import, or standard library item in scope.",
            },
            Self::F008 => CodeRow {
                code: "F008",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is JavaScript's, and Laros replaces it with `{1}`",
                fix: "Use `{1}` instead of `{0}`.",
                explain: "Laros replaces selected JavaScript globals (such as `Math`, `Date`, `JSON`, `console`) with built-in modules.",
            },
            Self::F009 => CodeRow {
                code: "F009",
                severity: Severity::Error,
                lint: None,
                count_in_text: false,
                text: "default value can't read `{0}`, which is declared after it",
                fix: "Reorder the parameters or fields so `{0}` comes earlier.",
                explain: "A parameter or record field default can only reference parameters or fields written before it.",
            },
            Self::H002 => CodeRow {
                code: "H002",
                severity: Severity::Error,
                lint: Some("useAltText"),
                count_in_text: false,
                text: "this <img> has no alt",
                fix: "Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.",
                explain: "Every `<img>`, `<Image>`, and imported SVG must carry an `alt` attribute (`alt=\"\"` for decorative images).",
            },
        }
    }

    /// Returns the 4-character code string (e.g. `"S001"`, `"H002"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.row().code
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

    const VALID_AREAS: &[u8] = b"STRALDPHCFNGVX";

    #[test]
    fn codes_list_matches_code_table_exactly_with_no_duplicates() {
        let list_text = include_str!("../codes.list");
        let mut active_in_list: Vec<&str> = Vec::new();
        let mut all_in_list: HashSet<&str> = HashSet::new();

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
            }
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
