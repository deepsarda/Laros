//! A long `else if` chain of `Ok(…)` and `Err(…)` in a lambda whose type nothing says: each value waits for the others
//! (Language specification → Expressions → Lambdas, rule 5), and reading them takes time linear in the text.

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, file_items, front_end_diagnostics, infer};
use laros_test_support::fuzz::growth::{Shape, Text, assert_linear};

const fn chain(
    name: &'static str,
    first: &'static str,
    more: &'static str,
    last: &'static str,
) -> Shape {
    Shape {
        name,
        levels: 0,
        before: first,
        open: more,
        middle: "",
        close: "",
        after: last,
    }
}

macro_rules! in_a_lambda {
    ($first:literal) => {
        concat!(
            "record Item { string name; number count }\n",
            "union LineError = Empty | TooMany(number most)\n",
            "function Result<string, LineError> check(Item i) { return Ok(i.name) }\n",
            "function void work(List<Item> items) {\n",
            "  items.map((Item i) => if (i.count == 0) ",
            $first
        )
    };
}

/// One case of each names its union, which says whose the others are: the first one or the last one.
const CHAINS: [Shape; 3] = [
    chain(
        "an `Err` in each branch, and the `?` in the last",
        in_a_lambda!("Err(LineError.Empty)"),
        " else if (i.count == #) Err(TooMany(#))",
        " else Ok(check(i)?))\n}\n",
    ),
    chain(
        "a `?` in each branch",
        in_a_lambda!("Err(Empty)"),
        " else if (i.count == #) Ok(check(i)?)",
        " else Err(LineError.Empty))\n}\n",
    ),
    chain(
        "a `return` for each number",
        in_a_lambda!("Err(LineError.Empty) else {\n"),
        "    if (i.count == #) { return Err(TooMany(#)) }\n",
        "    Ok(check(i)?)\n  })\n}\n",
    ),
];

const IN_ONE_ANOTHER: &str = "\
record Item { string name; number count }
union LineError = Empty | TooMany(number most)
function Result<number, LineError> check(Item i) { return Ok(i.count) }
function number work(List<Item> items, Item first) {
  return ";

/// The value of each lambda is a call with another lambda, or a line in it is. Behind each stands the call's `.length`,
/// so the call has a type, and the lambda is told none.
const NESTS: [Shape; 2] = [
    Shape {
        name: "lambdas in each other, each with an `Ok` behind the next one",
        levels: 2,
        before: IN_ONE_ANOTHER,
        open: "items.map((Item i#) => {\n    number n# = ",
        middle: "0",
        close: "\n    Ok(check(first)?)\n  }).length",
        after: "\n}\n",
    },
    Shape {
        name: "lambdas in each other, each with an `Ok` that holds the next one",
        levels: 2,
        before: IN_ONE_ANOTHER,
        open: "items.map((Item i#) => Ok(check(first)? + ",
        middle: "0",
        close: ")).length",
        after: "\n}\n",
    },
];

/// How many errors the front end and the type checker have on `text`, and how many values have no known type.
fn errors_and_values_without_a_type(text: &str) -> (usize, usize) {
    let path = FilePath::new("lib/a.lr").expect("a valid path");
    let mut db = LarosDb::new();
    db.set_file(path.clone(), text);
    let file = db.laros_file(&path).expect("a Laros file");
    let mut found = (front_end_diagnostics(&db, file).len(), 0);
    for item in &file_items(&db, file).items {
        let result = infer(&db, ItemId::new(&db, item.key.clone()));
        found.0 += result.diagnostics.len();
        let types = result.block.expr_ty.iter();
        found.1 += types.filter(|(_, ty)| ty.contains_unknown()).count();
    }
    found
}

#[test]
fn a_long_chain_of_results_in_a_lambda_takes_time_linear_in_its_length() {
    for chain in &CHAINS {
        let text = Text::from(chain).text(50);
        assert_eq!(errors_and_values_without_a_type(&text), (0, 0), "{chain:?}");
    }
    assert_linear("results in a lambda", &CHAINS, |text| {
        let _ = errors_and_values_without_a_type(text);
    });
}

#[test]
fn results_in_lambdas_in_one_another_take_time_linear_in_their_depth() {
    for nest in &NESTS {
        let text = Text::from(nest).text(20);
        assert_eq!(errors_and_values_without_a_type(&text), (0, 0), "{nest:?}");
    }
    assert_linear("results in nested lambdas", &NESTS, |text| {
        let _ = errors_and_values_without_a_type(text);
    });
}
