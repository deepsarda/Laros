//! A file whose own name is right but for its letter case: "Until the rename, the compiler checks
//! the file as what its name was meant to say, so the rename is the file's one error and nothing new
//! appears after it" (Language specification → Modules → Imports, Where a file is found). So an
//! import by the name the file is to have has no error, now or once it's renamed.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_errors_and_misnamed, compare, error};

/// A misnamed file: its path, the name it's to have, what it isn't while it has the wrong one, and
/// its text.
#[derive(Debug, Clone, Copy)]
struct Misnamed<'a> {
    path: &'a str,
    right: &'a str,
    not_yet: &'a str,
    text: &'a str,
}

const TODO_ITEM: Misnamed<'_> = Misnamed {
    path: "todo-item.Component.lr",
    right: "todo-item.component.lr",
    not_yet: "a component file",
    text: "component TodoItem() { <p>x</p> }\n",
};

impl Misnamed<'_> {
    fn error(&self) -> Expected {
        let Self {
            path,
            right,
            not_yet,
            ..
        } = self;
        error(
            Code::F020,
            &format!("{path} is named like {right} in another letter case, so it isn't {not_yet}"),
            &format!("Rename it to {right}. laros fix renames it."),
        )
        .renamed_to(&self.renamed())
    }

    /// Its path once it's renamed.
    fn renamed(&self) -> String {
        match self.path.rsplit_once('/') {
            Some((folder, _)) => format!("{folder}/{}", self.right),
            None => String::from(self.right),
        }
    }

    /// Asserts that beside `importer` this file has its one error and `importer` has `expected`,
    /// and that after the rename `expected` is all there is.
    #[track_caller]
    fn assert_the_one_error(&self, importer: (&str, &str), expected: &[Expected]) {
        println!("{} from {}", self.path, importer.0);
        assert_errors_and_misnamed(
            &[(self.path, self.text), importer],
            (self.path, &self.error()),
            expected,
        );
        assert_errors(&[(&self.renamed(), self.text), importer], expected);
    }
}

#[test]
fn an_import_by_the_name_a_misnamed_file_is_to_have_has_no_error() {
    for (misnamed, importer) in [
        (
            TODO_ITEM,
            (
                "a.component.lr",
                "import { TodoItem } from \"./todo-item.component\"\ncomponent A() { <TodoItem /> }\n",
            ),
        ),
        (
            TODO_ITEM,
            (
                "ui/a.component.lr",
                "import { TodoItem as T } from \"../todo-item.component\"\ncomponent A() { <T /> }\n",
            ),
        ),
        (
            Misnamed {
                path: "lib/todo.LR",
                right: "todo.lr",
                not_yet: "a Laros file",
                text: "export number n = 1\nrecord Todo { string id }\n",
            },
            (
                "lib/a.lr",
                concat!(
                    "import { n, Todo } from \"./todo\"\n",
                    "import * as todo from \"~/lib/todo\"\n",
                    "function void f(Todo t) { log.info(n, todo.n, t.id) }\n",
                ),
            ),
        ),
        (
            Misnamed {
                path: "lib/cart.Store.lr",
                right: "cart.store.lr",
                not_yet: "a store file",
                text: "store Cart { mut number count = 0 }\n",
            },
            (
                "lib/a.component.lr",
                "import { Cart } from \"./cart.store\"\ncomponent A() uses Cart { <p>@{Cart.count}</p> }\n",
            ),
        ),
        (
            Misnamed {
                path: "routes/Page.lr",
                right: "page.lr",
                not_yet: "the page of /",
                text: "page Home() { <p>x</p> }\n",
            },
            (
                "home.test.lr",
                "import { Home } from \"~/routes/page\"\ntest \"a\" { render(<Home />) }\n",
            ),
        ),
    ] {
        misnamed.assert_the_one_error(importer, &[]);
    }
}

/// An import that spells the wrong name, or one in a third letter case, is another mistake, which
/// has to change too. Its advice is the name that the file is to have.
#[test]
fn an_import_in_another_letter_case_is_told_the_name_the_file_is_to_have() {
    for written in ["./todo-item.Component", "./Todo-Item.component"] {
        let wrong_case = error(
            Code::F003,
            &format!("{written} names the file todo-item.component.lr in another letter case"),
            "Write \"./todo-item.component\". laros fix writes it.",
        )
        .rewritten_as("\"./todo-item.component\"");
        let importer = format!(
            "import {{ TodoItem }} from «\"{written}\"»\ncomponent A() {{ <TodoItem /> }}\n"
        );
        TODO_ITEM.assert_the_one_error(("a.component.lr", &importer), &[wrong_case]);
    }
}

#[test]
fn a_misspelled_import_is_offered_the_name_a_misnamed_file_is_to_have() {
    let no_file = error(
        Code::F002,
        "./todo-itm.component names no file: there's no todo-itm.component.lr",
        "Check the path. The folder holds todo-item.component.lr.",
    );
    TODO_ITEM.assert_the_one_error(
        (
            "a.component.lr",
            "import { TodoItem } from «\"./todo-itm.component\"»\ncomponent A() { <TodoItem /> }\n",
        ),
        &[no_file],
    );
}

/// Two files can't both have the name, but each says so itself.
#[test]
fn an_import_of_a_name_that_two_misnamed_files_are_to_have_has_no_error() {
    let other = Misnamed {
        path: "todo-item.COMPONENT.lr",
        text: "component Other() { <p>x</p> }\n",
        ..TODO_ITEM
    };
    let importer =
        "import { TodoItem } from \"./todo-item.component\"\ncomponent A() { <TodoItem /> }\n";
    let (found, _) = compare(
        &[
            (TODO_ITEM.path, TODO_ITEM.text),
            (other.path, other.text),
            ("a.component.lr", importer),
        ],
        &[],
    );
    let expected = [TODO_ITEM, other]
        .map(|file| (String::from(file.path), None, file.error().said_of_a_file()));
    assert_eq!(found, expected);
}

/// `./todo.js` is told the Laros file of that name, by the name it's to have.
#[test]
fn an_import_of_a_script_is_told_the_name_a_misnamed_file_is_to_have() {
    let todo = Misnamed {
        path: "todo.LR",
        right: "todo.lr",
        not_yet: "a Laros file",
        text: "export number n = 1\n",
    };
    for written in ["./todo.js", "./Todo.js"] {
        let script = error(
            Code::F053,
            &format!("{written} ends with .js, and the file of that name is todo.lr"),
            "Write \"./todo\". laros fix writes it.",
        )
        .rewritten_as("\"./todo\"");
        let importer = format!("import {{ n }} from «\"{written}\"»\n");
        todo.assert_the_one_error(("a.lr", &importer), &[script]);
    }
}

/// With a file of the right name there too, that one is meant. Both have their errors still.
#[test]
fn an_import_of_a_file_that_has_the_name_already_means_that_file() {
    let right = "component Other() { <p>x</p> }\n";
    let no_name = error(
        Code::F028,
        "todo-item.component.lr declares no TodoItem",
        "It shares Other.",
    );
    assert_errors_and_misnamed(
        &[
            (TODO_ITEM.path, TODO_ITEM.text),
            (TODO_ITEM.right, right),
            (
                "a.component.lr",
                concat!(
                    "import { Other, «TodoItem» } from \"./todo-item.component\"\n",
                    "component A() { <Other /> }\n",
                ),
            ),
        ],
        (TODO_ITEM.path, &TODO_ITEM.error()),
        &[no_name],
    );
}

/// What it shares is checked as ever.
#[test]
fn a_name_that_a_misnamed_file_doesnt_share_is_still_an_error() {
    let no_name = error(
        Code::F028,
        "todo-item.Component.lr declares no TodoItm",
        "It shares TodoItem. Did you mean TodoItem?",
    );
    assert_errors_and_misnamed(
        &[
            (TODO_ITEM.path, TODO_ITEM.text),
            (
                "a.component.lr",
                "import { «TodoItm» } from \"./todo-item.component\"\ncomponent A() { <TodoItm /> }\n",
            ),
        ],
        (TODO_ITEM.path, &TODO_ITEM.error()),
        &[no_name],
    );
}
