//! What the two messages of `S193` say. Each lists every meaning that the sign may have had, "a line for
//! each", so whoever reads it finds their own, and each line written into the program is right.

use laros_diagnostics::Code;

use super::Sentence;
use crate::{Entry, at, check, format_diags};

struct Case {
    sentence: Sentence,
    wrong: &'static str,
    /// The program with each meaning of the message written out.
    right: &'static [&'static str],
}

const CASES: [Case; 2] = [
    Case {
        sentence: Sentence::DollarSignInAnAttribute,
        wrong: "page Home(string color) {\n  <p class=\"card ${color}\">Hi</p>\n}\n",
        right: &[
            "page Home(string color) {\n  <p class=\"card @{color}\">Hi</p>\n}\n",
            "page Home(string color) {\n  <p class=\"card $\\{color\\}\">Hi</p>\n}\n",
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

#[test]
fn the_text_of_each_message() {
    let mut printed = String::new();
    for case in &CASES {
        let found = check(Entry::File, case.wrong).diags;
        let start = at(case.wrong, "${", 0).start;
        assert_eq!(found, [case.sentence.at(start)], "{:?}", case.wrong);
        for line in format_diags(&found) {
            printed.push_str(&format!("{:?}\n{line}\n\n", case.sentence));
        }
    }
    insta::with_settings!({ snapshot_path => "../../snapshots", prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!("messages_about_a_values_sign", printed);
    });
}

#[test]
fn every_meaning_of_a_message_is_right_in_the_program() {
    for case in &CASES {
        let [found] = &check(Entry::File, case.wrong).diags[..] else {
            panic!("one error in {:?}", case.wrong)
        };
        assert_eq!(found.code, Code::S193);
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

/// Every example that a message shows can be copied as it is. The `@{ }` in it is only the name of the sign.
#[test]
fn every_example_that_a_message_shows_has_no_error() {
    let mut shown = Vec::new();
    for case in &CASES {
        let found = check(Entry::File, case.wrong).diags;
        for (_, behind) in found[0]
            .fix
            .lines()
            .filter_map(|line| line.split_once("for example: "))
        {
            let form = behind.trim_matches(['`', '.']);
            let attribute = if form.contains('"') {
                form.to_owned()
            } else {
                format!("title=\"{form}\"")
            };
            let input = format!("<p {attribute}>a</p>\n");
            assert_eq!(check(Entry::Content, &input).diags, [], "{input:?}");
            shown.push(form.to_owned());
        }
    }
    assert_eq!(
        shown,
        ["class=\"card @{color}\"", "@{name}", "\\\\@{name}",]
    );
}
