//! "A message that lists the names there are … lists ten at most, in its usual order, and then says
//! how many more there are: 'and 14 more'" (Compiler → 12. Diagnostics → A nearest name, rule 5),
//! in each of the three ways a message lists names.

use laros_base::Name;
use laros_diagnostics::{Arg, MessageLine, NoSource, NoteId};

const NAMES: [&str; 24] = [
    "x", "w", "v", "u", "t", "s", "r", "q", "p", "o", "n", "m", "l", "k", "j", "i", "h", "g", "f",
    "e", "d", "c", "b", "a",
];

#[test]
fn a_list_of_names_shows_ten_at_most_and_how_many_more_there_are() {
    for (list, count, printed) in [
        (NoteId::BareNames, 0, "nothing"),
        (NoteId::BareNames, 1, "x"),
        (NoteId::BareNames, 2, "x and w"),
        (NoteId::BareNames, 9, "x, w, v, u, t, s, r, q and p"),
        (NoteId::BareNames, 10, "x, w, v, u, t, s, r, q, p and o"),
        (
            NoteId::BareNames,
            11,
            "x, w, v, u, t, s, r, q, p, o and 1 more",
        ),
        (
            NoteId::BareNames,
            24,
            "x, w, v, u, t, s, r, q, p, o and 14 more",
        ),
        (NoteId::NamesAfterColon, 1, "x"),
        (NoteId::NamesAfterColon, 10, "x, w, v, u, t, s, r, q, p, o"),
        (
            NoteId::NamesAfterColon,
            11,
            "x, w, v, u, t, s, r, q, p, o and 1 more",
        ),
        (
            NoteId::NamesAfterColon,
            24,
            "x, w, v, u, t, s, r, q, p, o and 14 more",
        ),
        (NoteId::Names, 1, "`x`"),
        (
            NoteId::Names,
            10,
            "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p` and `o`",
        ),
        (
            NoteId::Names,
            11,
            "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p`, `o` and 1 more",
        ),
        (
            NoteId::Names,
            24,
            "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p`, `o` and 14 more",
        ),
    ] {
        let names = NAMES[..count].iter().map(|name| Name::new(name));
        assert_eq!(
            Arg::names(list, names).print(&NoSource, MessageLine::First),
            printed,
            "{list:?}, {count}"
        );
    }
}
