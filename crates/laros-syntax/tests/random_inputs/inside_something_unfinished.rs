//! Each text that the compiler's own tests are about, inside something that nothing closes, as while
//! somebody is still writing. The parser then reads that part twice, the second time by its lines. Two
//! of the texts, read well everywhere else, once made it stand still there for good. A random draw
//! seldom hits two in thousands, so every text goes into every place.

use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, test_texts};

use crate::invariants::{entry_named, errors_of};
use crate::printed::Printer;

/// The entry, and what stands before and after the text: a block's `{`, a hole that a line break
/// ends, and a hole and a tag that go on to the end.
pub(crate) const PLACES: [(&str, &str, &str); 3] = [
    ("file", "component C() {\n  ", ""),
    ("file", "component C() {\n  @{", "\n}\n"),
    ("content", "<p title=@{", ""),
];

/// How many texts one case holds: a thread for one alone costs more than its check.
const TEXTS_IN_A_CASE: usize = 20;

#[test]
fn each_text_of_the_tests_is_read_to_its_end_inside_something_unfinished() {
    let texts = &test_texts().texts;
    let inputs = PLACES.iter().flat_map(|(entry, before, after)| {
        texts.chunks(TEXTS_IN_A_CASE).map(move |texts| {
            let whole = |text| ((*entry).to_owned(), format!("{before}{text}{after}"));
            Input {
                files: texts.iter().map(whole).collect(),
            }
        })
    });
    Fuzz::new("unfinished syntax", 0).run_each(inputs.collect(), check);
}

/// What a crash or a parser that stands still breaks: each text is parsed, its tree holds it whole, and
/// every error of it can be said. The random mix holds these texts to every other property, and takes
/// several times as long for each.
fn check(input: &Input) -> Result<Exercised, Failure> {
    let texts = input.files.iter().map(|(entry, text)| {
        let (parsed, errors) = errors_of(entry, text);
        if parsed.syntax().text() != text.as_str() {
            let tree = format!("tree text {:?}", parsed.syntax().text().to_string());
            let signature = "the tree's text isn't the input";
            return Err(Failure::new("lossless", signature, tree));
        }
        let printer = Printer::new(&parsed, text);
        for error in &errors {
            let _ = (printer.message(error), printer.fix(error));
        }
        Ok(entry_named(entry))
    });
    texts.collect()
}
