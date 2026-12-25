//! A value with a string's sign, `${x}`, in an attribute's quotes, over whole files. The value is read
//! (Language specification → Markup → Attributes), so a name in it that's declared has no error, and every
//! meaning that the message lists compiles.

use laros_diagnostics::{Arg, Code, NoteId};

use crate::{Expected, assert_errors, assert_no_errors, error};

fn wrong_sign(help: [NoteId; 2]) -> Expected {
    let args = help.map(|line| Arg::Note(line, [].into()));
    error(
        Code::S193,
        &Code::S193.message(&args),
        &Code::S193.fix(&args),
    )
}

#[test]
fn a_value_with_the_wrong_sign_is_the_one_error_of_its_file() {
    let link = |text: &str| {
        format!("page Home(string slug) {{\n  <a href={text} class=\"b\">Read it</a>\n}}\n")
    };
    let path = "routes/blog/[slug]/page.lr";
    for (wrong, expected, right) in [
        (
            link("\"/blog/«${»slug}\""),
            wrong_sign([NoteId::InsertInAnAttribute, NoteId::DollarAndBraceAsText])
                .rewritten_to_do("@{"),
            [link("\"/blog/@{slug}\""), link("\"/blog/$\\{slug\\}\"")],
        ),
        (
            link("\"/\\«${»slug}\""),
            wrong_sign([NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash]),
            [link("\"/$\\{slug\\}\""), link("\"/\\\\@{slug}\"")],
        ),
    ] {
        println!("{wrong}");
        assert_errors(&[(path, &wrong)], &[expected]);
        for program in &right {
            println!("{program}");
            assert_no_errors(&[(path, program)]);
        }
    }
}
