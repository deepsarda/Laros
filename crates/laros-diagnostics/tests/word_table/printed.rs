//! Every row and every topic as it reads: "Each sentence itself is written out in full once, in a snapshot
//! of all sentences" (`AGENTS.md`, Mandatory Rules). What's listed comes from the table, so nothing can be
//! missing. How a long line is broken in the terminal is tested in `help_lines.rs`.

use std::fmt::Write as _;

use laros_diagnostics::words::{QuickFix, RowId, Topic, WordRow, all};

use super::{error_of, quick_fix, said};

const THE_ROWS: &str = "\
What the compiler says about each word of another language, by the code of the error and the place where
the word stands:

  the words of the row (its topic)
    What's wrong, here for its first word.
    - What to do: a line for each thing that the reader could have meant.
    What the quick fix writes, if the row has one, and the line that it's for.
";

const THE_TOPICS: &str = "\
What `laros explain` says about a word below its rows: how Laros does it, and an example.
";

#[test]
fn every_row_as_it_reads() {
    let rows: Vec<(RowId, &WordRow)> = all().collect();
    let section = |&(id, row): &(RowId, &WordRow)| {
        let code = error_of(id, row.words[0]).code();
        format!("{code}, {}", row.place.name())
    };
    // The code is what a section starts with, and the places of one code stay as the table has them.
    let mut sections: Vec<String> = Vec::new();
    for name in rows.iter().map(section) {
        if !sections.contains(&name) {
            sections.push(name);
        }
    }
    sections.sort_by_key(|name| name.split(',').next().map(String::from));
    let mut text = String::from(THE_ROWS);
    for name in sections {
        let _ = writeln!(text, "\n=== {name}");
        for (id, row) in rows.iter().filter(|row| section(row) == name) {
            push_row(&mut text, *id, row);
        }
    }
    insta::assert_snapshot!("every_row_as_it_reads", text);
}

fn push_row(text: &mut String, id: RowId, row: &WordRow) {
    let mut words = row.words.join(", ");
    if row.others.is_some() {
        words.push_str(", and others by their spelling");
    }
    let (wrong, help) = said(id, row.words[0]);
    let _ = writeln!(text, "\n  {words} ({})\n    {wrong}.", row.topic.name());
    for line in &help {
        let _ = writeln!(text, "    - {line}");
    }
    let what = match row.quick_fix {
        QuickFix::No => return,
        QuickFix::Own => String::from("by what stands there"),
        QuickFix::Swap(_) => {
            let mut written: Vec<String> = Vec::new();
            for word in row.words {
                let (code, _) = quick_fix(&error_of(id, word)).expect("what a swap writes");
                if !written.contains(&code) {
                    written.push(code);
                }
            }
            if written == [""] {
                String::from("takes it out")
            } else {
                written.join(", ")
            }
        }
    };
    let _ = write!(text, "    Quick fix: {what}");
    if help.len() > 1 {
        let _ = write!(text, " (line {})", row.fix_line + 1);
    }
    text.push('\n');
}

#[test]
fn every_topic_as_it_reads() {
    let mut text = String::from(THE_TOPICS);
    for topic in Topic::ALL {
        let _ = writeln!(
            text,
            "\n=== {}\n\n  {}\n",
            topic.name(),
            topic.explanation()
        );
        for line in topic.example().lines() {
            let _ = writeln!(text, "    {line}");
        }
    }
    insta::assert_snapshot!("every_topic_as_it_reads", text);
}
