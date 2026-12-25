//! `union Status = "open" | "closed"`, TypeScript's union of strings after Laros's word. "A member's
//! first token says what it is": `type`, a type's name, or "a capitalized name, which is a new case"
//! (Language specification → Types → Unions). A string is none of them, so it's one error at the
//! first one, however many there are. Its advice is the one of `type Status = "open" | "closed"`,
//! the union with a case for each, and the members that are right stay in the tree.

use laros_diagnostics::{Arg, NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for the declaration.
const PLACES: [&str; 5] = [
    "§\nnumber n = 1\n",
    "number n = 1\n§\nrecord Below { string s }\n",
    "export §\nfunction void f() { g() }\n",
    "§\n\nunion Below =\n  | A\n  | B\n",
    "record Above { string s }\n§",
];

/// What stands after `union Status =`, its first string, and the members in Laros.
#[rustfmt::skip]
const UNIONS: [(&str, &str, &str); 14] = [
    (" \"open\" | \"closed\"", "\"open\"", "Open | Closed"),
    (" \"open\" | \"in progress\" | \"closed\"", "\"open\"", "Open | InProgress | Closed"),
    (" \"in-progress\" | \"done\"", "\"in-progress\"", "InProgress | Done"),
    (" \"Open\" | \"Closed\"", "\"Open\"", "Open | Closed"),
    (" | \"open\" | \"closed\"", "\"open\"", "Open | Closed"),
    ("\n  | \"open\"\n  | \"closed\"", "\"open\"", "Open | Closed"),
    ("\n  \"open\" |\n  \"closed\"", "\"open\"", "Open | Closed"),
    (" 'open' | 'closed'", "'open'", "Open | Closed"),
    (" Open | \"closed\"", "\"closed\"", "Open | Closed"),
    (" \"open\" | Closed", "\"open\"", "Open | Closed"),
    (" Open | \"on hold\" | Closed | \"gone\"", "\"on hold\"", "Open | OnHold | Closed | Gone"),
    // Each case is another than the string that's written, so none is left out.
    (" \"a\" | \"b\" | \"c\" | \"d\" | \"e\"", "\"a\"", "A | B | C | D | E"),
    (" \"a\" | \"b\" | \"c\" | \"d\" | \"e\" | \"f\"", "\"a\"", "A | B | C | D | E | F"),
    ("\n  | \"mon\"\n  | \"tue\"\n  | \"wed\"\n  | \"thu\"\n  | \"fri\"\n  | \"sat\"\n  | \"sun\"", "\"mon\"", "Mon | Tue | Wed | Thu | Fri | Sat | Sun"),
];

/// What a type of TypeScript can't have beside its strings, or has another advice for.
#[rustfmt::skip]
const ONLY_IN_LAROS: [(&str, &str, &str); 4] = [
    (" \"open\"", "\"open\"", "Open"),
    (" Open | \"held\" | Closed(string by)", "\"held\"", "Open | Held | Closed(string by)"),
    (" \"none\" | type User", "\"none\"", "None | type User"),
    (" number | \"auto\"", "\"auto\"", "number | Auto"),
];

/// The error at `found`, which starts at `start`. The specification has the advice, and no other
/// words for it.
fn no_member(start: usize, found: &str, right: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::AUnionMember,
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from(right)]),
        },
        start..start + found.len(),
        found,
    )
}

#[test]
fn a_union_of_strings_is_one_error_that_writes_a_case_for_each() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for (members, found, right) in UNIONS.into_iter().chain(ONLY_IN_LAROS) {
            let written = format!("union Status ={members}");
            let right = format!("union Status = {right}");
            let at = written.find(found).expect("the string");
            wrong.extend(misleads(
                (Entry::File, text),
                Slip::whole(&written, &right),
                |start| no_member(start + at, found, &right),
            ));
        }
    }
    let all = PLACES.len() * (UNIONS.len() + ONLY_IN_LAROS.len());
    assert_none(&wrong, all);
}

/// "`type Shape = A | B`" gets "`union Shape = A | B`" (Declarations → The order of parts), and the
/// two mistakes are told the same.
#[test]
fn a_union_of_strings_has_the_advice_of_the_same_type_in_typescript() {
    for (members, _, right) in UNIONS {
        let [union, foreign, exported] = ["union", "type", "export type"].map(|word| {
            let input = format!("{word} Status ={members}\nnumber n = 1\n");
            let found = check(Entry::File, &input).diags;
            found.into_iter().map(|error| error.fix).collect::<Vec<_>>()
        });
        assert_eq!(
            union,
            [format!("Write a union, like union Status = {right}.")],
            "{members:?}"
        );
        assert_eq!(union, foreign, "{members:?}");
        assert_eq!(union, exported, "{members:?}");
    }
}

#[test]
fn the_tree_of_a_union_of_strings_keeps_its_other_members_and_the_declarations_around_it() {
    let input = concat!(
        "union Status = \"open\" | \"closed\"\n",
        "union Level =\n",
        "  | \"low\"\n",
        "  | \"high\"\n",
        "record R { string s }\n",
        "union Mixed = Open | \"held\" | Closed(string by) | \"gone\"\n",
        "union Fine = Open | Closed(string by)\n",
    );
    let error = |member: &str, right| no_member(at(input, member, 0).start, member, right);
    let checked = assert_parse(
        "unions_of_strings",
        Entry::File,
        input,
        &[
            error("\"open\"", "union Status = Open | Closed"),
            error("\"low\"", "union Level = Low | High"),
            error(
                "\"held\"",
                "union Mixed = Open | Held | Closed(string by) | Gone",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::UNION_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}
