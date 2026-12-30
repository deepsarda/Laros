//! What a member is called in another language is in the column "Replaces" of its chapter's table, and the
//! compiler's table of these words agrees with it: `names.push(…)` names a member of the row with `push`.

use std::collections::{BTreeMap, BTreeSet};

use laros_diagnostics::words::{MemberWord, member_word};

use super::declared::owner;
use super::{chapters, sources};
use crate::std_names_table::{has_word, names_table, spec};

/// The columns with what Laros has.
const MEMBERS: [&str; 4] = ["Member", "Copy", "Updates a `mut`", "API"];

/// The words in the column "Replaces" of `chapters`, and the code of each row that has the word. A word
/// stands by itself or behind another name: `slice`, `map.set`, `Object.fromEntries`.
fn replaced(chapters: &str) -> BTreeMap<String, String> {
    let mut all: BTreeMap<String, String> = BTreeMap::new();
    let mut header: Option<Vec<String>> = None;
    for line in chapters.lines() {
        let Some(cells) = chapters::cells(line) else {
            header = None;
            continue;
        };
        let header = header.get_or_insert_with(|| cells.clone());
        let in_columns = |names: &[&str]| {
            let cells = header.iter().zip(&cells);
            let cells = cells.filter(|(column, _)| names.contains(&column.as_str()));
            cells
                .flat_map(|(_, cell)| chapters::code(cell))
                .collect::<Vec<_>>()
        };
        let members = in_columns(&MEMBERS).join(" ");
        for code in in_columns(&["Replaces"]) {
            let word = code.rsplit('.').next().unwrap_or(code);
            *all.entry(word.to_owned()).or_default() += &format!(" {members}");
        }
    }
    all
}

#[test]
fn a_word_that_a_chapter_says_a_member_replaces_names_a_member_of_that_row() {
    let (_, reference) = names_table(spec());
    let (mut wrong, mut found) = (Vec::new(), BTreeSet::new());
    for source in sources() {
        let owner = owner(source.file);
        for (word, members) in replaced(&source.text_of_its_chapters(reference)) {
            let Some(MemberWord::Member(member)) = member_word(owner, &word) else {
                continue;
            };
            found.insert(owner);
            if !has_word(&members, member) {
                wrong.push(format!(
                    "{owner}: `{word}` is `{member}`, and its rows have {members}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The other types with words are `Cookie`, `Draft` and `Result`, and the tables of their members have no such
    // column.
    assert_eq!(
        Vec::from_iter(found),
        [
            "Field", "Form", "List", "Map", "Set", "crypto", "number", "string"
        ]
    );
}
