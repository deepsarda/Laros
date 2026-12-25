//! "`expose` appears only in server files. `export` appears in server files, client files and worker
//! files. … Anywhere else, either word is a compile error: the table above says what such a file shares,
//! with no word for it. … Before anything but a function `expose` is an error in every file" (Language
//! specification → Modules → What a module shares, rule 2). The error stands at the word, and says how the
//! declaration is reached without it, by that table. "Before anything but a function `expose` is an error
//! in every file, and so is an `export` before a block that no other file can import: `session`, `config`,
//! `tokens`, a `theme` or a `test`."
//!
//! "A declaration that its file doesn't take gets no second error for an `export` or an `expose` before
//! it, since that's a question for the file it goes to" (File kinds).

use laros_base::ItemKind;
use laros_diagnostics::Code;
use laros_hir::FileKind;

use super::errors::{
    export_before, export_in_a_shared_file, export_that_shares_nothing, expose_before_no_function,
    expose_outside_a_server_file, needless_export, outside_the_block,
};
use super::every_declaration_in_every_file::{error_in, with_the_first_word_marked};
use super::{DECLARATIONS, Declaration, FILES, File, TYPES, TYPES_FILE};
use crate::{Expected, assert_errors, assert_no_errors, compare, error};

/// What no other file can import, so an `export` before one is an error in every file.
const BLOCKS: [ItemKind; 5] = [
    ItemKind::Session,
    ItemKind::Config,
    ItemKind::Tokens,
    ItemKind::Theme,
    ItemKind::Test,
];

/// The error at an `export` before a declaration of `item`, in a file of `kind`, which takes the
/// declaration, if it's one.
fn error_of_export(kind: FileKind, item: ItemKind) -> Option<Expected> {
    if BLOCKS.contains(&item) {
        return Some(export_before(Declaration::of(item).word));
    }
    (!File::of(kind).words.contains(&"export")).then(|| error_of_an_export_not_taken(kind, item))
}

/// The same, in a file that takes no `export` at all.
fn error_of_an_export_not_taken(kind: FileKind, item: ItemKind) -> Expected {
    let declaration = Declaration::of(item);
    // An `impl` goes wherever its type does.
    let imported = declaration
        .name
        .strip_prefix("impl ")
        .unwrap_or(declaration.name);
    let shared_as_it_is =
        || needless_export(&format!("other files can import `{imported}` without it"));
    let its_file = match declaration.own_file {
        "" => "lib/words.lr",
        own_file => own_file,
    };
    match (kind, item) {
        (_, ItemKind::Page | ItemKind::Layout) => needless_export(&format!(
            "Laros finds a {} by the name of its file",
            declaration.word
        )),
        (FileKind::Ordinary | FileKind::Component | FileKind::Store, _) => {
            export_in_a_shared_file()
        }
        (FileKind::Content, ItemKind::Collection) | (FileKind::Database, ItemKind::Tag) => {
            shared_as_it_is()
        }
        (FileKind::Database, item) if TYPES.contains(&item) => shared_as_it_is(),
        (FileKind::Database, ItemKind::Function) => {
            needless_export("server code can call this as `db.a.twice()?`")
        }
        (FileKind::Database | FileKind::Content, _) => {
            export_that_shares_nothing(&format!("`{imported}`"), its_file)
        }
        _ => export_that_shares_nothing("anything", its_file),
    }
}

/// The error at an `expose` before a declaration of `item`, in a file of `kind`, which takes the
/// declaration, if it's one.
pub(super) fn error_of_expose(kind: FileKind, item: ItemKind) -> Option<Expected> {
    match (kind, item) {
        (_, item) if item != ItemKind::Function => Some(expose_before_no_function()),
        (FileKind::Server | FileKind::RouteServer, _) => None,
        (FileKind::Ordinary, _) => Some(expose_outside_a_server_file(
            "If everything in this file is for the server, call it `a.server.lr`.\n\
             If not, move the function to a file like that, and import it here.",
        )),
        _ => Some(expose_outside_a_server_file(
            "Move the function to a file of its own, for example `twice.server.lr`, and import it \
             here.",
        )),
    }
}

/// The error at `word`, `export` or `expose`, before a declaration of `item`, in a file of `kind`, which
/// takes the declaration, if it's one.
pub(super) fn error_of_the_word(word: &str, kind: FileKind, item: ItemKind) -> Option<Expected> {
    match word {
        "export" => error_of_export(kind, item),
        _ => error_of_expose(kind, item),
    }
}

/// Each word before each declaration in each kind of file: behind its attributes, and before its first
/// word.
#[test]
fn export_and_expose_are_errors_at_the_word_in_every_kind_of_file_that_does_not_take_them() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for kind in FILES {
        let file = File::of(kind);
        // A setup statement declares nothing, so it has no such word.
        for item in DECLARATIONS
            .into_iter()
            .filter(|&item| item != ItemKind::Setup)
        {
            let declaration = Declaration::of(item);
            let is_taken = file.takes(item);
            for word in ["export", "expose"] {
                let (marked, expected) = if !is_taken && kind == FileKind::Config {
                    // Whatever stands beside its block is one error, at the first of it.
                    let (before, behind) = declaration.written.split_at(declaration.start());
                    let marked = with_the_first_word_marked(&format!("{before}{word} {behind}"));
                    (marked, Some(outside_the_block(kind)))
                } else if !is_taken {
                    let (marked, expected) = error_in(kind, item, &declaration);
                    // The mark of a whole `impl` starts with the word, and any other stands behind it.
                    let at = match marked.strip_prefix("«impl Shelf") {
                        Some(_) => '«'.len_utf8(),
                        None => declaration.start(),
                    };
                    let (before, behind) = marked.split_at(at);
                    (format!("{before}{word} {behind}"), expected)
                } else {
                    let expected = error_of_the_word(word, kind, item);
                    let (before, behind) = declaration.written.split_at(declaration.start());
                    let text = match &expected {
                        Some(_) => format!("{before}«{word}» {behind}"),
                        None => format!("{before}{word} {behind}"),
                    };
                    (text, expected)
                };
                let whole = if file.must == Some(item) {
                    ""
                } else {
                    file.whole()
                };
                let text = format!("{}{whole}{marked}", declaration.import);
                let (found, expected) =
                    compare(&[TYPES_FILE, (file.path, &text)], expected.as_slice());
                all += 1;
                if found != expected {
                    wrong.push(format!(
                        "{}:\n{text}  found    {found:?}\n  expected {expected:?}",
                        file.path
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}

#[test]
fn each_word_in_the_wrong_file_is_an_error_of_its_own() {
    assert_errors(
        &[(
            "lib/save.lr",
            concat!(
                "«export» number limit = 3\n",
                "«export» function number twice(number n) { return n + n }\n",
                "function number thrice(number n) { return n + twice(n) }\n",
                "«export» record Todo { string title }\n",
                "@public\n«expose» function number most() { return limit }\n",
                "«expose» union Color = Red | Blue\n",
                "«export» test \"adds\" { assert 1 + 1 == 2 }\n",
            ),
        )],
        &[
            export_in_a_shared_file(),
            export_in_a_shared_file(),
            export_in_a_shared_file(),
            expose_outside_a_server_file(
                "If everything in this file is for the server, call it `save.server.lr`.\n\
                 If not, move the function to a file like that, and import it here.",
            ),
            expose_before_no_function(),
            export_before("test"),
        ],
    );
}

/// The name in a call and in the name of a file is the declaration's own, whatever it's made of.
#[test]
fn the_advice_calls_each_file_and_function_as_it_is_called_here() {
    let move_to = |file: &str| {
        expose_outside_a_server_file(&format!(
            "Move the function to a file of its own, for example `{file}`, and import it here."
        ))
    };
    assert_errors(
        &[
            (
                "db/blogPosts.lr",
                "«export» function List<string> allTitles() { return [] }\n",
            ),
            (
                "ui/card.component.lr",
                concat!(
                    "«expose» function void saveCard() { }\n",
                    "«expose» function void sendHTTPRequest() { }\n",
                    "component Card() { <p>card</p> }\n",
                ),
            ),
            (
                "routes/page.lr",
                "«export» component TodoItem() { <p>a</p> }\npage Home() { <TodoItem /> }\n",
            ),
        ],
        &[
            needless_export("server code can call this as `db.blogPosts.allTitles()?`"),
            move_to("save-card.server.lr"),
            move_to("send-http-request.server.lr"),
            export_that_shares_nothing("anything", "todo-item.component.lr"),
        ],
    );
}

/// Another file imports what the wrong word stands before, as it does without the word.
#[test]
fn a_name_behind_the_wrong_word_is_shared_as_it_is_without_it() {
    for (word, expected) in [("«export» ", vec![export_in_a_shared_file()]), ("", vec![])] {
        assert_errors(
            &[
                (
                    "lib/a.lr",
                    &format!("{word}function number twice(number n) {{ return n + n }}\n"),
                ),
                (
                    "routes/page.lr",
                    "import { twice } from \"~/lib/a\"\npage Home() { <p>@{twice(2)}</p> }\n",
                ),
            ],
            &expected,
        );
    }
    // Where the word is taken, it's what shares the name.
    assert_no_errors(&[
        (
            "lib/a.client.lr",
            "export function number twice(number n) { return n + n }\n",
        ),
        (
            "routes/page.lr",
            concat!(
                "import { twice } from \"~/lib/a.client\"\n",
                "page Home() { <button on:click=@{() => twice(2)}>twice</button> }\n",
            ),
        ),
    ]);
}

/// The advice for a declaration written as in another language, or with `default`, leaves the word out
/// already. What an advice puts right isn't an error beside it (Declarations → The order of parts).
#[test]
fn a_word_that_another_errors_advice_leaves_out_is_no_error_beside_it() {
    for (path, text) in [
        (
            "routes/page.lr",
            "export default page Home() { <h1>Home</h1> }\n",
        ),
        ("lib/a.lr", "export const limit = 3\n"),
        ("lib/a.lr", "export enum Color { Red, Blue }\n"),
        ("lib/a.lr", "export private function void save() { }\n"),
    ] {
        let (found, _) = compare(&[(path, text)], &[]);
        let codes: Vec<&str> = found
            .iter()
            .map(|(.., said)| said.split(':').next().expect("a code"))
            .collect();
        assert_eq!(codes, ["S156"], "{text}{found:?}");
    }
}

/// A slip elsewhere, whose advice leaves the word as it is, is a mistake of its own.
#[test]
fn a_word_beside_a_syntax_error_that_leaves_it_is_an_error_too() {
    assert_errors(
        &[(
            "lib/a.component.lr",
            "«export»\ncomponent Card(«title: string») { <p>@{title}</p> }\n",
        )],
        &[
            export_in_a_shared_file().rewritten_with("\n", ""),
            error(
                Code::S104,
                "`title: string` is in TypeScript's order: in Laros the type comes first",
                "Write `string title`.",
            ),
        ],
    );
}
