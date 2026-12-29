//! What the list says is true, and it only gets shorter.

use super::{Counts, read, report, without_what_is_gone, written};

const LIST: &str = "\
Errors left in correct programs: 9
What the list holds,
over two lines.

apps/a b  T010  4
apps/a b  T011  2
words/between: ? :/lookalike  T010  3
";

fn counts(of_each: &[(&str, &str, usize)]) -> Counts {
    let of_each = of_each.iter();
    let of_each = of_each.map(|&(program, code, count)| ((program.into(), code.into()), count));
    of_each.collect()
}

fn listed() -> Counts {
    counts(&[
        ("apps/a b", "T010", 4),
        ("apps/a b", "T011", 2),
        ("words/between: ? :/lookalike", "T010", 3),
    ])
}

/// What a run says of `list` when there are `found`, each printed as its program and code.
fn said(list: &str, found: &Counts) -> String {
    report(list, found, |(program, code)| {
        format!("<{code} of {program}>\n")
    })
}

#[test]
fn the_list_is_read_as_it_is_written() {
    assert_eq!(read(LIST), listed());
    assert_eq!(written(LIST, &listed()), LIST);
    assert_eq!(said(LIST, &listed()), "");

    let empty = "Errors left in correct programs: 0\nWhat the list holds,\nover two lines.\n";
    assert_eq!(written(LIST, &Counts::new()), empty);
    assert_eq!(read(empty), Counts::new());
}

/// One more of a kind that the list has, a new kind, and one in a program that had none.
#[test]
fn an_error_that_is_not_on_the_list_is_shown_below_the_total() {
    let found = counts(&[
        ("apps/a b", "T010", 5),
        ("apps/a b", "T011", 2),
        ("apps/a b", "T012", 1),
        ("apps/c", "F007", 2),
        ("words/between: ? :/lookalike", "T010", 3),
    ]);
    let expected = "\
Errors in correct programs: 13. The list has 9.

apps/a b: 1 new T010, of these 5:
<T010 of apps/a b>

apps/a b: 1 new T012, of these 1:
<T012 of apps/a b>

apps/c: 2 new F007, of these 2:
<F007 of apps/c>
";
    assert_eq!(said(LIST, &found), expected);
    // What only takes away adds none of them.
    assert_eq!(without_what_is_gone(&listed(), &found), listed());
}

/// As many errors as before, but others: neither hides the other.
#[test]
fn a_line_that_says_more_than_there_are_must_go_or_be_lowered() {
    let found = counts(&[("apps/a b", "T010", 1), ("apps/c", "T010", 8)]);
    let expected = "\
Errors in correct programs: 9. The list has 9.

apps/c: 8 new T010, of these 8:
<T010 of apps/c>

Fewer than the list has. `LAROS_UPDATE_RECORDS=1` takes them off:
apps/a b  T010  4, and now 1
apps/a b  T011  2, and now 0
words/between: ? :/lookalike  T010  3, and now 0
";
    assert_eq!(said(LIST, &found), expected);
    let shorter = without_what_is_gone(&listed(), &found);
    assert_eq!(shorter, counts(&[("apps/a b", "T010", 1)]));
    assert!(written(LIST, &shorter).starts_with("Errors left in correct programs: 1\nWhat"));
}

/// As after a merge of two branches that both took lines off.
#[test]
fn a_wrong_total_a_wrong_order_and_a_line_that_stands_twice_are_found() {
    let wrong_total = LIST.replacen('9', "8", 1);
    let wrong_order = "Errors left in correct programs: 9\n\nb  T010  4\na  T010  5\n";
    let twice = "Errors left in correct programs: 9\n\na  T010  5\na  T010  7\nb  T010  4\n";
    let two = counts(&[("a", "T010", 5), ("b", "T010", 4)]);
    let expected = "\
Errors in correct programs: 9. The list has 9.

The list's order or its total is wrong. `LAROS_UPDATE_RECORDS=1` writes it right.
";
    for (list, found) in [
        (&wrong_total[..], &listed()),
        (wrong_order, &two),
        (twice, &two),
    ] {
        assert_eq!(said(list, found), expected, "{list}");
        assert_eq!(said(&written(list, &read(list)), found), "", "{list}");
    }
}
