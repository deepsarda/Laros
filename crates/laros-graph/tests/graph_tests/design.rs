//! Reads a table of `docs/design.md`.

use std::sync::LazyLock;

static DESIGN: LazyLock<String> = LazyLock::new(|| {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/design.md");
    std::fs::read_to_string(path).expect("docs/design.md")
});

/// The rows of the first table at or below the only line that starts with `start`, without its head.
pub(crate) fn rows_below(start: &str) -> Vec<Vec<&'static str>> {
    let mut at = DESIGN.lines().enumerate();
    let mut found = at.by_ref().filter(|(_, line)| line.starts_with(start));
    let (line, _) = found.next().unwrap_or_else(|| panic!("no line `{start}`"));
    assert_eq!(found.next(), None, "a second line starts with `{start}`");
    let below = DESIGN
        .lines()
        .skip(line)
        .skip_while(|line| !line.starts_with("| --- "));
    let rows = below.skip(1).take_while(|line| line.starts_with("| "));
    let cells = |row: &'static str| row.trim_matches('|').trim().split(" | ").collect();
    rows.map(cells).collect()
}

/// What a cell says, without the marks for bold and code around it.
pub(crate) fn plain(cell: &str) -> String {
    cell.replace(['*', '`'], "").to_lowercase()
}

/// The value of the phrase that `cell` starts with. The longer of two phrases stands first.
pub(crate) fn meaning<T: Copy>(cell: &str, phrases: &[(&str, T)]) -> T {
    let cell = plain(cell);
    let found = phrases.iter().find(|(phrase, _)| cell.starts_with(phrase));
    found.unwrap_or_else(|| panic!("no phrase for `{cell}`")).1
}
