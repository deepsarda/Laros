//! Goes through every row of [`KEYWORDS`]: each keyword, misspelled before what the row says follows
//! it, is one error that names it, and the rest of the program reads as it does with the keyword. So a
//! new row needs an example here, and one that no program can reach fails.
//!
//! What follows each keyword in the examples is from the grammar (Language specification →
//! Declarations, and Statements).

use std::ops::Range;

use laros_base::FilePath;
use laros_diagnostics::{Code, Message, NoSource, NoteId, Source, messages::S159};

use super::{Follow, KEYWORDS};
use crate::{Parse, SyntaxElement, parse_file, validate};

/// Where a keyword starts its statement or its declaration.
const IN_A_FILE: &str = "§\nrecord Below { string s }\n";
const IN_A_FUNCTION: &str = "function void f() {\n  §\n  g()\n}\nrecord Below { string s }\n";
const AFTER_AN_IF: &str = "function void f() {\n  if (a) { g() } §\n  h()\n}\n";
const IN_A_PAGE: &str = "page P() {\n  §\n}\nrecord Below { string s }\n";
const IN_A_TEST: &str = "test \"a\" {\n  §\n  g()\n}\nrecord Below { string s }\n";

/// A program with `§` for `keyword` and what follows it, and an example of that.
fn example(keyword: &str, follow: Follow) -> (&'static str, &'static str) {
    match follow {
        Follow::Value => match keyword {
            "assert" => (IN_A_TEST, "a == 1"),
            "provide" => (IN_A_TEST, "Viewer { userId: me }"),
            "mock" => (IN_A_TEST, "listTodos => Done([])"),
            _ => (IN_A_FUNCTION, "a.b(1)"),
        },
        Follow::Header => (IN_A_FUNCTION, "(a) { b() }"),
        Follow::MatchHeader => (IN_A_FUNCTION, "(a) { 1 => b(); _ => c() }"),
        Follow::FrameHeader => (IN_A_FUNCTION, "(Duration dt) { a(dt) }"),
        Follow::ForHeader => (IN_A_FUNCTION, "(Todo t of todos) { b(t) }"),
        Follow::Block => match keyword {
            "effect" => (IN_A_PAGE, "{ a() }"),
            "head" => (IN_A_PAGE, "{ title: \"a\" }"),
            "style" => (IN_A_PAGE, "{ p { color: red } }"),
            "config" => (IN_A_FILE, "{ name: \"a\" }"),
            "tokens" => (IN_A_FILE, "{ space { gap: 4px } }"),
            "messages" => (IN_A_FILE, "{ hi(string name) = \"Hi {name}!\" }"),
            _ => panic!("`{keyword}` has no example of its block"),
        },
        Follow::ResponseBlock => (IN_A_FUNCTION, "response { a() }"),
        Follow::ElseBranch => (AFTER_AN_IF, "{ b() }"),
        Follow::Variable => (IN_A_PAGE, "Todo? t = a"),
        Follow::Mut => (IN_A_PAGE, "mut Todo? t = a"),
        Follow::TypeAndName => match keyword {
            "ref" => (IN_A_PAGE, "CanvasElement canvas"),
            _ => (IN_A_FILE, "Counter<Labels> checkouts"),
        },
        Follow::Function => (IN_A_FILE, "void f() { a() }"),
        Follow::Imported => (IN_A_FILE, "{ a } from \"./a\""),
        Follow::Exported => (IN_A_FILE, "record A { string s }"),
        Follow::ExposedFunction => (IN_A_FILE, "function number f() { return 1 }"),
        Follow::NameAndBlock => match keyword {
            "record" => (IN_A_FILE, "A { string s }"),
            "store" => (IN_A_FILE, "A { mut string s = \"\" }"),
            "interface" => (IN_A_FILE, "A { function void f() }"),
            "theme" => (IN_A_FILE, "Dark { space { gap: 4px } }"),
            _ => panic!("`{keyword}` has no example of its block"),
        },
        Follow::NameAndParams => match keyword {
            "newtype" => (IN_A_FILE, "A(string)"),
            _ => (IN_A_FILE, "A() { <p>a</p> }"),
        },
        Follow::NameAndMembers => (IN_A_FILE, "A = B | C"),
        Follow::Implemented => (IN_A_FILE, "A for B { function void f() { a() } }"),
        Follow::NameAndSource => (IN_A_FILE, "Post from \"posts/*.md\" { string s }"),
        Follow::NameAlone => (IN_A_FILE, "Todos"),
        Follow::TextAndBlock => (IN_A_FILE, "\"a\" { b() }"),
    }
}

/// `word` with two of its neighbouring letters swapped, which is one edit however short it is
/// (Compiler → 12. Diagnostics → A nearest name), in every way there is.
fn swapped(word: &str) -> Vec<String> {
    let letters = word.as_bytes();
    let swaps = (1..letters.len()).filter(|&at| letters[at - 1] != letters[at]);
    swaps
        .map(|at| {
            let mut letters = letters.to_vec();
            letters.swap(at - 1, at);
            String::from_utf8(letters).expect("a keyword is ASCII")
        })
        .collect()
}

/// An error: its place, its code, its first line and its help, and whether it has an edit.
type Told = (Range<usize>, Code, String, String, bool);

fn told(at: Range<usize>, message: &Message, source: &dyn Source, has_edit: bool) -> Told {
    let (text, help) = (message.text(source), message.help(source));
    (at, message.code(), text, help, has_edit)
}

/// Every error of `parse`.
fn errors(parse: &Parse) -> Vec<Told> {
    let of_the_tree = validate(parse.file(), &parse.syntax());
    let all = parse.errors().iter().chain(&of_the_tree);
    all.map(|error| {
        let range = error.anchor.direct_range().expect("a place in the file");
        told(range.into(), &error.message, parse, error.edit.is_some())
    })
    .collect()
}

/// Every node and token of the tree, but for the text of the token that starts at `word`.
fn shape(parse: &Parse, word: usize) -> Vec<String> {
    let elements = parse.syntax().descendants_with_tokens();
    elements
        .map(|element| match &element {
            SyntaxElement::Token(token) if usize::from(token.text_range().start()) != word => {
                format!("{:?} {:?}", token.kind(), token.text())
            }
            SyntaxElement::Token(_) | SyntaxElement::Node(_) => format!("{:?}", element.kind()),
        })
        .collect()
}

#[test]
fn every_keyword_misspelled_before_what_follows_it_is_one_error_that_names_it() {
    let file = FilePath::new("a.lr").expect("a valid path");
    let mut wrong = Vec::new();
    for (keyword, follow) in KEYWORDS {
        let (around, after) = example(keyword, follow);
        let start = around.find('§').expect("a place for the keyword");
        let program = |word: &str| around.replace('§', &format!("{word} {after}"));
        let right = parse_file(&file, &program(keyword));
        // `messages` ships later, which is told once it's spelled right.
        let mut others = errors(&right);
        others.retain(|(range, ..)| *range != (start..start + keyword.len()));
        assert_eq!(others, [], "the example of `{keyword}` holds a mistake");

        for word in swapped(keyword) {
            let input = program(&word);
            let read = parse_file(&file, &input);
            assert_eq!(read.syntax().text().to_string(), input);
            let says = Message::from(S159 {
                word: &word,
                fix: NoteId::DidYouMeanTheKeyword.with([keyword]),
            });
            let expected = told(start..start + word.len(), &says, &NoSource, false);
            let found = errors(&read);
            if found != [expected] || shape(&read, start) != shape(&right, start) {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
