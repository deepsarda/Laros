//! A text in the quotes of another language: "single quotes, backticks and curly quotes are compile
//! errors" (Language specification → Lexical structure → Literals → Strings, rule 1). Each is one error, and
//! the code around it reads as it does around a string in double quotes.

use laros_diagnostics::{
    NoteId,
    messages::{S006, S037, S186},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Checked, Diag, Entry, assert_errors, assert_parse, at, check, diag};

/// Texts with `§` where a string stands.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "string a = §\nstring b = \"x\"\n"),
    // The file ends with the string.
    (Entry::File, "string z = \"z\"\r\nstring a = §"),
    (
        Entry::File,
        "List<string> a = [\n  \"x\", §,\n  \"y\"]\nstring b = \"x\"\n",
    ),
    (Entry::Body, "if (a == §) { log.info(a) }\nlog.info(b)\n"),
    (
        Entry::File,
        "component C() {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\n",
    ),
    (Entry::Content, "<p>@{f(§, 1)}</p>\n<b>y</b>\n"),
];

/// Where the name in front tags the string. Only a string in backticks has a tag in JavaScript.
const TAGGED: (Entry, &str) = (Entry::Body, "x = db.query(sql§)\nlog.info(\"x\")\n");

/// Strings on one line, and what the quick fix writes for each.
const ON_ONE_LINE: [(&str, &str); 8] = [
    ("'say \"hi\"'", "\"say \\\"hi\\\"\""),
    ("`a ${b} c`", "\"a @{b} c\""),
    ("`don't } ) // now`", "\"don't } ) // now\""),
    ("“c d”", "\"c d\""),
    ("”c d”", "\"c d\""),
    ("“it's @{b}\"", "\"it's @{b}\""),
    ("‘c d’", "\"c d\""),
    ("“”", "\"\""),
];

/// Strings in backticks over several lines, whose text would be a mistake if it were read as code.
const OVER_LINES: [&str; 4] = [
    "`one\n  two`",
    "`\r\n  one ${id}\r\n`",
    "`don't } ) ]\n  \"stop\" <b> // now\n  if else 1a`",
    "`select a,\n  b,\n`",
];

/// The error of `string`, which starts at byte `start`, with no quick fix.
fn other_quotes(start: usize, string: &str) -> Diag {
    let at = start..start + string.len();
    let found = string.chars().next().expect("a quote");
    match found {
        '`' if string.contains('\n') => diag(S186 {}, at, string),
        '`' => {
            let words = NoteId::Backticks;
            diag(S006::Quotes { words }, at, string)
        }
        '\'' => {
            let words = NoteId::SingleQuotes;
            diag(S006::Quotes { words }, at, string)
        }
        _ => {
            let found = found.to_string();
            diag(S037 { found }, at, string)
        }
    }
}

#[test]
fn a_string_in_other_quotes_is_one_error_in_every_place() {
    let mut wrong = Vec::new();
    for place in PLACES.into_iter().chain([TAGGED]) {
        for (string, right) in ON_ONE_LINE {
            if place == TAGGED && !string.starts_with('`') {
                continue;
            }
            wrong.extend(differs(place, string, right, |start| {
                other_quotes(start, string).safe(right)
            }));
        }
        for string in OVER_LINES {
            wrong.extend(differs(place, string, "\"x\"", |start| {
                other_quotes(start, string)
            }));
        }
    }
    let strings = ON_ONE_LINE.len() + OVER_LINES.len();
    assert_none(&wrong, (PLACES.len() + 1) * strings);
}

/// One that nothing closes ends at its line, so what's below is read, and a string there has an error of
/// its own.
#[test]
fn a_string_in_other_quotes_left_open_ends_at_its_line() {
    let mut wrong = Vec::new();
    for open in ["'oops", "`oops", "`", "“oops"] {
        let place = (Entry::Body, "string a = §\nlog.info(a)\n");
        wrong.extend(differs(place, open, "\"x\"", |start| {
            other_quotes(start, open)
        }));
        let below = "string a = §\nstring b = c.join(`, `)\nlog.info(b)\n";
        let text = below.replace("`, `", "\", \"");
        let start = below.find('§').expect("a place for the string");
        let input = below.replace('§', open);
        let closed = input.find("`, `").expect("the string below");
        let expected = [
            other_quotes(start, open),
            other_quotes(closed, "`, `").safe("\", \""),
        ];
        let found = check(Entry::Body, &input);
        let meant = check(Entry::Body, &text.replace('§', "\"x\""));
        assert_eq!(meant.diags, []);
        let statements = |checked: &Checked| checked.root().children().count();
        if found.diags != expected || statements(&found) != statements(&meant) {
            wrong.push(format!("{input:?}\n  {:?}", found.diags));
        }
    }
    assert_none(&wrong, 4 * 2);
}

/// "When a backtick closes it within 500 lines", the whole string is one error. One further below closes
/// nothing, so a backtick that somebody forgot to close never takes a whole file with it.
#[test]
fn a_backtick_closes_one_up_to_500_lines_above_it() {
    let place = (Entry::File, "string a = §\nstring b = \"x\"\n");
    let string = |lines: usize| format!("`x{}`", "\n".repeat(lines));
    let near = string(500);
    let mut wrong = Vec::new();
    wrong.extend(differs(place, &near, "\"x\"", |start| {
        other_quotes(start, &near)
    }));
    let far = string(501);
    let input = place.1.replace('§', &far);
    let start = place.1.find('§').expect("a place for the string");
    let checked = check(Entry::File, &input);
    let expected = [
        other_quotes(start, "`x"),
        other_quotes(start + far.len() - 1, "`"),
    ];
    if checked.diags != expected || checked.count(SyntaxKind::VALUE_DECL) != 2 {
        wrong.push(format!("{:?}", checked.diags));
    }
    assert_none(&wrong, 2);
}

/// "Only a single name tags a string. Behind a member, a call, an index or type arguments the string is an
/// argument" (Tagged strings, rule 1).
#[test]
fn a_string_in_backticks_behind_a_value_is_its_argument() {
    for value in ["styled.button", "styled(Link)", "tags[0]", "css<Props>"] {
        for (string, call) in [
            ("`a: ${b}`", Some("(\"a: @{b}\")")),
            ("`\n  a: ${b};\n`", None),
        ] {
            let input = format!("x = {value}{string}\nlog.info(\"x\")\n");
            let error = diag(S006::BehindADot {}, at(&input, string, 0), string);
            let error = match call {
                Some(call) => error.safe(call),
                None => error,
            };
            let checked = assert_errors(Entry::Body, &input, &[error]);
            assert_eq!(checked.root().children().count(), 2, "{input:?}");
        }
    }
}

#[test]
fn the_tree_of_strings_in_other_quotes() {
    let input = concat!(
        "a = 'one'\n",
        "b = db.query(sql`\n",
        "  select ${id}\n",
        "`)\n",
        "c = [`two`, 3]\n",
        "d = css<Props>`e ${f}`.trim()\n",
        "g = styled.h1`\n",
        "  h\n",
        "`\n",
        "i = “left open\n",
        "j = it’s\n",
        "k = 1\n",
    );
    let error = |string: &str| other_quotes(at(input, string, 0).start, string);
    let behind_a_dot = |string: &str| diag(S006::BehindADot {}, at(input, string, 0), string);
    assert_parse(
        "strings_in_other_quotes",
        Entry::Body,
        input,
        &[
            error("'one'").safe("\"one\""),
            error("`\n  select ${id}\n`"),
            error("`two`").safe("\"two\""),
            behind_a_dot("`e ${f}`").safe("(\"e @{f}\")"),
            behind_a_dot("`\n  h\n`"),
            error("“left open"),
            error("’"),
        ],
    );
}

#[test]
fn other_quotes_inside_a_string_are_text() {
    assert_parse(
        "other_quotes_inside_strings",
        Entry::Body,
        concat!(
            "x = \"“c d”, ‘e’, it's `f`\"\n",
            "y = \"\"\"\n",
            "  Write `npm start`, or “npm test”.\n",
            "  \"\"\"\n",
        ),
        &[],
    );
}
