//! A design token's value on the line below its `:`. "`DesignToken = identifier ":" ( string_lit |
//! css_number )`" (Language specification → Declarations → Other declarations), and "a line break
//! after any other token" than the ones a statement can end with "continues the statement" (Lexical
//! structure → Statements and line breaks, rule 1). A `:` is none of those. So a value reads the
//! same below it as beside it, a number with its unit too.

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check};

/// Every form a token's value has.
const VALUES: [&str; 10] = [
    "4px",
    "1.5rem",
    "700",
    "50%",
    "0",
    "1_000px",
    "200ms",
    "\"#111\"",
    "\"0 1px 2px black\"",
    "\"a: b\"",
];

/// What may stand between the `:` and its value.
const BREAKS: [&str; 6] = [
    "\n",
    "\n      ",
    "\r\n      ",
    "\n\n\n      ",
    " <!-- a: 1px -->\n      ",
    "\n      <!-- a: 1px -->\n      ",
];

/// Texts with `§` for a `:` and a value.
const PLACES: [&str; 7] = [
    "tokens {\n  space {\n    list§\n  }\n}\nnumber n = 1\n",
    "tokens {\n  space {\n    list§\n    next: 8px\n    last: \"b\"\n  }\n  color { ink: \"#111\" }\n}\n",
    "tokens {\n  space {\n    first: 8px\n    list§\n  }\n}\n",
    "tokens { space { list§ } }\n",
    "tokens { space { list§; next: 8px } }\n",
    "theme Dark {\n  space {\n    list§\n    next: 8px\n  }\n}\n",
    "tokens { space { list§\n    next§\n  }\n}\n",
];

#[test]
fn a_tokens_value_below_its_colon_reads_as_the_one_beside_it() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for value in VALUES {
            let with = |between: &str| text.replace('§', &format!(":{between}{value}"));
            let beside = check(Entry::File, &with(" "));
            assert_eq!(beside.diags, [], "{value:?} in {text:?}");
            for between in BREAKS {
                let input = with(between);
                let below = check(Entry::File, &input);
                if !below.diags.is_empty() {
                    wrong.push(format!("{input:?}\n  {:?}", below.diags));
                } else if without_trivia(&below.root()) != without_trivia(&beside.root()) {
                    wrong.push(format!("{input:?}\n  another tree"));
                }
            }
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len() * BREAKS.len());
}
