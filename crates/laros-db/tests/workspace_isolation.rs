//! Automated workspace Rule 2 (Single-Crate Isolation for External Tools) and CST-firewall
//! enforcement across all workspace crates' `Cargo.toml` manifests (`dependencies`,
//! `dev-dependencies`, `build-dependencies`, target-scoped dependency tables, and dotted
//! `[dependencies.<name>]` subtables).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// External crates that must only be depended on by their single owning wrapper crate.
const RULE_2_OWNERS: &[(&str, &str)] = &[
    ("rowan", "laros-syntax"),
    ("logos", "laros-syntax"),
    ("stacker", "laros-base"),
    ("salsa", "laros-db"),
    ("oxc_allocator", "laros-oxc"),
    ("oxc_ast", "laros-oxc"),
    ("oxc_parser", "laros-oxc"),
    ("oxc_regular_expression", "laros-oxc"),
    ("oxc_span", "laros-oxc"),
    ("html5ever", "laros-parse-back"),
    ("markup5ever", "laros-parse-back"),
];

/// Crates that must never depend on `laros-syntax` (CST firewall).
const NO_SYNTAX_CRATES: &[&str] = &["laros-types", "laros-parse-back", "laros-graph"];

const DEP_TABLES: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root two levels above crates/laros-db")
        .to_path_buf()
}

/// Strips a `# ...` comment outside quotes.
fn strip_toml_comment(raw: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    for (idx, ch) in raw.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &raw[..idx],
            _ => {}
        }
    }
    raw
}

fn unquote_toml_str(val: &str) -> Option<&str> {
    let trimmed = val.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        return rest.split('"').next().filter(|s| !s.is_empty());
    }
    if let Some(rest) = trimmed.strip_prefix('\'') {
        return rest.split('\'').next().filter(|s| !s.is_empty());
    }
    None
}

/// Extracts `package = "..."` or `package = '...'` from an inline table or assignment RHS.
fn extract_inline_package(rhs: &str) -> Option<&str> {
    let mut rest = rhs;
    while let Some(pos) = rest.find("package") {
        let before_ok = pos == 0
            || !rest[..pos]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        let after = &rest[pos + "package".len()..];
        let trimmed = after.trim_start();
        if before_ok
            && let Some(val) = trimmed.strip_prefix('=')
            && let Some(pkg) = unquote_toml_str(val)
        {
            return Some(pkg);
        }
        rest = after;
    }
    None
}

enum DepSection {
    None,
    /// `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, or `[target.<cfg>.dependencies]`.
    Flat,
    /// `[dependencies.<name>]`, `[target.<cfg>.dependencies.<name>]`, etc.
    Dotted,
}

/// Classifies a TOML `[header]` and returns any dependency name encoded directly in a dotted
/// table header (e.g. `[dependencies.salsa]` -> `Some("salsa")`).
fn classify_header(header: &str) -> (DepSection, Option<String>) {
    let header = header.trim();
    for &table in DEP_TABLES {
        if header == table || header.ends_with(&format!(".{table}")) {
            return (DepSection::Flat, None);
        }
        if let Some(after) = header.strip_prefix(&format!("{table}.")) {
            let name = after.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() && !name.contains('.') {
                return (DepSection::Dotted, Some(name.to_owned()));
            }
        }
        let needle = format!(".{table}.");
        if let Some(pos) = header.rfind(&needle) {
            let after = &header[pos + needle.len()..];
            let name = after.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() && !name.contains('.') {
                return (DepSection::Dotted, Some(name.to_owned()));
            }
        }
    }
    (DepSection::None, None)
}

/// Parses every `[...dependencies]` and `[...dependencies.<name>]` table in a `Cargo.toml` and
/// returns all declared dependency crate names (direct keys, those with `.workspace = true` behind them, and renamed
/// `package = "..."` / `package = '...'` targets).
fn parse_all_dependencies(toml: &str) -> BTreeSet<String> {
    let mut deps = BTreeSet::new();
    let mut section = DepSection::None;

    for raw_line in toml.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let (new_section, dotted_name) = classify_header(&line[1..line.len() - 1]);
            section = new_section;
            if let Some(name) = dotted_name {
                deps.insert(name);
            }
            continue;
        }
        match section {
            DepSection::None => {}
            DepSection::Flat => {
                if let Some((key, rhs)) = line.split_once('=') {
                    // `rowan.workspace = true` is the crate `rowan`, whose name can't have a dot.
                    let key = key.split('.').next().unwrap_or(key);
                    let key = key.trim().trim_matches('"').trim_matches('\'');
                    if !key.is_empty() {
                        deps.insert(key.to_owned());
                    }
                    if let Some(pkg) = extract_inline_package(rhs) {
                        deps.insert(pkg.to_owned());
                    }
                }
            }
            DepSection::Dotted => {
                if let Some((key, rhs)) = line.split_once('=')
                    && key.trim() == "package"
                    && let Some(pkg) = unquote_toml_str(rhs)
                {
                    deps.insert(pkg.to_owned());
                }
            }
        }
    }

    deps
}

fn parse_package_name(toml: &str) -> Option<String> {
    let mut in_package = false;
    for raw_line in toml.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_package = line == "[package]";
            continue;
        }
        if in_package
            && let Some((key, val)) = line.split_once('=')
            && key.trim() == "name"
        {
            return unquote_toml_str(val).map(str::to_owned);
        }
    }
    None
}

fn all_workspace_crate_deps() -> BTreeMap<String, BTreeSet<String>> {
    let crates_dir = workspace_root().join("crates");
    let mut result = BTreeMap::new();
    let entries = fs::read_dir(&crates_dir).expect("read crates/");
    for entry in entries {
        let entry = entry.expect("crates/ entry");
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let text = fs::read_to_string(&manifest).expect("read crate Cargo.toml");
        let name = parse_package_name(&text)
            .unwrap_or_else(|| panic!("missing [package].name in {}", manifest.display()));
        let deps = parse_all_dependencies(&text);
        result.insert(name, deps);
    }
    assert!(
        result.contains_key("laros-syntax")
            && result.contains_key("laros-base")
            && result.contains_key("laros-db"),
        "expected core workspace crates in {:?}",
        result.keys().collect::<Vec<_>>()
    );
    result
}

#[test]
fn parse_all_dependencies_catches_flat_dotted_workspace_target_and_renamed_package_forms() {
    let sample = r#"
[package]
name = "example"

[dependencies]
plain = "1.0"
aliased-double = { package = "rowan", version = "0.17" }
aliased-single = { package = 'logos', version = '0.16' }
of-the-workspace.workspace = true
"quoted".workspace = true

[dependencies.salsa]
version = "0.28"

[dev-dependencies.renamed-dev]
package = "stacker"
version = "0.1"

[build-dependencies.renamed-build]
package = 'oxc_parser'
version = "0.1"

[target.'cfg(unix)'.dependencies.html-alias]
package = "html5ever"

[target.'cfg(windows)'.dev-dependencies]
win-alias = { package = 'markup5ever', version = "0.1" }
"#;

    let parsed = parse_all_dependencies(sample);
    let expected: BTreeSet<String> = [
        "plain",
        "aliased-double",
        "rowan",
        "aliased-single",
        "logos",
        "of-the-workspace",
        "quoted",
        "salsa",
        "renamed-dev",
        "stacker",
        "renamed-build",
        "oxc_parser",
        "html-alias",
        "html5ever",
        "win-alias",
        "markup5ever",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(parsed, expected);
}

#[test]
fn rule_2_external_tools_are_isolated_to_their_single_wrapper_crate() {
    let all_deps = all_workspace_crate_deps();
    let mut violations = Vec::new();

    for (crate_name, deps) in &all_deps {
        for &(external, allowed_owner) in RULE_2_OWNERS {
            if deps.contains(external) && crate_name != allowed_owner {
                violations.push(format!(
                    "`{crate_name}` depends on `{external}` (Rule 2: only `{allowed_owner}` may depend on `{external}`)"
                ));
            }
        }
    }

    assert_eq!(
        violations,
        Vec::<String>::new(),
        "Rule 2 isolation violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn cst_firewall_crates_never_depend_on_laros_syntax() {
    let all_deps = all_workspace_crate_deps();
    let mut violations = Vec::new();

    for &crate_name in NO_SYNTAX_CRATES {
        if let Some(deps) = all_deps.get(crate_name)
            && deps.contains("laros-syntax")
        {
            violations.push(format!(
                "`{crate_name}` must never depend on `laros-syntax` (CST firewall)"
            ));
        }
    }

    assert_eq!(
        violations,
        Vec::<String>::new(),
        "CST firewall violations:\n{}",
        violations.join("\n")
    );
}
