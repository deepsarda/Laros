//! "Each type has one provider" and "an app marks at most one" `@identity` (Language specification → Effects and
//! contexts → Provided values, rules 2 and 7), "two tags in one app can't have the same name" (Declarations → Other
//! declarations, rule 1), and an app has one `session` (API reference → 6.1 The session).

use laros_db::shown_in_project;
use laros_diagnostics::Message;
use laros_diagnostics::messages::{F005, F034, T033, T046};

use crate::marked_rows::without_marks;
use crate::{make_db, render_diags};

const TYPES: (&str, &str) = (
    "lib/types.lr",
    "\
record SessionData { string userId }
record Viewer { string id }
record Org { string name }
record Lang { string code }
",
);

/// Checks that a project whose files are `files`, by their paths, has the errors at its marks, and no other.
#[track_caller]
fn assert_errors(files: &[(&str, &str)], says: Vec<Message>) {
    let mut says = says.into_iter();
    let mut expected = Vec::new();
    let mut unmarked = Vec::new();
    for &(path, marked) in files {
        let marks = marked.matches('«').count();
        let of_file: Vec<Message> = says.by_ref().take(marks).collect();
        let (text, errors) = without_marks(path, marked, &of_file);
        expected.extend(errors);
        unmarked.push((path, text));
    }
    assert_eq!(says.next(), None, "an error without a mark");
    let files: Vec<(&str, &str)> = unmarked.iter().map(|(path, it)| (*path, &**it)).collect();
    let db = make_db(&files);
    assert_eq!(render_diags(&db, &shown_in_project(&db)), expected);
}

/// Two files that each declare one of the same, with the mark where the error is if it's the second.
struct Twice<'a> {
    files: [&'a str; 2],
    /// A file that reads what they declare. Its errors are the same, whichever of the two comes first.
    reader: (&'a str, Vec<Message>),
}

impl Twice<'_> {
    /// Checks both orders of the two files. Each time the second by its path has the one error that `says` gives, for
    /// which of `files` that is and for the place of the other.
    #[track_caller]
    fn assert_second_is_refused(&self, says: impl Fn(usize, &str) -> Message) {
        for (first, second) in [(0, 1), (1, 0)] {
            let above = self.files[first].split('«').next().unwrap_or_default();
            let place = format!("lib/a.server.lr:{}", above.matches('\n').count() + 1);
            let without_error = self.files[first].replace(['«', '»'], "");
            let (reader, errors) = &self.reader;
            let mut all = vec![says(second, &place)];
            all.extend(errors.iter().cloned());
            let files = [
                ("lib/a.server.lr", &*without_error),
                ("lib/b.server.lr", self.files[second]),
                ("lib/reader.server.lr", reader),
                TYPES,
            ];
            assert_errors(&files, all);
        }
    }

    /// [`Self::assert_second_is_refused`] for two providers of a `value`, called `functions`.
    #[track_caller]
    fn assert_one_provider(&self, functions: [&str; 2], value: &str) {
        self.assert_second_is_refused(|second, place| {
            let (function, other) = (functions[second], functions[1 - second]);
            T046::Provider {
                function,
                other,
                place,
                value,
            }
            .into()
        });
    }
}

/// Neither counts for who reads a `Lang`, so nothing depends on the name of a file.
#[test]
fn two_providers_of_one_type_that_differ_are_one_error() {
    let files = [
        "import { Lang } from \"./types\"\n\n@provides\nfunction Lang «lang»() { return Lang { code: \"en\" } }\n",
        "import { Lang } from \"./types\"\n@provides\nfunction Lang? «noLang»() { return null }\n",
    ];
    let reads = "\
import { Lang } from \"./types\"
@public expose function string f() uses Lang { return Lang.code }
@public expose function string g() uses Lang? { return Lang?.code ?? \"en\" }
expose function string h() requires Lang { return Lang.code }
";
    let reader = (reads, vec![]);
    Twice { files, reader }.assert_one_provider(["lang", "noLang"], "Lang");
}

/// What both give counts, so the mistake of a reader stays.
#[test]
fn two_providers_that_give_the_same_are_one_error_and_a_reader_keeps_its_own() {
    let files = [
        "import { Lang } from \"./types\"\n\n@provides\nfunction Lang «lang»() { return Lang { code: \"en\" } }\n",
        "import { Lang } from \"./types\"\n@provides\nfunction Lang «german»() { return Lang { code: \"de\" } }\n",
    ];
    let reads = "\
import { Lang } from \"./types\"
@public expose function string f() uses «Lang?» { return \"\" }
";
    let reader = (reads, vec![T033::AlwaysThere { value: "Lang" }.into()]);
    Twice { files, reader }.assert_one_provider(["lang", "german"], "Lang");
}

/// Nobody knows what it provides, so that may be the `Lang` that others read.
#[test]
fn a_provider_with_a_misspelled_type_is_one_error() {
    let server = "\
import { Lang } from \"./types\"
@provides function «Langg» lang() { return Lang { code: \"en\" } }
@public expose function string f() uses Lang { return Lang.code }
@public expose function string g() uses Lang? { return Lang?.code ?? \"en\" }
";
    let (name, near) = ("Langg", "Lang");
    let files = [("lib/a.server.lr", server), TYPES];
    assert_errors(&files, vec![F034::Near { name, near }.into()]);
}

const VIEWER: &str = "\
import { SessionData, Viewer } from \"./types\"
@identity(user: id)
function Viewer? «currentViewer»(SessionData data) { return Viewer { id: data.userId } }
";

const SESSION: &str = "@maxAge(30d) session SessionData\n";

/// The first is the design's own example. One error is enough where the second gives the same type.
#[test]
fn a_second_identity_is_one_error() {
    let of_org = "\
import { SessionData, Org } from \"./types\"

@identity(user: name)
function Org? «currentOrg»(SessionData data) { return Org { name: data.userId } }
";
    let of_viewer = "\
import { SessionData, Viewer } from \"./types\"

@identity(user: id)
function Viewer? «currentOrg»(SessionData data) { return null }
";
    let reads_both = "\
import { SessionData, Org, Viewer } from \"./types\"
expose function string f() requires Viewer { return Viewer.id }
expose function string g() requires Org { return Org.name }
";
    let reads_one = "\
import { SessionData, Viewer } from \"./types\"
expose function string f() requires Viewer { return Viewer.id }
";
    for (other, reads) in [(of_org, reads_both), (of_viewer, reads_one)] {
        let reader = format!("{reads}{SESSION}");
        let twice = Twice {
            files: [VIEWER, other],
            reader: (&reader, vec![]),
        };
        let functions = ["currentViewer", "currentOrg"];
        twice.assert_second_is_refused(|second, place| {
            let (function, other) = (functions[second], functions[1 - second]);
            T046::Identity {
                function,
                other,
                place,
            }
            .into()
        });
    }
}

#[test]
fn a_provider_of_the_visitors_type_beside_the_identity_is_an_error() {
    let admin = "\
import { Viewer } from \"./types\"


@provides function Viewer «admin»() { return Viewer { id: \"1\" } }
";
    let reads = "\
import { SessionData, Viewer } from \"./types\"
expose function string f() requires Viewer { return Viewer.id }
";
    let reader = format!("{reads}{SESSION}");
    let twice = Twice {
        files: [VIEWER, admin],
        reader: (&reader, vec![]),
    };
    twice.assert_one_provider(["currentViewer", "admin"], "Viewer");
}

/// Of two that differ neither counts, so `session.start` takes the record of either.
#[test]
fn a_second_session_is_one_error() {
    let of_data =
        "import { SessionData } from \"./types\"\n\n«@maxAge(30d)\nsession SessionData»\n";
    let of_org = "import { Org } from \"./types\"\n«@maxAge(30d)\nsession Org»\n";
    let of_data_again =
        "import { SessionData } from \"./types\"\n«@maxAge(1d)\nsession SessionData»\n";
    let starts = "\
import { SessionData } from \"./types\"
@public expose function void signIn() { session.start(SessionData { userId: \"1\" }) }
";
    for files in [[of_data, of_org], [of_data, of_data_again]] {
        let reader = (starts, vec![]);
        Twice { files, reader }.assert_second_is_refused(|_, place| T046::Session { place }.into());
    }
}

#[test]
fn a_second_tag_of_one_name_is_an_error() {
    let name = "Todos";
    let files = [
        "
tag «Todos»

@writes(Todos)
function Result<void, HttpError> saveAll() {
  http.put<void>(\"https://todos.example/all\")?
  return Ok()
}
",
        "\
tag «Todos»(string id)

@writes(Todos(\"1\"))
function Result<void, HttpError> save() {
  http.put<void>(\"https://todos.example/1\")?
  return Ok()
}
",
    ];
    let reader = ("", vec![]);
    Twice { files, reader }.assert_second_is_refused(|_, place| T046::Tag { name, place }.into());

    // One of them in a file of the database.
    let place = "db/todos.lr:1";
    let files = [
        ("db/todos.lr", "tag Todos\n"),
        ("lib/a.server.lr", "tag «Todos»\n"),
    ];
    assert_errors(&files, vec![T046::Tag { name, place }.into()]);
}

/// Each names the first one, which stays.
#[test]
fn each_further_one_in_a_file_is_an_error_at_its_own_place() {
    let provider = |function| {
        let (other, place, value) = ("one", "lib/a.server.lr:2", "Lang");
        T046::Provider {
            function,
            other,
            place,
            value,
        }
        .into()
    };
    let file = "\
record Lang { string code }
@provides function Lang one() { return Lang { code: \"a\" } }
@provides function Lang «two»() { return Lang { code: \"b\" } }
@provides function Lang «three»() { return Lang { code: \"c\" } }
@maxAge(1d) session Lang
«@maxAge(1d) session Lang»
";
    let place = "lib/a.server.lr:5";
    let says = vec![
        provider("two"),
        provider("three"),
        T046::Session { place }.into(),
    ];
    assert_errors(&[("lib/a.server.lr", file)], says);
}

/// The name is the mistake, and one mistake is one error.
#[test]
fn two_of_one_name_in_one_file_have_the_error_for_that_name_alone() {
    let twice = |name, first| F005::AnythingElse { name, first }.into();
    let file = "\
record Lang { string code }
@provides function Lang one() { return Lang { code: \"a\" } }
@provides function Lang «one»() { return Lang { code: \"a\" } }
tag Todos
tag «Todos»
";
    let says = vec![
        twice("one", "the function on line 2"),
        twice("Todos", "the tag on line 4"),
    ];
    assert_errors(&[("lib/a.server.lr", file)], says);
}

/// One of each. The `Lang` of another file is a type of its own, and so has a provider of its own.
#[test]
fn an_app_with_one_of_each_is_right() {
    let first = "\
import { SessionData, Viewer, Org } from \"./types\"
record Lang { string code }

@maxAge(30d) session SessionData
@identity(user: id) @provides
function Viewer? viewer(SessionData data) { return Viewer { id: data.userId } }
@provides function Lang lang() { return Lang { code: \"en\" } }
@provides function Result<Org, Denial> org() requires Viewer { return Ok(Org { name: Viewer.id }) }

tag Todos
tag Orders
";
    let second = "\
record Lang { string code }
@provides function Lang lang() { return Lang { code: \"b\" } }
function Lang fallback() { return Lang { code: \"c\" } }

tag Notes
";
    let files = [
        ("lib/a.server.lr", first),
        ("lib/b.server.lr", second),
        TYPES,
    ];
    assert_errors(&files, vec![]);
}

/// "A test's `provide` replaces the provider for its block" (Security → Providers).
#[test]
fn a_test_provides_a_value_of_its_own() {
    let server = "\
import { Lang } from \"./types\"
@provides function Lang lang() { return Lang { code: \"en\" } }
";
    let test = "\
import { Lang } from \"./types\"
function Lang fake() { return Lang { code: \"xx\" } }
test \"in German\" {
  provide Lang { code: \"de\" }
  assert true
}
test \"in no language\" {
  provide fake()
  assert true
}
";
    let files = [("lib/a.server.lr", server), ("lib/a.test.lr", test), TYPES];
    assert_errors(&files, vec![]);
}
