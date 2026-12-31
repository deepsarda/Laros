//! The standard library table against the spec it's made from: API reference → The names
//! table, read from `docs/design.md` itself, name by name and kind by kind, with chapter 1.9's
//! currency lists. Where the table and a chapter differ, the chapter is right (the names
//! table's note), and each such difference is listed here with the section that settles it, so
//! any other drift between the spec and the code fails.

mod cases_named_like_javascript;
mod every_row;
mod where_each_function_runs;

use std::collections::BTreeSet;
use std::sync::LazyLock;

use laros_hir::{CurrencyId, StdId, StdKind, StdSource, StdStatus, StdVisibility};

/// One row of the names table.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Row<'a> {
    /// The name as written, with its `<…>` for an element.
    pub(crate) name: &'a str,
    pub(crate) kind: &'a str,
    runs: &'a str,
    in_a_worker: &'a str,
    pub(crate) status: &'a str,
    defined_in: &'a str,
}

impl Row<'_> {
    /// The name as code writes it: `<Boundary>` is `Boundary`.
    fn bare(&self) -> &str {
        self.name
            .strip_prefix('<')
            .and_then(|n| n.strip_suffix('>'))
            .unwrap_or(self.name)
    }

    fn in_chapter_19(&self) -> bool {
        self.defined_in.starts_with("19.")
    }
}

/// The spec, as the repository holds it, read once for all tests.
pub(crate) fn spec() -> &'static str {
    static SPEC: LazyLock<String> = LazyLock::new(|| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/design.md");
        std::fs::read_to_string(path).expect("docs/design.md")
    });
    &SPEC
}

/// The names table's rows, and the text of the chapters before it (Language specification and
/// API reference 1–20).
pub(crate) fn names_table(spec: &str) -> (Vec<Row<'_>>, &str) {
    let start = spec
        .find("\n## The names table\n")
        .expect("API reference → The names table");
    let rest = &spec[start + 1..];
    let end = rest[3..]
        .find("\n## ")
        .or_else(|| rest[3..].find("\n# "))
        .map_or(rest.len(), |n| n + 3);
    let rows = rest[..end]
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let cells: Vec<&str> = line
                .strip_prefix("| ")
                .and_then(|l| l.strip_suffix(" |"))
                .expect("a table row")
                .split(" | ")
                .collect();
            let [name, kind, runs, in_a_worker, _pulls, status, defined_in] = cells[..] else {
                panic!("a names-table row has seven cells: {line}");
            };
            Row {
                name: name
                    .strip_prefix('`')
                    .and_then(|n| n.strip_suffix('`'))
                    .unwrap_or_else(|| panic!("a row's name is in backticks: {line}")),
                kind,
                runs,
                in_a_worker,
                status: status.trim(),
                defined_in,
            }
        })
        .collect();
    (rows, &spec[..start])
}

fn kind_word(kind: StdKind) -> Option<&'static str> {
    match kind {
        StdKind::Api => Some("api"),
        StdKind::Type => Some("type"),
        StdKind::Component => Some("component"),
        StdKind::Module => None,
    }
}

/// Entries whose row gives another kind, and the chapter that settles it.
const KIND_FROM_A_CHAPTER: &[(&str, &str, &str)] = &[
    // API reference → 12.2 What a body declares: `untrack(() => …)` is called.
    ("untrack", "declaration", "12.2 What a body declares"),
    // API reference → 17.4 and 17.3: the config writes these two as record literals,
    // `tiles: Allow { … }`, so each is a type, whichever setting it's a value of.
    (
        "Allow",
        "value of `contentPolicy`",
        "17.4 Sign-in and pages",
    ),
    (
        "Destination",
        "value of `destinations`",
        "17.3 Data and services",
    ),
];

#[test]
fn every_entry_with_a_row_has_its_row_of_the_same_kind_and_status() {
    let spec = spec();
    let (rows, _) = names_table(spec);
    assert!(rows.len() > 1000, "the table has {} rows", rows.len());
    for id in StdId::all().filter(|id| id.source() == StdSource::Row) {
        let name = id.name();
        let expected_kind = KIND_FROM_A_CHAPTER
            .iter()
            .find(|(n, ..)| *n == name)
            .map(|(_, kind, _)| *kind)
            .or_else(|| kind_word(id.kind()))
            .unwrap_or_else(|| panic!("`{name}` is a module, which has no row of its own"));
        let row = rows
            .iter()
            .find(|row| row.bare() == name && row.kind == expected_kind)
            .unwrap_or_else(|| panic!("no `{expected_kind}` row for `{name}`"));
        assert_eq!(
            id.status() == StdStatus::Later,
            row.status == "later",
            "`{name}`'s status is {:?}, and its row's is `{}`",
            id.status(),
            row.status
        );
    }
    for (name, kind, _) in KIND_FROM_A_CHAPTER {
        let id = StdId::all()
            .find(|id| id.name() == *name)
            .unwrap_or_else(|| panic!("`{name}` is in the table"));
        assert_ne!(
            kind_word(id.kind()),
            Some(*kind),
            "`{name}` needs no exception"
        );
    }
}

/// `push` is a module (`push.send(…)`, 15.5 Web push), though its own row, `api`, is the config
/// setting `push { … }`.
#[test]
fn every_module_is_named_by_its_members_rows() {
    let spec = spec();
    let (rows, _) = names_table(spec);
    for id in StdId::all().filter(|id| id.source() == StdSource::MemberRows) {
        let prefix = format!("{}.", id.name());
        assert!(
            rows.iter().any(|row| row.name.starts_with(&prefix)),
            "no row names a member of `{}`",
            id.name()
        );
    }
    let push = StdId::of("push", StdKind::Module).expect("the module `push`");
    assert_eq!(push.source(), StdSource::MemberRows);
    assert!(
        rows.iter()
            .any(|row| row.name == "push" && row.kind == "api")
    );
}

/// The names only a chapter defines: unions and records the chapters write in a signature or a
/// record, with no row of their own (their cases and values have rows, `AfterSubmit.Keep`),
/// `Breaker`, which the later design of a destination's `breaker:` writes (17.6), and `render`,
/// which 19.2 defines as a test helper.
const CHAPTER_NAMES: &[&str] = &[
    "AfterSubmit",
    "BoundaryContext",
    "Breaker",
    "BugKind",
    "Caching",
    "DateStyle",
    "DateUnit",
    "DurationStyle",
    "ElementBox",
    "FailureGroup",
    "FallbackPlace",
    "FieldCheck",
    "HashAlgorithm",
    "HtmlProfile",
    "HttpMethod",
    "ImageLoading",
    "InstallSteps",
    "LinkRel",
    "ListEnd",
    "ListKind",
    "MarkdownText",
    "MoneyDisplay",
    "NormalForm",
    "Notation",
    "Numeric",
    "PushRefusal",
    "PushUrgency",
    "RedirectStatus",
    "Run",
    "TimeStyle",
    "WaitFor",
    "render",
];

/// Whether `text` holds `word` with no letter, digit or `_` on either side.
pub(crate) fn has_word(text: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(is_word)
            && !text[at + word.len()..].chars().next().is_some_and(is_word)
    })
}

#[test]
fn a_name_only_a_chapter_defines_has_no_row_and_a_chapter_names_it() {
    let spec = spec();
    let (rows, chapters) = names_table(spec);
    let chapter_sourced: BTreeSet<&str> = StdId::all()
        .filter(|id| id.source() == StdSource::Chapter)
        .map(StdId::name)
        .collect();
    assert_eq!(
        chapter_sourced,
        CHAPTER_NAMES.iter().copied().collect::<BTreeSet<_>>()
    );
    for name in CHAPTER_NAMES {
        assert!(
            !rows.iter().any(|row| row.bare() == *name),
            "`{name}` has a row of its own"
        );
        assert!(has_word(chapters, name), "no chapter names `{name}`");
    }
}

/// Test helpers are visible only in tests (API reference → 19.1–19.4): an entry is a test
/// helper exactly when every row that names it, or names its members, is defined in chapter 19.
/// `render` has no row; 19.2 defines it.
#[test]
fn the_test_helpers_are_the_names_chapter_19_defines() {
    let spec = spec();
    let (rows, _) = names_table(spec);
    for id in StdId::all() {
        let defining: Vec<&Row> = match id.source() {
            StdSource::Row => rows
                .iter()
                .filter(|row| row.bare() == id.name() && Some(row.kind) == kind_word(id.kind()))
                .collect(),
            StdSource::MemberRows => {
                let prefix = format!("{}.", id.name());
                rows.iter()
                    .filter(|row| row.name.starts_with(&prefix))
                    .collect()
            }
            StdSource::Chapter => continue,
        };
        if defining.is_empty() {
            // The names whose rows give another kind aren't in chapter 19.
            assert!(KIND_FROM_A_CHAPTER.iter().any(|(n, ..)| *n == id.name()));
            assert_ne!(id.visibility(), StdVisibility::Tests);
            continue;
        }
        assert_eq!(
            id.visibility() == StdVisibility::Tests,
            defining.iter().all(|row| row.in_chapter_19()),
            "`{}` is {:?}; its rows are defined in {:?}",
            id.name(),
            id.visibility(),
            defining
                .iter()
                .map(|row| row.defined_in)
                .collect::<Vec<_>>()
        );
    }
    let render = StdId::of("render", StdKind::Api).expect("`render`");
    assert_eq!(render.visibility(), StdVisibility::Tests);
}

/// "The records only a setting takes, `Allow`, `Destination` and `Breaker`, are in scope only
/// inside `config { }`" (Language specification → Declarations → Scope, rule 5).
#[test]
fn the_names_of_the_config_are_the_records_only_a_setting_takes() {
    let of_the_config: Vec<(&str, StdKind)> = StdId::all()
        .filter(|id| id.visibility() == StdVisibility::Config)
        .map(|id| (id.name(), id.kind()))
        .collect();
    assert_eq!(
        of_the_config,
        [
            ("Allow", StdKind::Type),
            ("Breaker", StdKind::Type),
            ("Destination", StdKind::Type),
        ]
    );
}

/// The backticked three-letter names of the paragraph that starts with `lead`.
fn currency_list<'a>(chapters: &'a str, lead: &str) -> BTreeSet<&'a str> {
    let line = chapters
        .lines()
        .find(|line| line.starts_with(lead))
        .unwrap_or_else(|| panic!("no paragraph starts with {lead}"));
    line.split('`')
        .skip(1)
        .step_by(2)
        .filter(|code| code.len() == 3)
        .collect()
}

/// Every capitalized three-letter name `CurrencyId` takes.
fn currency_ids() -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for a in b'A'..=b'Z' {
        for b in b'a'..=b'z' {
            for c in b'a'..=b'z' {
                let name = String::from_utf8(vec![a, b, c]).unwrap();
                if CurrencyId::of(&name).is_some() {
                    all.insert(name);
                }
            }
        }
    }
    all
}

/// API reference → 1.9 `Money<C>`, `Currency` and `Rounding`: "The 155 current cases" and "The
/// 10 withdrawn cases". The names table has one `Currency.X` row for each of them, and no
/// other.
#[test]
fn the_currencies_are_chapter_1_9s_lists() {
    let spec = spec();
    let (rows, chapters) = names_table(spec);
    let current = currency_list(chapters, "**The 155 current cases**");
    let withdrawn = currency_list(chapters, "**The 10 withdrawn cases**");
    assert_eq!((current.len(), withdrawn.len()), (155, 10));
    let ids = currency_ids();
    let listed: BTreeSet<String> = current
        .iter()
        .chain(&withdrawn)
        .map(|n| (*n).to_owned())
        .collect();
    assert_eq!(ids, listed);
    for name in &current {
        assert!(!CurrencyId::of(name).unwrap().is_withdrawn(), "{name}");
    }
    for name in &withdrawn {
        assert!(CurrencyId::of(name).unwrap().is_withdrawn(), "{name}");
    }
    let case_rows: BTreeSet<String> = rows
        .iter()
        .filter(|row| row.kind == "case of `Currency`")
        .map(|row| row.name.strip_prefix("Currency.").unwrap().to_owned())
        .collect();
    assert_eq!(case_rows, listed);
}
