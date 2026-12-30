//! What holds for every row, whatever it says: its words, its place and its quick fix (`docs/errors.md`,
//! What a row holds). A rule that a row breaks is listed with that row, and all of them at once.

use std::collections::{BTreeMap, BTreeSet};

use laros_diagnostics::Code;
use laros_diagnostics::words::{Place, QuickFix, RowId, Topic, all, row};

use super::{assert_of_every_row, error_of, in_backticks, quick_fix, said};

/// The words that stand where a name does, and whose quick fix goes by what's beside them. `laros-db` tests
/// each by hand, in `word_errors/quick_fixes.rs`, so a new one needs its tests there before it's added
/// here.
const FIXED_BY_WHAT_STANDS_THERE: [&str; 11] = [
    "JSON.stringify",
    "None",
    "console.error",
    "console.info",
    "console.log",
    "console.warn",
    "nil",
    "notFound",
    "props",
    "this",
    "undefined",
];

/// Whether what stands at `place` is a name, which name lookup finds.
const fn is_of_names(place: Place) -> bool {
    matches!(
        place,
        Place::Name
            | Place::CalledName
            | Place::CalledWord
            | Place::Line
            | Place::Tag
            | Place::Element
            | Place::Type
    )
}

/// Otherwise which of its answers a reader gets would be a matter of the table's order.
#[test]
fn a_word_stands_once_in_a_place() {
    let mut seen = BTreeMap::new();
    let mut twice = Vec::new();
    for (_, row) in all() {
        assert!(!row.words.is_empty(), "a row without a word: {row:?}");
        for word in row.words {
            let times = seen.entry((row.place, *word)).or_insert(0);
            *times += 1;
            if *times == 2 {
                twice.push(format!("{}: {word}", row.place.name()));
            }
        }
    }
    assert_eq!(twice, [""; 0]);
}

/// It's shown in backticks, in one line.
#[test]
fn a_word_is_what_the_reader_wrote_and_a_name_where_names_stand() {
    let is_name = |name: &str| {
        let mut chars = name.chars();
        let starts = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
        starts && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    assert_of_every_row(|_, row| {
        let is_right = |word: &str| {
            if is_of_names(row.place) {
                // Svelte's names, like `$state`, start with a `$`.
                let name = word.strip_prefix('$').unwrap_or(word);
                return name.split('.').all(is_name);
            }
            let is_shown = !word.contains(|c: char| c == '`' || c.is_control());
            !word.is_empty() && word.trim() == word && is_shown
        };
        let odd = row.words.iter().filter(|word| !is_right(word));
        odd.map(|word| format!("{word:?} can't be a word there"))
            .collect()
    });
}

/// The rows that a word finds by its spelling, each with some of the words.
const FOUND_BY_SPELLING: [(Place, &str, &[&str]); 10] = [
    (
        Place::Type,
        "int",
        &[
            "int8", "int64", "i8", "i128", "u16", "uint32", "f32", "f64", "float64",
        ],
    ),
    (
        Place::Type,
        "HTMLDivElement",
        &[
            "HTMLElement",
            "HTMLInputElement",
            "SVGElement",
            "SVGSVGElement",
        ],
    ),
    (
        Place::Type,
        "Dispatch",
        &["EventHandler", "MouseEventHandler", "ChangeEventHandler"],
    ),
    (
        Place::Type,
        "HTMLAttributes",
        &["ButtonHTMLAttributes", "AnchorHTMLAttributes"],
    ),
    (
        Place::Attribute,
        "onClick",
        &["onKeyDown", "onMouseEnter", "onSubmit", "onBlur"],
    ),
    (
        Place::Attribute,
        "@click",
        &["@submit", "@submit.prevent", "@update:value"],
    ),
    (Place::Attribute, ":href", &[":title", ":key", ":style"]),
    (Place::Attribute, "use:tooltip", &["use:clickOutside"]),
    (
        Place::Attribute,
        "transition:fade",
        &["transition:fly", "transition:fade|local"],
    ),
    (
        Place::Package,
        "next",
        &["next/navigation", "svelte/store", "react-dom/client"],
    ),
];

/// Words that look like those, or like ones that stand in the table, and that no row is about.
const FOUND_NOWHERE: [&str; 31] = [
    "",
    " ",
    "date",
    "DATE",
    "Date ",
    "Date.",
    ".now",
    "total",
    "Math.floor",
    "int7",
    "int",
    "i3",
    "u",
    "f16x",
    "price32",
    "HTMLDivElements",
    "HTML",
    "MyHTMLElement",
    "HTML<b>Element",
    "Handler",
    "MouseEventHandlers",
    "saveEventHandler",
    "HTMLAttribute",
    "on",
    "once",
    "online",
    "on:click",
    "onclicked",
    "click",
    "class",
    "href",
];

#[test]
fn a_word_is_found_in_its_own_place_as_its_written() {
    let table: BTreeMap<(Place, &str), RowId> = all()
        .flat_map(|(id, row)| row.words.iter().map(move |word| ((row.place, *word), id)))
        .collect();
    let places: BTreeSet<Place> = table.keys().map(|(place, _)| *place).collect();
    let words: BTreeSet<&str> = table.keys().map(|(_, word)| *word).collect();
    for &place in &places {
        // The rows that also have words by their spelling.
        let by_spelling: Vec<RowId> = all()
            .filter(|(_, row)| row.place == place && row.others.is_some())
            .map(|(id, _)| id)
            .collect();
        for &word in &words {
            let found = row(word, place);
            let own = table.get(&(place, word)).copied();
            let is_by_spelling = found.is_some_and(|id| {
                let is_one = id.row().others.is_some_and(|is_one| is_one(word));
                by_spelling.contains(&id) && is_one
            });
            assert!(
                found == own || own.is_none() && is_by_spelling,
                "{word} as a {}",
                place.name()
            );
        }
        for word in FOUND_NOWHERE {
            let is_there = table.contains_key(&(place, word));
            assert_eq!(
                row(word, place).is_some(),
                is_there,
                "{word:?} as a {}",
                place.name()
            );
        }
    }
    // `Unit` is a place of a sign alone, so none of the names stands there.
    assert_eq!(row("Date", Place::Unit), None);
}

#[test]
fn a_word_thats_told_by_its_spelling_has_the_row_of_the_others_like_it() {
    let mut tried = BTreeSet::new();
    for (place, like, words) in FOUND_BY_SPELLING {
        let expected = row(like, place).unwrap_or_else(|| panic!("`{like}` has no row"));
        tried.insert((place, expected.row().words[0]));
        for word in words {
            assert_eq!(row(word, place), Some(expected), "{word}");
            for other in [Place::Name, Place::Statement, Place::MarkupWord] {
                assert_eq!(row(word, other), None, "{word} as a {}", other.name());
            }
        }
    }
    let rows: BTreeSet<(Place, &str)> = all()
        .filter(|(_, row)| row.others.is_some())
        .map(|(_, row)| (row.place, row.words[0]))
        .collect();
    assert_eq!(tried, rows, "each row that goes by spelling is tried here");
}

/// A row has no code of its own: it says what's wrong at a place, and the place has the code.
#[test]
fn the_place_gives_the_code() {
    assert_of_every_row(|id, row| {
        let code = match row.place {
            Place::Name
            | Place::CalledName
            | Place::Line
            | Place::Tag
            | Place::Element
            | Place::BehindIs => Code::F008,
            Place::CalledWord => Code::F056,
            Place::Type => Code::F034,
            Place::Import | Place::Package => Code::F024,
            Place::Parameter => Code::S188,
            Place::BehindType => Code::S152,
            Place::Comment => Code::S003,
            Place::Statement
            | Place::Declaration
            | Place::Arm
            | Place::Top
            | Place::Before
            | Place::Between
            | Place::Behind
            | Place::Lambda
            | Place::List
            | Place::Record
            | Place::Call
            | Place::MarkupWord
            | Place::Attribute
            | Place::Unit => Code::S159,
            Place::PageText => Code::S191,
        };
        let odd = row.words.iter().map(|word| error_of(id, word).code());
        odd.filter(|&found| found != code)
            .map(|found| format!("has {found}, not {code}"))
            .collect()
    });
}

/// The reader sees what a quick fix writes, or that something goes, in the line of the help that it carries
/// out. Where they could have meant several things, it goes by one of them, so it isn't safe.
#[test]
fn a_quick_fix_writes_what_its_line_of_the_help_says() {
    assert_of_every_row(|id, row| {
        let mut wrong = Vec::new();
        if row.fix_line >= row.help.len() || row.quick_fix == QuickFix::No && row.fix_line != 0 {
            wrong.push(format!("line {} is for no quick fix", row.fix_line));
            return wrong;
        }
        for word in row.words {
            let found = quick_fix(&error_of(id, word));
            let (_, help) = said(id, word);
            let is_right = match (row.quick_fix, &found) {
                (QuickFix::Swap(_), Some((text, safe))) => {
                    let line = &help[row.fix_line];
                    let is_said = if text.is_empty() {
                        line.starts_with("Take it out") || line.contains(" take it out")
                    } else {
                        in_backticks(line).any(|code| code == text)
                    };
                    is_said && *safe == (help.len() == 1)
                }
                (QuickFix::Swap(_), None) => false,
                (QuickFix::No | QuickFix::Own, found) => found.is_none(),
            };
            if !is_right {
                wrong.push(format!("{help:?}, and the quick fix is {found:?}"));
            }
        }
        wrong
    });
}

/// A `…` in it would end up in the reader's program.
#[test]
fn what_a_quick_fix_writes_is_whole() {
    assert_of_every_row(|_, row| {
        let odd = row.words.iter().filter_map(|word| row.swapped(word));
        odd.filter(|code| code.contains(['…', '`']) || code.contains("...") || code.trim() != code)
            .map(|code| format!("{code:?} isn't whole"))
            .collect()
    });
}

#[test]
fn the_names_fixed_by_what_stands_there_are_the_ones_tested_by_hand() {
    let own = all().filter(|(_, row)| row.quick_fix == QuickFix::Own && is_of_names(row.place));
    let of_values = own.filter(|(_, row)| row.place != Place::Type);
    let words: BTreeSet<&str> = of_values.flat_map(|(_, row)| row.words).copied().collect();
    assert_eq!(words, BTreeSet::from(FIXED_BY_WHAT_STANDS_THERE));
}

/// "A topic has one explanation and one page of the documentation, which all its words share." One with
/// no word is a page that nothing leads to.
#[test]
fn every_topic_has_a_row() {
    let with_words: BTreeSet<Topic> = all().map(|(_, row)| row.topic).collect();
    let without = Topic::ALL
        .iter()
        .filter(|topic| !with_words.contains(topic));
    let names: Vec<&str> = without.map(|topic| topic.name()).collect();
    assert_eq!(names, [""; 0]);
}
