//! "Two files can import from each other, directly or through other files, and use what they import like anything else"
//! (Language specification → Modules → Imports, rule 15). No file of a project here has an error, and each knows the
//! types of what it has from the others, whichever of them is asked first.

use crate::programs::{Program, does_not_fit, types_of_all_expressions};
use crate::rows_in_a_project::assert_files;

/// A declaration, by the path of its file and its name, and the type of every expression in it.
type Typed<'a> = (&'a str, &'a str, &'a [&'a str]);

#[track_caller]
fn assert_right(files: &[(&str, &str)], typed: &[Typed<'_>]) {
    let [(path, text), others @ ..] = files else {
        panic!("a project has files");
    };
    assert_files(others, vec![(path, text, vec![])]);
    for &(path, item, types) in typed {
        let (of_the_item, beside): (Vec<_>, Vec<_>) =
            files.iter().copied().partition(|(it, _)| *it == path);
        let [(_, source)] = of_the_item[..] else {
            panic!("{path} is one of the files");
        };
        let found = types_of_all_expressions(Program {
            path,
            item,
            source,
            beside: &beside,
        });
        let types = types.iter().map(ToString::to_string).collect();
        assert_eq!(found, Ok(types), "`{item}` of {path}");
    }
}

const COMMENT_CARD: (&str, &str) = (
    "ui/comment-card.component.lr",
    "\
import { Replies } from \"./replies.component\"

record Comment { string id; string author; List<Comment> replies }

component CommentCard(Comment comment) {
  <article><h2>@{comment.author}</h2><Replies to=@{comment} /></article>
}
",
);

const REPLIES: (&str, &str) = (
    "ui/replies.component.lr",
    "\
import { Comment, CommentCard } from \"./comment-card.component\"

component Replies(Comment to) {
  <ul>@for (Comment reply of to.replies; key reply.id) { <li><CommentCard comment=@{reply} /></li> }</ul>
}
",
);

#[test]
fn two_components_show_each_other() {
    assert_right(
        &[COMMENT_CARD, REPLIES],
        &[
            (
                COMMENT_CARD.0,
                "CommentCard",
                &[
                    "comment: Comment",
                    "comment.author: string",
                    "comment: Comment",
                ],
            ),
            (
                REPLIES.0,
                "Replies",
                &[
                    "to: Comment",
                    "to.replies: List<Comment>",
                    "reply: Comment",
                    "reply.id: string",
                    "reply: Comment",
                ],
            ),
        ],
    );
}

#[test]
fn a_component_goes_one_way_and_a_function_the_other() {
    let note = (
        "ui/note.component.lr",
        "\
import { Badge } from \"./badge.component\"

function string short(string text) { return text.take(20) }

component Note(string text) {
  <p>@{text}</p>
  <Badge text=@{text} />
}
",
    );
    let badge = (
        "ui/badge.component.lr",
        "\
import { short } from \"./note.component\"

component Badge(string text) {
  <b>@{short(text)}</b>
}
",
    );
    assert_right(
        &[note, badge],
        &[
            (note.0, "Note", &["text: string", "text: string"]),
            (badge.0, "Badge", &["text: string", "short(text): string"]),
        ],
    );
}

#[test]
fn two_functions_call_each_other() {
    let even = (
        "lib/even.lr",
        "\
import { isOdd } from \"./odd\"

function boolean isEven(number of) { return of == 0 || isOdd(of - 1) }
",
    );
    let odd = (
        "lib/odd.lr",
        "\
import { isEven } from \"./even\"

function boolean isOdd(number of) { return of != 0 && isEven(of - 1) }
",
    );
    assert_right(
        &[even, odd],
        &[
            (
                even.0,
                "isEven",
                &[
                    "of: number",
                    "0: number",
                    "of == 0: boolean",
                    "of: number",
                    "1: number",
                    "of - 1: number",
                    "isOdd(of - 1): boolean",
                    "of == 0 || isOdd(of - 1): boolean",
                ],
            ),
            (
                odd.0,
                "isOdd",
                &[
                    "of: number",
                    "0: number",
                    "of != 0: boolean",
                    "of: number",
                    "1: number",
                    "of - 1: number",
                    "isEven(of - 1): boolean",
                    "of != 0 && isEven(of - 1): boolean",
                ],
            ),
        ],
    );
}

/// The value of `full` needs `base` of its own file through the two other files, and never `full` itself.
#[test]
fn a_constant_needs_another_one_of_its_file_through_two_other_files() {
    let prices = (
        "lib/prices.lr",
        "\
import { withTax } from \"./tax\"

number base = 10
number full = withTax(base)
",
    );
    let tax = (
        "lib/tax.lr",
        "\
import { least } from \"./limits\"

function number withTax(number amount) { return amount * 2 + least() }
",
    );
    let limits = (
        "lib/limits.lr",
        "\
import { base } from \"./prices\"

function number least() { return base }
",
    );
    assert_right(
        &[prices, tax, limits],
        &[
            (prices.0, "full", &["base: number", "withTax(base): number"]),
            (
                tax.0,
                "withTax",
                &[
                    "amount: number",
                    "2: number",
                    "amount * 2: number",
                    "least(): number",
                    "amount * 2 + least(): number",
                ],
            ),
            (limits.0, "least", &["base: number"]),
        ],
    );
}

/// What goes round isn't let through for that: a wrong prop has its error in either file.
#[test]
fn a_wrong_prop_is_an_error_in_either_file() {
    let marked = |(path, text): (&'static str, &str), right: &str, wrong: &str| {
        assert_eq!(text.matches(right).count(), 1, "{right}");
        (path, text.replace(right, wrong))
    };
    let (path, text) = marked(REPLIES, "comment=@{reply}", "comment=@{«reply.id»}");
    assert_files(
        &[COMMENT_CARD],
        vec![(path, &text, vec![does_not_fit("string", "Comment")])],
    );
    let (path, text) = marked(COMMENT_CARD, "to=@{comment}", "to=@{«comment.id»}");
    assert_files(
        &[REPLIES],
        vec![(path, &text, vec![does_not_fit("string", "Comment")])],
    );
}
