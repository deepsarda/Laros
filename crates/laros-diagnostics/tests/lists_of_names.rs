//! "A message that lists the names there are … lists ten at most, in its usual order, and then says
//! how many more there are: 'and 14 more'" (Compiler → 12. Diagnostics → A nearest name, rule 5).

use laros_base::Name;
use laros_diagnostics::{Arg, MessageLine, NoSource, NoteId};

const NAMES: [&str; 24] = [
    "x", "w", "v", "u", "t", "s", "r", "q", "p", "o", "n", "m", "l", "k", "j", "i", "h", "g", "f",
    "e", "d", "c", "b", "a",
];

#[test]
fn a_list_of_names_shows_ten_at_most_and_how_many_more_there_are() {
    for (count, printed) in [
        (0, "nothing"),
        (1, "`x`"),
        (2, "`x` and `w`"),
        (9, "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q` and `p`"),
        (10, "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p` and `o`"),
        (
            11,
            "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p`, `o` and 1 more",
        ),
        (
            24,
            "`x`, `w`, `v`, `u`, `t`, `s`, `r`, `q`, `p`, `o` and 14 more",
        ),
    ] {
        let names = NAMES[..count].iter().map(|name| Name::new(name));
        assert_eq!(
            Arg::names(NoteId::Names, names).print(&NoSource, MessageLine::First),
            printed,
            "{count}"
        );
    }
}
