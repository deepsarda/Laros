//! What people write in a `match` that they know from a `switch`, in programs whose names are all declared:
//! `case Free:`, `default:`, and an `if` or a `for` that gives no value where the `match` needs one. Each
//! case is read whole, so its lines have no errors of their own, and nor has what's below the `match`.
//! In front of a `=>`, `default` is a name that takes any value, so that's correct.

use laros_diagnostics::{Message, messages::S094, words::Place::Arm, words::row};

use super::{File, Found, NoSource, assert_all, error_of_row, unmarked};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

const DECLARED: &str = "\
union Plan = Free | Pro | Team(number seats)
List<number> counts = [1, 2]
boolean open = true
function void save() { log.info(\"saved\") }
function void stop(number code) { log.info(\"stopped\", code: code) }
";

/// A program below what's declared, and the marks in it.
fn program(file: &str) -> (String, Vec<std::ops::Range<usize>>) {
    unmarked(&format!("{DECLARED}{file}"))
}

/// The error of the row of the word that's written at each mark: `case` or `default`.
fn of_words(text: &str, marks: Vec<std::ops::Range<usize>>) -> Vec<Found> {
    marks
        .into_iter()
        .map(|mark| {
            let word = text[mark.clone()].to_owned();
            let row = row(&word, Arm).unwrap_or_else(|| panic!("no row for {word} as an arm"));
            error_of_row(row, &word, text, mark)
        })
        .collect()
}

#[test]
fn each_case_of_a_switch_is_one_error_and_is_read_whole() {
    let files: [File<'_>; 9] = [
        (
            LR,
            "function string go(Plan plan) {\n  return match (plan) {\n    «case» Free: \"free\"\n    «case» Pro: \"pro\"\n    «default»: \"team\"\n  }\n}\n",
        ),
        (
            LR,
            "function string go(Plan plan) {\n  return match (plan) {\n    «case» Free => \"free\"\n    «case» Pro => \"pro\"\n    default => \"team\"\n  }\n}\n",
        ),
        // Only one of them. The others are as Laros has them.
        (
            LR,
            "function string go(Plan plan) {\n  return match (plan) {\n    Free => \"free\"\n    «case» Pro => \"pro\"\n    Team(seats) => \"team of @{seats}\"\n  }\n}\n",
        ),
        // What a case holds in parentheses is known in it.
        (
            LR,
            "function number go(Plan plan) {\n  return match (plan) {\n    «case» Team(seats): seats + 1\n    «default»: 0\n  }\n}\n",
        ),
        // Several lines, without braces and with them. What one of them declares is known below it.
        (
            LR,
            "function void go(Plan plan) {\n  match (plan) {\n    «case» Free:\n      save()\n      log.info(\"free\")\n    «case» Team(seats):\n      number total = seats * 2\n      log.info(\"team\", total: total)\n      stop(total)\n    «default»:\n      save()\n  }\n  save()\n}\n",
        ),
        (
            LR,
            "function void go(Plan plan) {\n  match (plan) {\n    «case» Free: {\n      save()\n      log.info(\"free\")\n    }\n    «default»: {\n      number total = 2\n      stop(total)\n    }\n  }\n  save()\n}\n",
        ),
        (
            LR,
            "function string go(string name) {\n  return match (name) {\n    «case» \"a\": \"first\"\n    «case» \"b: c\": \"d: e\"\n    «default»: name\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C(Plan plan) {\n  match (plan) {\n    «case» Free: <p>Free: a</p>\n    «default»: <p>Paid</p>\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C(Plan plan) {\n  <div>\n    @match (plan) {\n      «case» Free => <p>Free</p>\n      default => <p>Paid</p>\n    }\n    <p>a case: b</p>\n  </div>\n}\n",
        ),
    ];
    assert_all(|wrong| {
        for (path, file) in files {
            let (text, marks) = program(file);
            let expected = of_words(&text, marks);
            wrong.check_shown((path, &text), &expected);
        }
    });
}

#[test]
fn case_and_default_are_names_like_any_other_in_a_match() {
    let files: [File<'_>; 8] = [
        (
            LR,
            "function number go(number case, number default) {\n  return match (case) {\n    1 => case\n    2 => default + 1\n    _ => case + default\n  }\n}\n",
        ),
        (
            LR,
            "function number go(number width) {\n  return match (width) {\n    1 => 2\n    default => default\n  }\n}\n",
        ),
        // A name that takes any value, also where nothing uses it.
        (
            LR,
            "function string go(string width) {\n  return match (width) {\n    \"a\" => \"first\"\n    default => \"other\"\n  }\n}\n",
        ),
        (
            LR,
            "function void go(number width) {\n  match (width) { 1 => save(); default => stop(2) }\n  match (width) {\n    1 => save()\n    default => {\n      save()\n      stop(2)\n    }\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C(string width) {\n  <div>\n    @match (width) {\n      \"a\" => <p>first</p>\n      default => <p>other</p>\n    }\n  </div>\n}\n",
        ),
        (
            LR,
            "function number go(Plan plan) {\n  return match (plan) {\n    Team(case) => case\n    Free => 0\n    Pro => 1\n  }\n}\n",
        ),
        (
            LR,
            "function string go(string width) {\n  return match (width) {\n    \"case\" => \"case a:\"\n    \"default\" => \"default:\"\n    _ => \"\"\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C(Plan plan) {\n  match (plan) {\n    Free => <p>case Free: default: a</p>\n    Pro => <p>b</p>\n    Team(seats) => <p>@{seats}</p>\n  }\n}\n",
        ),
    ];
    assert_all(|wrong| {
        for (path, file) in files {
            let (text, _) = program(file);
            wrong.check_shown((path, &text), &[]);
        }
    });
}

/// The error `says` at `mark`.
fn error(says: impl Into<Message>, mark: std::ops::Range<usize>) -> Found {
    let says = says.into();
    Found {
        code: says.code(),
        range: Some(mark),
        said: [says.text(&NoSource), says.help(&NoSource)],
        fixed: None,
    }
}

/// `match (…) { 1 => if (open) { 2 }; _ => 3 }` gives nothing for some of its values.
#[test]
fn a_case_without_a_value_is_one_error_where_the_match_gives_one() {
    let places = [
        "function void go(number n) {\n  number a = §\n  stop(a)\n}\n",
        "function number go(number n) {\n  return §\n}\n",
        "function void go(number n) {\n  stop(§)\n}\n",
        "function List<number> go(number n) {\n  return [1, §]\n}\n",
        "function number go(number n) {\n  return if (open) § else 1\n}\n",
        "function void go(number n) {\n  log.info(\"a @{§} b\")\n}\n",
    ];
    let arms: [(&str, Message); 3] = [
        ("«if» (open) { 2 }", S094::If {}.into()),
        (
            "if (open) { 2 } else «if» (n > 1) { 3 }",
            S094::If {}.into(),
        ),
        (
            "«for» (number a of counts) { stop(a) }",
            S094::Loop {}.into(),
        ),
    ];
    assert_all(|wrong| {
        for place in places {
            for (arm, says) in &arms {
                for cases in ["{ 1 => §; _ => 3 }", "{\n    1 => §\n    _ => 3\n  }"] {
                    // A value in a string ends on its line.
                    if place.contains("@{") && cases.contains('\n') {
                        continue;
                    }
                    let choice = format!("match (n) {}", cases.replace('§', arm));
                    let (text, marks) = program(&place.replace('§', &choice));
                    let expected = error(says.clone(), marks[0].clone());
                    wrong.check_shown((LR, &text), &[expected]);
                }
            }
        }
    });
}

/// Where nothing uses the value of the `match`, a case needs none. And in markup an `if` may show nothing.
#[test]
fn a_case_without_a_value_is_correct_where_the_match_gives_none() {
    let files: [File<'_>; 4] = [
        (
            LR,
            "function void go(number n) {\n  match (n) {\n    1 => if (open) { save() }\n    2 => for (number a of counts) { stop(a) }\n    _ => save()\n  }\n}\n",
        ),
        (
            LR,
            "function void go(number n) {\n  counts.forEach((number a) => { match (a) { 1 => if (open) { save() }; _ => stop(n) } })\n}\n",
        ),
        (
            COMPONENT,
            "component C(number n) {\n  match (n) {\n    1 => if (open) { <p>a</p> }\n    2 => for (number a of counts; key a) { <p>@{a}</p> }\n    _ => <p>b</p>\n  }\n}\n",
        ),
        (
            COMPONENT,
            "component C(number n) {\n  <div>@match (n) { 1 => if (open) { <p>a</p> }; _ => <p>b</p> }</div>\n}\n",
        ),
    ];
    assert_all(|wrong| {
        for (path, file) in files {
            let (text, _) = program(file);
            wrong.check_shown((path, &text), &[]);
        }
    });
}
