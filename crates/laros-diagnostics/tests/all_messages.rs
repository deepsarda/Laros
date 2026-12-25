//! Every sentence that the compiler can print, once: each message by its name, and each note that fills a
//! hole of one. The other tests name a message with its words, so a sentence is changed here alone, and
//! in the snapshots of whole programs.

use std::collections::BTreeSet;
use std::fmt::Write;

use laros_diagnostics::{Code, MessageRow, NoteId, words};

/// All messages, each as the terminal shows it, with its holes as the table has them.
fn messages() -> String {
    let mut out = String::new();
    for row in MessageRow::all() {
        let _ = writeln!(out, "{}: {}", row.name(), row.text);
        for (nth, line) in row.help.iter().enumerate() {
            let _ = writeln!(out, "    - {line}");
            if let Some(fix) = row.quick_fix.filter(|fix| fix.line == nth) {
                let _ = writeln!(out, "      laros fix {}", fix.writes);
            }
        }
    }
    out
}

#[test]
fn each_message_says_what_its_table_has() {
    insta::assert_snapshot!(messages());
}

#[test]
fn each_note_says_what_its_catalogue_has() {
    let notes = NoteId::ALL.iter();
    let notes = notes.map(|note| format!("{note:?}: {}\n", note.text()));
    insta::assert_snapshot!(notes.collect::<String>());
}

#[test]
fn each_code_has_a_message_and_each_message_a_name_of_its_own() {
    let rows = MessageRow::all();
    let names: BTreeSet<String> = rows.iter().map(|row| row.name()).collect();
    assert_eq!(names.len(), rows.len());
    let of_words = words::all().map(|(_, row)| row.place.code());
    let has_one: BTreeSet<Code> = rows.iter().map(|row| row.code).chain(of_words).collect();
    let all: BTreeSet<Code> = Code::ALL.iter().copied().collect();
    let without: Vec<&Code> = all.difference(&has_one).collect();
    assert!(without.is_empty(), "no message for {without:?}");
}
