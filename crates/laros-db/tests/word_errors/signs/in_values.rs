//! Signs in a value: before one, between two, and behind one.

use laros_diagnostics::words::Place::{Before, Behind, Between};

use super::{COMPONENT, File, LR, Sign, assert_all, check_sign};
use crate::places::VALUES;

/// Where a whole value stands, with `§` for it: in a statement, in a condition, in a call, in brackets, at
/// the top of a file and in markup.
pub(super) const WHOLE: [File<'_>; 25] = [
    (LR, "function void go() { boolean a = § }\n"),
    (
        LR,
        "function void go() {\n  mut boolean a = true\n  a = §\n  log.info(\"a\", b: a)\n}\n",
    ),
    (LR, "function boolean go() { return § }\n"),
    (LR, "function void go() { if (§) { save() } }\n"),
    (
        LR,
        "function void go() {\n  if (open) {\n    save()\n  } else if (§) {\n    save()\n  }\n}\n",
    ),
    (LR, "function void go() { while (§) { save() } }\n"),
    (LR, "function number go() { return if (§) 1 else 2 }\n"),
    (
        LR,
        "function boolean go() { return if (open) § else ready }\n",
    ),
    (
        LR,
        "function void go() { match (§) { true => save(); _ => save() } }\n",
    ),
    (LR, "function void go() { log.info(\"a\", b: §, c: 1) }\n"),
    (LR, "function void go() { log.info(\"a @{§} b\") }\n"),
    (
        LR,
        "function List<boolean> go() { return [open, §, ready] }\n",
    ),
    (
        LR,
        "function Map<string, boolean> go() { return { \"a\": §, \"b\": open } }\n",
    ),
    (LR, "boolean a = §\n"),
    (LR, "record R { boolean a = §; number b }\n"),
    (
        LR,
        "function void go(boolean a = §, number b = 1) { log.info(a, b) }\n",
    ),
    ("lib/a.test.lr", "test \"a\" { assert § }\n"),
    ("lib/a.store.lr", "store S { mut boolean a = § }\n"),
    (
        COMPONENT,
        "component C() {\n  derived boolean a = §\n  <p>@{a}</p>\n}\n",
    ),
    (COMPONENT, "component C() { <p>a @{§} b</p> }\n"),
    (
        COMPONENT,
        "component C() { <button disabled=@{§}>a</button> }\n",
    ),
    (COMPONENT, "component C() { <p title=\"a @{§} b\">a</p> }\n"),
    (COMPONENT, "component C() { <p class:open=@{§}>a</p> }\n"),
    (
        COMPONENT,
        "component C() { <div>@if (§) { <p>a</p> }</div> }\n",
    ),
    (
        COMPONENT,
        "component C() { <div>@match (§) { true => <p>a</p>; _ => <p>b</p> }</div> }\n",
    ),
];

/// `=!` between two values of a condition. Anywhere else, `open =!ready` assigns.
const IN_A_CONDITION: [Sign<'_>; 4] = [
    (Between, "=!", "width «=!» height"),
    (Between, "=!", "user.name «=!» \"Ada\""),
    (Between, "=!", "width«=!»height"),
    (Between, "=!", "open && maybe «=!» null"),
];

/// Signs between two values.
const BETWEEN: [Sign<'_>; 21] = [
    (Between, "===", "width «===» height"),
    (Between, "===", "maybe«===»null"),
    (Between, "!==", "user.name «!==» \"Ada\""),
    (Between, "!==", "maybe «!==» null && open"),
    (Between, "~=", "width «~=» height"),
    (Between, "~=", "maybe«~=»null"),
    (Between, "**", "width «**» 2"),
    (Between, "**", "width«**»2"),
    (Between, "&", "width «&» 4"),
    (Between, "&", "open «&» ready"),
    (Between, "|", "width «|» height"),
    (Between, "|", "open «|» ready"),
    (Between, "^", "width «^» 2"),
    (Between, "<<", "1 «<<» width"),
    (Between, ">>", "width «>>» 1"),
    (Between, ">>", "width«>>»1"),
    (Between, ">>>", "width «>>>» 1"),
    (Between, ">>>", "counts[0] «>>>» height"),
    (Between, "..", "width«..»height"),
    (Between, "..", "some[width «..» height - 1]"),
    (Between, "..=", "width «..=» height"),
];

/// Signs behind a value, and between one and its member.
const BEHIND: [Sign<'_>; 20] = [
    (Between, "->", "user«->»name"),
    (Between, "->", "find()«->»name.length"),
    (Between, "->", "user«->»greet()"),
    (Between, "?->", "maybe«?->»name"),
    (Between, "?->", "maybe«?->»greet()"),
    (Behind, "!", "maybe«!».name"),
    (Behind, "!", "maybe«!».name.length"),
    (Behind, "!", "maybe«!».greet()"),
    (Behind, "!", "maybe«!»"),
    (Behind, "!", "user.name«!»"),
    (Behind, "!", "find()«!».name"),
    (Behind, "!(", "find«!»()"),
    (Behind, "!(", "find«!»().name"),
    (Behind, "![", "some«!»[0]"),
    (Behind, "?.(", "find«?.»()"),
    (Behind, "?.[", "some«?.»[0]"),
    (Behind, "?.[", "some«?.»[width - 1]"),
    (Behind, "vec!", "«vec!»[1, 2]"),
    (Behind, "format!", "«format!»(\"hi {}\", width)"),
    (Behind, "format!", "«format!»(\"hi {width}\").length"),
];

/// Signs before a value.
const BEFORE: [Sign<'_>; 8] = [
    (Before, "~", "«~»width"),
    (Before, "~", "«~»(width + 1)"),
    (Before, "&", "«&»user"),
    (Before, "&", "«&»user.name"),
    (Before, "&mut", "«&mut» user"),
    (Before, "$", "«$»\"hi {width}\""),
    (Before, "$", "«$»\"hi\".length"),
    (Before, "|v|", "«|v|» v + 1"),
];

/// JavaScript's pattern between slashes, with what stands around one.
const PATTERNS: [Sign<'_>; 4] = [
    (Before, "/…/", "«/^[0-9]{5}$/».test(user.name)"),
    (Before, "/…/", "!«/[\"'`]/i».test(user.name)"),
    (Before, "/…/", "user.name.includes(«/[/\\]]{2}/»)"),
    (Before, "/…/", "open && «/[(]\\/\"/g».test(user.name)"),
];

/// The first form of each word.
fn first_of_each<'s>(signs: &[Sign<'s>]) -> Vec<Sign<'s>> {
    let mut first: Vec<Sign<'s>> = signs.to_vec();
    first.dedup_by_key(|(_, word, _)| *word);
    first
}

#[test]
fn a_sign_between_two_values_is_one_error_wherever_a_value_stands() {
    assert_all(|wrong| {
        for sign in BETWEEN {
            check_sign(wrong, &WHOLE, sign);
        }
        // In parentheses beside other operators, and as a statement.
        for (place, word, code) in first_of_each(&BETWEEN) {
            check_sign(wrong, &VALUES, (place, word, &format!("({code})")));
        }
    });
}

#[test]
fn an_equals_sign_before_a_bang_is_one_error_in_each_condition() {
    let conditions: Vec<File<'_>> = WHOLE
        .into_iter()
        .filter(|(_, file)| file.contains("if (§)") || file.contains("while (§)"))
        .collect();
    assert_eq!(conditions.len(), 5);
    assert_all(|wrong| {
        for sign in IN_A_CONDITION {
            check_sign(wrong, &conditions, sign);
        }
    });
}

#[test]
fn a_sign_behind_a_value_is_one_error_wherever_a_value_stands() {
    assert_all(|wrong| {
        for sign in BEHIND {
            check_sign(wrong, &WHOLE, sign);
        }
        for sign in first_of_each(&BEHIND) {
            check_sign(wrong, &VALUES, sign);
        }
    });
}

#[test]
fn a_sign_before_a_value_is_one_error_wherever_a_value_stands() {
    assert_all(|wrong| {
        for sign in BEFORE {
            check_sign(wrong, &WHOLE, sign);
        }
        for (place, word, code) in first_of_each(&BEFORE) {
            check_sign(wrong, &VALUES, (place, word, &format!("({code})")));
        }
    });
}

/// Only a sign in front of the `/` tells, so in `@{ }` and behind a condition a pattern by itself counts as a
/// division.
#[test]
fn a_pattern_between_slashes_is_one_error_behind_each_sign_that_a_value_follows() {
    let behind_a_sign: Vec<File<'_>> = WHOLE
        .into_iter()
        .filter(|(_, file)| {
            let (before, _) = file.split_once('§').expect("a place");
            ["= ", "(", ": ", ", ", "return "]
                .iter()
                .any(|sign| before.ends_with(sign))
        })
        .collect();
    assert_eq!(behind_a_sign.len(), 18);
    assert_all(|wrong| {
        for sign in PATTERNS {
            check_sign(wrong, &behind_a_sign, sign);
            let (place, word, code) = sign;
            check_sign(wrong, &VALUES, (place, word, &format!("({code})")));
        }
    });
}

/// Where the value of a `count++` is used, only the reader can say which line gets the `count += 1`, so
/// there's no quick fix.
#[test]
fn a_count_whose_value_is_used_is_one_error_without_a_quick_fix() {
    let used: [File<'_>; 15] = [
        (LR, "COUNT { number a = § }\n"),
        (LR, "COUNT { count = § }\n"),
        (LR, "COUNT { return § }\n"),
        (LR, "COUNT { log.info(\"a\", b: §) }\n"),
        (LR, "COUNT { log.info(\"a @{§} b\") }\n"),
        (LR, "COUNT { number a = counts[§] }\n"),
        (LR, "COUNT { List<number> a = [§, 1] }\n"),
        (LR, "COUNT { number a = width + § * 2 }\n"),
        (LR, "COUNT { if (§ > 3) { save() } }\n"),
        (LR, "COUNT { while (§ < 3) { save() } }\n"),
        (LR, "COUNT { match (§) { 1 => save(); _ => save() } }\n"),
        (LR, "COUNT { boolean a = open && § == 3 }\n"),
        (
            LR,
            "COUNT { List<number> a = counts.map((number n) => n + §) }\n",
        ),
        (COMPONENT, "COUNT { <p>a @{§} b</p> }\n"),
        (COMPONENT, "COUNT { <p title=@{§}>a</p> }\n"),
    ];
    assert_all(|wrong| {
        for (path, file) in used {
            let head = if path == COMPONENT {
                "component C() {\n  mut number count = 0\n "
            } else {
                "function number go() {\n  mut number count = 0\n "
            };
            let file = file.replace("COUNT {", head);
            for (word, code) in [
                ("++", "count«++»"),
                ("++", "«++»count"),
                ("--", "count«--»"),
                ("--", "«--»count"),
            ] {
                check_sign(wrong, &[(path, &file)], (Behind, word, code));
            }
        }
    });
}
