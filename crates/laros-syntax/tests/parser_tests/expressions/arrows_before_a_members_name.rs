//! `user->name`, as C++ and PHP read a member. Laros reads it with a `.`, and a member of a value that may
//! be missing with a `?.` (Language specification → Expressions → Member access and indexing). Each arrow is
//! one error where it stands, as "some languages write an operator as a word, or with other characters"
//! (Lexical structure → Operators and punctuation). Java's and Kotlin's lambda has the same arrow, so what
//! stands behind it tells one from the other.

use laros_diagnostics::words::Place::Between;
use laros_diagnostics::{
    NoteId,
    messages::{S103, S107},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

/// The errors at the arrows of `written`, which starts at `start`: one for each.
fn no_arrows(start: usize, written: &str) -> Vec<Diag> {
    let error = |(arrow, _): (usize, &str)| {
        let (word, at) = match written[..arrow].strip_suffix('?') {
            Some(before) => ("?->", before.len()),
            None => ("->", arrow),
        };
        of_word(word, Between, start + at..start + at + word.len())
    };
    written.match_indices("->").map(error).collect()
}

/// The one of them that a line shows.
fn no_arrow(start: usize, written: &str) -> Diag {
    no_arrows(start, written).swap_remove(0)
}

/// A member behind an arrow, and all that it's read from.
const MEMBERS: [&str; 17] = [
    "user->name",
    "self->name",
    "a.b->c",
    "a?.b->c",
    "f()->c",
    "f(a, 1)->c",
    "a[0]->c",
    "(a + b)->c",
    "a?->b",
    "a[0]?->c",
    "a->b?->c",
    "a->b->c",
    "a->b->c->d",
    "a.b->c->d",
    // Words that are a member's name behind a `.` too.
    "a->match",
    "a->string",
    "a->function",
];

const PLACES: [(Entry, &str); 23] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "x = §; y = 1\n"),
    (Entry::Body, "number n = §\ny = 1\n"),
    (Entry::Body, "§()\ny = 1\n"),
    (Entry::Body, "§.g(1)[0]\ny = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = § + 1\ny = 1\n"),
    (Entry::Body, "x = 1 - §\ny = 1\n"),
    (Entry::Body, "x = !§\ny = 1\n"),
    (Entry::Body, "x = § > 1\ny = 1\n"),
    (Entry::Body, "x = § is Todo\ny = 1\n"),
    (Entry::Body, "g(§, e)\ny = 1\n"),
    (Entry::Body, "x = [§, e]\ny = 1\n"),
    (Entry::Body, "x = e[§]\ny = 1\n"),
    (Entry::Body, "x = Todo { title: §, n: 1 }\ny = 1\n"),
    (Entry::Body, "if (§) { g() }\ny = 1\n"),
    (Entry::Body, "while (§ == e) { g() }\ny = 1\n"),
    (Entry::Body, "for (Todo t of §) { g(t) }\ny = 1\n"),
    (Entry::Body, "x = match (§) { A => 1; B => 2 }\ny = 1\n"),
    (Entry::Body, "l.map((number n) => §)\ny = 1\n"),
    (Entry::Body, "x = \"a @{§} b\"\ny = 1\n"),
    (Entry::Content, "<p class=@{§}>@{§} b</p>\n"),
    (Entry::File, "number n = §\nrecord Below { string s }\n"),
];

#[test]
fn an_arrow_before_a_members_name_is_one_error_in_every_place() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        // One mistake at a time.
        let text = text.replacen("class=@{§}", "class=@{e}", 1);
        for written in MEMBERS {
            let laros = written.replace("->", ".");
            wrong.extend(differs((entry, &text), written, &laros, |start| {
                no_arrow(start, written)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * MEMBERS.len());
}

/// As with the `.` there, a field is given a value.
#[test]
fn a_member_behind_an_arrow_can_be_assigned_to() {
    let mut wrong = Vec::new();
    let texts = ["§ = 1\ny = 1\n", "§ += 1\ny = 1\n", "§[0] = 1\ny = 1\n"];
    for text in texts {
        for written in ["user->name", "a.b->c", "a[0]->c", "a->b->c"] {
            let laros = written.replace("->", ".");
            wrong.extend(differs((Entry::Body, text), written, &laros, |start| {
                no_arrow(start, written)
            }));
        }
    }
    assert_none(&wrong, 4 * texts.len());
}

/// A line shows its first one.
#[test]
fn the_trees_of_members_behind_arrows() {
    let input = concat!(
        "x = a->b +\n",
        "  c->d\n",
        "a->b(c->d, e)->f()\n",
        "a->b(\n",
        "  c->d, e)->f()\n",
        "return user->address?->street.name\n",
    );
    let all = no_arrows(0, input);
    let shown = [0, 1, 2, 5, 6, 8].map(|nth| all[nth].clone());
    let checked = assert_parse("members_behind_arrows", Entry::Body, input, &shown);
    assert_eq!(checked.found, all);
}

/// PHP and C++ call the object of a method `this`. What it is in Laros is told by an error of its own, since
/// that depends on where it stands (API reference → 3.10 JavaScript globals and what replaces them).
#[test]
fn an_arrow_behind_this_is_one_error() {
    let places = [
        (Entry::Body, "x = §\ny = 1\n"),
        (
            Entry::File,
            "record R { string s }\nimpl R {\n  function string f() { return § }\n}\n",
        ),
        (Entry::File, "component A() {\n  <p>@{§}</p>\n}\n"),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for written in [
            "this->name",
            "this->a->b",
            "this->f(1)->g",
            "this->save()",
            "this->save(this)",
        ] {
            let laros = written.replace("->", ".");
            wrong.extend(differs(place, written, &laros, |start| {
                no_arrow(start, written)
            }));
        }
    }
    assert_none(&wrong, 5 * places.len());
}

/// A call in the brackets of another, where a lambda may stand, is a member's too, unless it's given what
/// stands before the arrow: `t->save(t)` is a lambda, and `t->save(c.t)` calls the `save` of `t`.
#[test]
fn an_arrow_before_a_call_that_uses_another_value_reads_a_member() {
    let mut wrong = Vec::new();
    let calls = [
        "t->save()",
        "t->save(u)",
        "t->save(c.t)",
        "t->save(c?.t, 1)",
        "t->save(tt)",
        "t->list.add(u)",
    ];
    let places = ["l.map(§)\ny = 1\n", "f(1, §)\ny = 1\n", "x = [§]\ny = 1\n"];
    for place in places {
        for written in calls {
            let laros = written.replace("->", ".");
            wrong.extend(differs((Entry::Body, place), written, &laros, |start| {
                no_arrow(start, written)
            }));
        }
    }
    assert_none(&wrong, places.len() * calls.len());
}

/// The arrow of a lambda, whose one parameter stands before it: its body is no member's name, or a use of
/// the parameter. The error is the one of a parameter with no type.
#[test]
fn an_arrow_before_a_lambdas_body_is_no_members() {
    let bodies = [
        "n * 2",
        "n.title",
        "save(n)",
        "save((1), n)",
        "save(g(1), n)",
        "save(g(n))",
        "list.add(n.id)",
        "1",
        "\"a\"",
        "(n + 1)",
        "[n]",
        "{ g() }",
        "!n",
        "true",
    ];
    for body in bodies {
        for arrow in ["->", " -> ", "-> ", " ->"] {
            let input = format!("x = l.map(n{arrow}{body})\ny = 1\n");
            let no_type = diag(
                S103 {
                    name: "n",
                    what: NoteId::Type,
                    fix: NoteId::WriteItBeforeTheName.with(["(string n) => …"]),
                },
                at(&input, "n", 0),
                "n",
            );
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [no_type], "{input:?}");
            assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input:?}");
        }
    }
}

/// A blank or a line break behind the arrow tells it from a member's too, in brackets.
#[test]
fn an_arrow_with_the_body_apart_from_it_is_a_lambdas() {
    for body in ["b", "g()", "n", "b.c"] {
        for gap in ["-> ", " -> ", "->\n  ", " ->\n  "] {
            let input = format!("x = l.map(n{gap}{body})\ny = 1\n");
            let checked = check(Entry::Body, &input);
            let no_type = diag(
                S103 {
                    name: "n",
                    what: NoteId::Type,
                    fix: NoteId::WriteItBeforeTheName.with(["(string n) => …"]),
                },
                at(&input, "n", 0),
                "n",
            );
            assert_eq!(checked.diags, [no_type], "{input:?}");
            assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input:?}");
        }
    }
}

/// `_->1`, as Java and Scala leave a parameter out: "`_` isn't a name", and nothing reads a member of it.
#[test]
fn an_arrow_behind_an_underscore_is_a_lambdas() {
    for body in ["b", "f(1)", "1", "{ g() }"] {
        for arrow in ["->", " -> "] {
            let input = format!("x = l.map(_{arrow}{body})\ny = 1\n");
            let checked = check(Entry::Body, &input);
            let no_name = diag(
                S107 {
                    found: "_",
                    why: NoteId::TheWildcard,
                },
                at(&input, "_", 0),
                "_",
            );
            assert_eq!(checked.diags, [no_name], "{input:?}");
            assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input:?}");
        }
    }
}

/// `a - b > c` is a subtraction and a comparison, a `.` and a `?.` read members, and text is text.
#[test]
fn the_characters_of_an_arrow_where_they_belong_have_no_error() {
    let input = concat!(
        "x = a - b > c\n",
        "x = a-b>c\n",
        "x = a - 1 >b\n",
        "x = a-(b)>c\n",
        "x = a.b?.c\n",
        "x = [a -1, b > c]\n",
        "x = \"a->b\" <!-- a->b -->\n",
        "x = (number n) => -n\n",
        "x = l.map((number n) => n)\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 9);
    let markup = "<p title=\"a->b\">a->b, -> and ?-> @{\"a->b\"}</p>\n";
    let checked = check(Entry::Content, markup);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::INSERTION_EXPR), 1);
}
