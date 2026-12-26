//! Where the error names a file, but `laros fix` writes nothing: "a file with a syntax error doesn't get one
//! until that's mended, since what it imports isn't sure before" (Language specification → Declarations →
//! Scope). Any other mistake in the file is no reason to wait.

use laros_diagnostics::{
    NoteId,
    messages::{S013, S020, S117},
};

use super::Missing::Name;
use super::{SHOP, after_an_edit, assert_shown, with_last};
use crate::{
    Expected, error, no_value_at_the_top, not_laros, unknown_or_text, unmark, wrong_letter,
};

const CART: (&str, &str) = (
    SHOP,
    "function number cart() { return 1 }\nfunction number total() { return 2 }\nnumber limit = 5\n",
);

/// The declaration that misses `cart`, and what a file starts with once its import is written.
const USE: &str = "function number f() { return «cart»() }\n";
const IMPORT: &str = "import { cart } from \"~/lib/shop\"\n\n";

/// Syntax errors, each as what's written above [`USE`], its error, and the same without the mistake.
fn syntax_errors() -> Vec<(&'static str, Expected, &'static str)> {
    let constants = wrong_letter("a variable", "total").rewritten_as("total");
    let place = NoteId::AfterWord.with(["total"]);
    let no_comma = error(S020::Comma { place }).rewritten_as(",");
    vec![
        ("number «Total» = 5\n", constants, "number total = 5\n"),
        (
            "number «größe» = 5\n",
            error(S013::OtherLetters { found: "größe" }),
            "number size = 5\n",
        ),
        (
            "record Order { number n }\nOrder «all»\n",
            no_value_at_the_top("Order all", None),
            "record Order { number n }\nOrder all = Order { n: 1 }\n",
        ),
        (
            "import { total«» limit } from \"./shop\"\n",
            no_comma,
            "import { total, limit } from \"./shop\"\n",
        ),
        (
            "number n = 1\n«import» { total } from \"./shop\"\n",
            error(S117 {}),
            "import { total } from \"./shop\"\nnumber n = 1\n",
        ),
    ]
}

#[test]
fn a_file_with_a_syntax_error_is_told_the_import_and_gets_it_once_that_is_mended() {
    let told = Name.told_of("cart", &[SHOP]);
    for (wrong, syntax_error, mended) in syntax_errors() {
        println!("{wrong}");
        for above in [true, false] {
            let of = |other: &str| {
                if above {
                    format!("{other}{USE}")
                } else {
                    format!("{USE}{other}")
                }
            };
            // An import can only stand above.
            if !above && wrong.contains("import") {
                continue;
            }
            let mut errors = vec![syntax_error.clone(), told.clone()];
            if !above {
                errors.reverse();
            }
            assert_shown(&[CART, ("lib/a.lr", &of(wrong))], &errors);
            let mended = of(mended);
            let written = if mended.starts_with("import { total") {
                told.clone().inserting("cart, ", "total")
            } else {
                Name.shared_by("cart", &[SHOP])
            };
            assert_shown(&[CART, ("lib/a.lr", &mended)], &[written]);
        }
    }
}

/// The edit takes this file's error away and no other one: what's wrong elsewhere stays as it was.
#[track_caller]
fn assert_leaves(files: &[(&str, &str)], errors: &[Expected], left: &[Expected]) {
    assert_shown(files, errors);
    let (_, marked) = files.last().expect("a file");
    let after = after_an_edit(files).expect("an edit");
    assert_eq!(after, format!("{IMPORT}{}", unmark(marked).0));
    // The marks of the errors that are left, which are all but the one of `cart`.
    let marked = marked.replace("«cart»", "cart");
    assert_shown(&with_last(files, &format!("{IMPORT}{marked}")), left);
}

#[test]
fn a_file_with_a_mistake_of_another_kind_gets_the_import() {
    let told = Name.shared_by("cart", &[SHOP]);
    for (other, its_error) in [
        ("function void g() { «print»(\"a\") }\n", not_laros("print")),
        (
            "function void g() { log.info(«nobodys») }\n",
            unknown_or_text("nobodys"),
        ),
    ] {
        let file = format!("{USE}{other}");
        let files = [CART, ("lib/a.lr", &*file)];
        assert_leaves(&files, &[told.clone(), its_error.clone()], &[its_error]);
    }
}

/// What the other file shares is what its declarations say, and those can be read.
#[test]
fn a_syntax_error_in_the_file_that_has_the_name_does_not_keep_the_import_away() {
    let no_value = no_value_at_the_top("Order all", None);
    let shop = format!("{}record Order {{ number n }}\nOrder «all»\n", CART.1);
    let files = [(SHOP, &*shop), ("lib/a.lr", USE)];
    let told = Name.shared_by("cart", &[SHOP]);
    assert_leaves(&files, &[no_value.clone(), told], &[no_value]);
}
