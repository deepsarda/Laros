//! Checking every example, and naming each one that fails: where it stands in the document, its
//! entry, and each error that shouldn't be there or is missing. When none fails, the report says
//! what was checked and what wasn't, so a pass claims no more than it covers.

use laros_docs::{DESIGN_DOC_PATH, DocExample, Entry, ExtractionResult};

use crate::check::{ExampleCheck, check_example};
use crate::messages::MessageCheck;

/// Checks every example of `extracted`: a summary when each one parses as the document marks
/// it, else a report of every failing one.
pub(crate) fn check_all(extracted: &ExtractionResult) -> Result<String, String> {
    if extracted.examples.is_empty() {
        return Err(format!(
            "expected Laros examples in {DESIGN_DOC_PATH}, found 0"
        ));
    }
    let checks: Vec<(&DocExample, ExampleCheck)> = extracted
        .examples
        .iter()
        .map(|ex| (ex, check_example(ex)))
        .collect();
    let failures: Vec<String> = checks
        .iter()
        .filter(|(_, check)| !check.passed())
        .map(|(ex, check)| failure_report(ex, check))
        .collect();
    if failures.is_empty() {
        let checks: Vec<ExampleCheck> = checks.into_iter().map(|(_, check)| check).collect();
        return Ok(summary(&checks, extracted.standalone_message_fences));
    }
    Err(format!(
        "{} of {} Laros examples in {DESIGN_DOC_PATH} don't parse as the document marks them \
         (a line marked `<!-- syntax error` has exactly one syntax error, a line marked \
         `<!-- error` may have one of the validation pass, and no other line has either, but for \
         S035 in a section marked *(later)*):\n\n{}",
        failures.len(),
        checks.len(),
        failures.join("\n\n")
    ))
}

/// What the test checked, and what it left unchecked: `standalone_fences` is how many fences of
/// messages follow no example.
fn summary(checks: &[ExampleCheck], standalone_fences: usize) -> String {
    let total = |of: fn(&ExampleCheck) -> usize| checks.iter().map(of).sum::<usize>();
    let fences = |state: &MessageCheck| checks.iter().filter(|c| c.messages == *state).count();
    let per_entry: Vec<String> = Entry::ALL
        .iter()
        .map(|&entry| {
            let count = checks.iter().filter(|check| check.entry == entry).count();
            format!("{} {count}", entry.name())
        })
        .collect();
    format!(
        "{} Laros examples parsed from {DESIGN_DOC_PATH} ({})\n  \
         checked: {} `syntax error` marks, each met by one syntax error; {} `error` marks met by \
         the validation pass; {} message fences, word for word\n  \
         NOT checked, since types and names aren't yet: {} `error` and `warning` marks; {} \
         message fences after an example; {standalone_fences} message fences after none\n  \
         NOT checked, since the parser skips a feature that ships later: what {} refused blocks \
         hold",
        checks.len(),
        per_entry.join(", "),
        total(|check| check.expected),
        total(|check| check.validated),
        fences(&MessageCheck::Same),
        total(|check| check.unchecked_marks),
        fences(&MessageCheck::Unchecked),
        total(|check| check.later),
    )
}

/// One failing example: where its fence opens, its entry and its section, then each thing wrong
/// with it, with its line in the document.
fn failure_report(ex: &DocExample, check: &ExampleCheck) -> String {
    let mut out = format!(
        "{} ({} entry, section \"{}\")",
        ex.start_line,
        check.entry.name(),
        ex.section()
    );
    for finding in &check.unexpected {
        let place = match (finding.line, finding.range) {
            (Some(line), Some((start, end))) => format!(
                "{} (example line {line}, bytes {start}..{end})",
                ex.doc_line(line)
            ),
            _ => String::from("(no range)"),
        };
        out.push_str(&format!(
            "\n  unexpected {} at {place}: {}",
            finding.code, finding.message
        ));
    }
    for &line in &check.unmet_marks {
        out.push_str(&format!(
            "\n  marked `<!-- syntax error` at {} (example line {line}), but no syntax error starts on it",
            ex.doc_line(line)
        ));
    }
    for &line in &check.loose_text {
        out.push_str(&format!(
            "\n  text beside the markup at {} (example line {line}): a fence that starts with an \
             `@` statement is a tag's content, where code is read as text; put code in a fence of \
             its own, and text in a tag",
            ex.doc_line(line)
        ));
    }
    if let MessageCheck::Differ { document, compiler } = &check.messages {
        out.push_str(&format!(
            "\n  the messages after it aren't the compiler's:{}{}",
            message_lines("the document", document),
            message_lines("the compiler", compiler)
        ));
    }
    out
}

/// Each of `messages` on a line of its own, after `whose` it is.
fn message_lines(whose: &str, messages: &[String]) -> String {
    messages
        .iter()
        .map(|message| format!("\n    {whose}: {message}"))
        .collect()
}

mod tests {
    use laros_docs::{DocLine, extract_from_markdown};

    use super::*;

    fn examples(markdown: &str) -> ExtractionResult {
        extract_from_markdown(markdown, &[]).expect("valid markdown")
    }

    #[test]
    fn a_failing_example_is_named_by_its_line_its_entry_its_section_and_each_error() {
        // The first example passes, and the second fails twice: a `-` line without a mark, and
        // a marked line that parses.
        let markdown = "\
# Language
```
number a = 1
```
## Lexical structure
### Line breaks
```
number change = paid
  - discount
number left = 1 <!-- syntax error: but it parses -->
```
";
        assert_eq!(
            check_all(&examples(markdown)),
            Err(format!(
                "1 of 2 Laros examples in docs/design.md don't parse as the document marks them \
                 (a line marked `<!-- syntax error` has exactly one syntax error, a line marked \
                 `<!-- error` may have one of the validation pass, and no other line has either, \
                 but for S035 in a section marked *(later)*):\n\n\
                 {} (body entry, section \"Language → Lexical structure → Line breaks\")\n  \
                 unexpected S017 at {} (example line 2, bytes 23..24): this line starts with `-`, \
                 which could subtract from the line above or start a new value\n  \
                 marked `<!-- syntax error` at {} (example line 3), but no syntax error starts on it",
                DocLine(7),
                DocLine(9),
                DocLine(10)
            ))
        );
    }

    #[test]
    fn a_passing_list_is_counted_by_entry_with_its_marks_and_its_later_features() {
        let markdown = "\
```
number change = paid
  - discount <!-- syntax error: this could subtract -->
```
```
page Shop() { ... }
```
# Translations *(later)*
```
messages {
  signOut() = \"Sign out\"
}
```
";
        assert_eq!(
            check_all(&examples(markdown)),
            Ok(String::from(
                "3 Laros examples parsed from docs/design.md (file 2, body 1, match arms 0, \
                 content 0, config entries 0)\n  \
                 checked: 1 `syntax error` marks, each met by one syntax error; 0 `error` marks \
                 met by the validation pass; 0 message fences, word for word\n  \
                 NOT checked, since types and names aren't yet: 0 `error` and `warning` marks; 0 \
                 message fences after an example; 0 message fences after none\n  \
                 NOT checked, since the parser skips a feature that ships later: what 1 refused \
                 blocks hold"
            ))
        );
    }

    #[test]
    fn no_examples_at_all_is_a_failure() {
        assert_eq!(
            check_all(&examples("")),
            Err(String::from(
                "expected Laros examples in docs/design.md, found 0"
            ))
        );
    }
}
