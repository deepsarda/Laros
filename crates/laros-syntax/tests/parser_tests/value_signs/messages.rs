//! What the two messages of `S193` say. Each lists every meaning that the sign may have had, "a line for
//! each", so whoever reads it finds their own, and each line written into the program is right.

use super::Sentence;
use crate::recovery::mistakes;
use crate::{Diag, Entry, at, check, format_diags};

struct Case {
    sentence: Sentence,
    wrong: &'static str,
    /// The program with each meaning of the message written out.
    right: &'static [&'static str],
}

const CASES: [Case; 4] = [
    Case {
        sentence: Sentence::DollarSign,
        wrong: "page Home(string color) {\n  <p class=\"card ${color}\">Hi</p>\n}\n",
        right: &[
            "page Home(string color) {\n  <p class=\"card @{color}\">Hi</p>\n}\n",
            "page Home(string color) {\n  <p class=\"card $@{color}\">Hi</p>\n}\n",
            "page Home(string color) {\n  <p class=\"card $\\{color\\}\">Hi</p>\n}\n",
        ],
    },
    Case {
        sentence: Sentence::DollarSign,
        wrong: "page Home(string user) {\n  string hi = \"Hi ${user}\"\n  <p>@{hi}</p>\n}\n",
        right: &[
            "page Home(string user) {\n  string hi = \"Hi @{user}\"\n  <p>@{hi}</p>\n}\n",
            "page Home(string user) {\n  string hi = \"Hi $@{user}\"\n  <p>@{hi}</p>\n}\n",
            "page Home(string user) {\n  string hi = \"Hi $\\{user\\}\"\n  <p>@{hi}</p>\n}\n",
        ],
    },
    Case {
        sentence: Sentence::DollarSign,
        wrong: "page Home(number price) {\n  <p>It costs ${price}</p>\n}\n",
        right: &[
            "page Home(number price) {\n  <p>It costs @{price}</p>\n}\n",
            "page Home(number price) {\n  <p>It costs $@{price}</p>\n}\n",
            "page Home(number price) {\n  <p>It costs $\\{price\\}</p>\n}\n",
        ],
    },
    Case {
        sentence: Sentence::DollarSignBehindABackslash,
        wrong: "page Home(string user) {\n  <p title=\"a\\${user}\">Hi</p>\n}\n",
        right: &[
            "page Home(string user) {\n  <p title=\"a$\\{user\\}\">Hi</p>\n}\n",
            "page Home(string user) {\n  <p title=\"a@{user}\">Hi</p>\n}\n",
            "page Home(string user) {\n  <p title=\"a\\\\@{user}\">Hi</p>\n}\n",
        ],
    },
];

/// The one error of each message's first case.
fn each_message() -> [(Sentence, Vec<Diag>); 2] {
    [Sentence::DollarSign, Sentence::DollarSignBehindABackslash].map(|sentence| {
        let case = CASES.iter().find(|case| case.sentence == sentence);
        let found = mistakes(&check(Entry::File, case.expect("a case").wrong));
        assert_eq!(found.len(), 1, "{found:?}");
        (sentence, found)
    })
}

#[test]
fn the_text_of_each_message() {
    let mut printed = String::new();
    for (sentence, found) in each_message() {
        for line in format_diags(&found) {
            printed.push_str(&format!("{sentence:?}\n{line}\n\n"));
        }
    }
    insta::with_settings!({ snapshot_path => "../../snapshots", prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!("messages_about_a_values_sign", printed);
    });
}

#[test]
fn every_meaning_of_a_message_is_right_in_the_program() {
    for case in &CASES {
        let found = case.sentence.at(at(case.wrong, "${", 0).start);
        assert_eq!(
            mistakes(&check(Entry::File, case.wrong)),
            std::slice::from_ref(&found)
        );
        // What `laros fix` writes, if anything, is the first of them.
        if let Some(written) = found.written() {
            let mut edited = case.wrong.to_owned();
            edited.replace_range(found.at.clone(), written);
            assert_eq!(edited, case.right[0]);
        }
        for right in case.right {
            assert_eq!(check(Entry::File, right).diags, [], "{right:?}");
        }
    }
}

/// Every example that a message shows can be copied as it is, into a page, an attribute and a string. The
/// `@{ }` in it is only the name of the sign.
#[test]
fn every_example_that_a_message_shows_has_no_error() {
    let mut shown = Vec::new();
    for (_, found) in each_message() {
        for (_, behind) in found[0]
            .fix
            .lines()
            .filter_map(|line| line.split_once("for example: "))
        {
            let form = behind.trim_matches(['`', '.']);
            let input = format!("<p title=\"{form}\">{form} @{{\"{form}\"}}</p>\n");
            assert_eq!(check(Entry::Content, &input).diags, [], "{input:?}");
            shown.push(form.to_owned());
        }
    }
    let expected = ["Hello @{name}", "$@{price}", "@{name}", "\\\\@{name}"];
    assert_eq!(shown, expected);
}
