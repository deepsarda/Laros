//! `user->name`, as C++ and PHP read a member. Laros reads it with a `.`, and a member of a value that may
//! be missing with a `?.` (Language specification → Expressions → Member access and indexing). The arrow is
//! one error where it stands, as "some languages write an operator as a word, or with other characters"
//! (Lexical structure → Operators and punctuation), and `laros fix` writes the `.`. Java's and Kotlin's
//! lambda has the same arrow, so what stands behind it tells one from the other.

use laros_diagnostics::{
    NoteId,
    messages::{S103, S107, S149},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the first arrow of `written`, which starts at `start`: `laros` is what to write. The edit
/// writes every arrow of one chain.
fn no_arrow(start: usize, written: &str, laros: &str) -> Diag {
    let first = written.find("->").expect("an arrow");
    let (first, arrow) = match written[..first].strip_suffix('?') {
        Some(before) => (before.len(), "?->"),
        None => (first, "->"),
    };
    let last = written.rfind("->").expect("an arrow") + "->".len();
    let error = diag(
        S149 {
            word: arrow,
            fix: NoteId::WriteInstead.with([laros]),
        },
        start + first..start + first + arrow.len(),
        arrow,
    );
    let replaced = written[first..last].replace("->", ".");
    if first + arrow.len() == last {
        error.safe(&replaced)
    } else {
        error.safe_over(start + first..start + last, &replaced)
    }
}

/// A member behind an arrow. The advice shows it with all that it's read from.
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
fn an_arrow_before_a_members_name_is_one_error_whose_edit_is_a_dot() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        // One mistake at a time.
        let text = text.replacen("class=@{§}", "class=@{e}", 1);
        for written in MEMBERS {
            let laros = written.replace("->", ".");
            wrong.extend(differs((entry, &text), written, &laros, |start| {
                no_arrow(start, written, &laros)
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
                no_arrow(start, written, &laros)
            }));
        }
    }
    assert_none(&wrong, 4 * texts.len());
}

/// Each chain is one error, those in each other's brackets too, which show on a line of their own.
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
    let error = |written: &str, laros: &str| no_arrow(at(input, written, 0).start, written, laros);
    let around = {
        let whole = "a->b(c->d, e)->f";
        let start = at(input, whole, 0).start;
        diag(
            S149 {
                word: "->",
                fix: NoteId::WriteInstead.with(["a.b(c.d, e).f"]),
            },
            start + 1..start + 3,
            "->",
        )
        .safe_over(start + 1..start + whole.len() - 1, ".b(c->d, e).")
    };
    let around_over_lines = {
        let whole = "a->b(\n  c->d, e)->f";
        let start = at(input, whole, 0).start;
        Diag {
            fix: "Write `a.b( … )` instead.".to_owned(),
            safe: Some(".b(\n  c->d, e).".to_owned()),
            over: Some(start + 1..start + whole.len() - 1),
            ..no_arrow(start, "a->b", "a.b")
        }
    };
    let inner = {
        let start = at(input, "  c->d, e", 0).start + 2;
        no_arrow(start, "c->d", "c.d")
    };
    assert_parse(
        "members_behind_arrows",
        Entry::Body,
        input,
        &[
            error("a->b", "a.b"),
            error("c->d", "c.d"),
            around,
            around_over_lines,
            inner,
            error("user->address?->street", "user.address?.street"),
        ],
    );
}

/// PHP and C++ call the object of a method `this`, and what it is in Laros is told by an error of its own,
/// since that depends on where it stands (API reference → 3.10 JavaScript globals and what replaces them).
/// So the one here shows no `this.name`, which would be an error again.
#[test]
fn an_arrow_behind_this_is_told_by_itself() {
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
            wrong.extend(differs(place, written, &laros, |start| Diag {
                fix: "Write `.` instead.".to_owned(),
                ..no_arrow(start, written, &laros)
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
        ("t->save()", "t.save"),
        ("t->save(u)", "t.save"),
        ("t->save(c.t)", "t.save"),
        ("t->save(c?.t, 1)", "t.save"),
        ("t->save(tt)", "t.save"),
        ("t->list.add(u)", "t.list"),
    ];
    let places = ["l.map(§)\ny = 1\n", "f(1, §)\ny = 1\n", "x = [§]\ny = 1\n"];
    for place in places {
        for (written, member) in calls {
            let laros = written.replace("->", ".");
            wrong.extend(differs((Entry::Body, place), written, &laros, |start| {
                Diag {
                    fix: format!("Write `{member}` instead."),
                    ..no_arrow(start, written, &laros)
                }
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
