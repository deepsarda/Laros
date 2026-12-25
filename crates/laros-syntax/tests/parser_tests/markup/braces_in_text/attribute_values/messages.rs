//! What the messages of `S191` between quotes say. Each lists every meaning that the braces may have had, a
//! line for each, and "both ways to write it" are right in the program (see [`differs`](super::differs)).

use super::{Help, errors};
use crate::{Entry, at, check, format_diags};

#[test]
fn the_text_of_each_message() {
    let mut printed = String::new();
    for (tag, marked, help) in [
        ("<input value=§ />\n", "\"«{count}»\"", Help::ValueFirst),
        ("<p title=§>a</p>\n", "\"Hello «{name}»\"", Help::ValueFirst),
        ("<input pattern=§ />\n", "\"\\p«{L}»+\"", Help::TextFirst),
        ("<b on:click=§>a</b>\n", "\"«{save}»\"", Help::ValueAlone),
        ("<b on:click=§>a</b>\n", "\"«{save}»;\"", Help::ValueAlone),
    ] {
        let input = tag.replace('§', &super::unmark(marked).0);
        let found = check(Entry::Content, &input).diags;
        let start = at(&input, "\"", 0).start;
        assert_eq!(
            found,
            errors(super::name_in(tag), start, marked, help),
            "{input:?}"
        );
        printed.push_str(&input);
        for line in format_diags(&found) {
            printed.push_str(&format!("{line}\n\n"));
        }
    }
    insta::with_settings!({ snapshot_path => "../../../../snapshots", prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!("messages_about_names_in_quotes", printed);
    });
}
