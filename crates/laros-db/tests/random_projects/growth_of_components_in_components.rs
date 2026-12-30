//! Components that show others many times, or for many levels. Whether the markup of one fits where it's used is asked
//! of all that it shows, so each level more would take longer than the one before if nothing kept what's been asked
//! already (Compiler → 20. The parse-back check → Where two pieces of markup meet).

use std::thread;

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, file_items, fit_checks, front_end_diagnostics, parse_back};
use laros_diagnostics::Code;
use laros_test_support::fuzz::growth::{Shape, Text, assert_linear};

use crate::growth_of_types_in_types::numbered;

/// The text of one file. `7+1` is the next component's number, and a `#` in `after` is the last one's.
const fn file(name: &'static str, [before, open, after]: [&'static str; 3]) -> Shape {
    Shape {
        name,
        levels: 0,
        before,
        open,
        middle: "",
        close: "",
        after,
    }
}

const CHAIN_WITH_A_MISTAKE: Shape = file(
    "components that each show the next, the last of which doesn't fit in the first",
    [
        "component Home() { <p><Box0 /></p> }\n",
        "component Box#() { <span><Box#+1 /></span> }\n",
        "component Box#() { <div>.</div> }\n",
    ],
);

/// Each with how many errors it has where it's written three times. All of them say what can't stand in a `<p>`.
const FILES: [(Shape, usize); 4] = [
    (
        file(
            "uses of a component",
            [
                "component Dot() { <i>.</i> }\ncomponent Row() {\n  <p>\n",
                "    <Dot />\n",
                "  </p>\n}\n",
            ],
        ),
        0,
    ),
    (
        file(
            "uses of a component that doesn't fit there",
            [
                "component Dot() { <div>.</div> }\ncomponent Row() {\n  <p>\n",
                "    <Dot />\n",
                "  </p>\n}\n",
            ],
        ),
        3,
    ),
    (
        file(
            "components that each show the next",
            [
                "component Home() { <p><Box0 /></p> }\n",
                "component Box#() { <span><Box#+1 /></span> }\n",
                "component Box#() { <i>.</i> }\n",
            ],
        ),
        0,
    ),
    (CHAIN_WITH_A_MISTAKE, 1),
];

/// The errors in the names and the markup of the file `text`.
fn errors(text: &str) -> Vec<Code> {
    let path = FilePath::new("components/a.component.lr").expect("a valid path");
    let mut db = LarosDb::new();
    db.set_file(path.clone(), numbered(text));
    let file = db.laros_file(&path).expect("a Laros file");
    let mut errors = front_end_diagnostics(&db, file).to_vec();
    for item in file_items(&db, file).all_items() {
        let item = ItemId::new(&db, item.key.clone());
        errors.extend(parse_back(&db, item).iter().cloned());
        errors.extend(fit_checks(&db, item).iter().cloned());
    }
    errors.iter().map(|error| error.code()).collect()
}

#[test]
fn checking_components_in_components_takes_time_linear_in_their_number() {
    for (file, count) in &FILES {
        let found = errors(&Text::from(file).text(3));
        assert_eq!(found, vec![Code::H003; *count], "{file:?}");
    }
    assert_linear(
        "checking components in components",
        &FILES.map(|(file, _)| file),
        |text| {
            let _ = errors(text);
        },
    );
}

/// On a thread with a stack of 1 MiB, as the main thread of Windows has.
#[test]
fn thousands_of_components_that_each_show_the_next_are_checked() {
    let text = Text::from(&CHAIN_WITH_A_MISTAKE).text(3_000);
    let check = move || assert_eq!(errors(&text), [Code::H003]);
    let thread = thread::Builder::new().stack_size(1 << 20).spawn(check);
    thread.expect("a thread").join().expect("no panic");
}
