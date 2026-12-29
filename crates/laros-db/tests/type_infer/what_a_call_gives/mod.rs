//! What a call gives, by the function that's called and by the body that calls it: the value, an `Async` or a
//! `Stream`, or a `Result<…, RequestError<E>>` (Language specification → Expressions → Calls, rule 6).

mod by_the_calling_body;
mod calls_started_together;
mod mistakes_with_its_value;
mod project;
mod using_its_value;

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, types_of_all_expressions, wrong_errors,
};

/// A body that calls something. A row's line goes where `HERE` is.
#[derive(Debug, Clone, Copy)]
struct Body {
    path: &'static str,
    item: &'static str,
    source: &'static str,
}

/// `db.notes` names a file and `Async` a type, so they aren't values. The details of a live value's state "have no type
/// to write" (API reference → 9.1), so a row has their members only.
const WITHOUT_A_TYPE: &[&str] = &["db", "db.notes", "Async", "p", "f"];

impl Body {
    fn source(self, line: &str) -> String {
        let source = self.source.replace("HERE", line);
        let imports = project::imports_for(&source.replace(['«', '»'], " "));
        format!("{imports}{source}")
    }

    fn program(self, source: &str) -> Program<'_> {
        Program {
            path: self.path,
            item: self.item,
            source,
            beside: project::FILES,
        }
    }

    /// What's wrong with a right line, whose expressions have these types. The rest of the program has no error either.
    fn difference(self, line: &str, types: &[&str]) -> Option<String> {
        let found = match types_of_all_expressions(self.program(&self.source(line))) {
            Ok(found) => found,
            Err(errors) => return Some(format!("is right, and has:\n{errors}")),
        };
        let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let of_the_line = |found: &String| {
            let expression = found.rsplit_once(": ").map_or("", |(text, _)| text);
            words.contains(expression) && !WITHOUT_A_TYPE.contains(&expression)
        };
        let found: Vec<String> = found.into_iter().filter(of_the_line).collect();
        (found != types).then(|| format!("has the types {found:#?}"))
    }
}

/// Rows that are checked together, so that a failure shows all that are wrong.
#[derive(Debug, Default)]
struct Table {
    rows: usize,
    wrong: Vec<String>,
}

impl Table {
    /// Right lines with the types of their expressions, each in each of the bodies.
    fn types(&mut self, bodies: &[Body], lines: &[(&str, &[&str])]) {
        for body in bodies {
            for (line, types) in lines {
                self.row(*body, line, body.difference(line, types));
            }
        }
    }

    /// Wrong lines, each in each of the bodies. `«…»` marks the place of each error.
    fn errors(&mut self, bodies: &[Body], lines: Vec<(&str, Vec<Says>)>) {
        for (line, says) in lines {
            for body in bodies {
                let source = body.source(line);
                self.row(*body, line, wrong_errors(body.program(&source), &says));
            }
        }
    }

    fn row(&mut self, body: Body, line: &str, difference: Option<String>) {
        self.rows += 1;
        if let Some(difference) = difference {
            let (path, item) = (body.path, body.item);
            self.wrong
                .push(format!("`{line}` in `{item}` of {path}\n  {difference}"));
        }
    }

    fn assert_no_row_is_wrong(&self) {
        assert_no_row_is_wrong(self.rows, &self.wrong);
    }
}

fn assert_types(bodies: &[Body], lines: &[(&str, &[&str])]) {
    let mut table = Table::default();
    table.types(bodies, lines);
    table.assert_no_row_is_wrong();
}

fn assert_errors(bodies: &[Body], lines: Vec<(&str, Vec<Says>)>) {
    let mut table = Table::default();
    table.errors(bodies, lines);
    table.assert_no_row_is_wrong();
}

const COMPONENT: Body = Body {
    path: "ui/a.component.lr",
    item: "A",
    source: "Note one = Note { id: \"n\", text: \"t\" }\ncomponent A(Async<Note, NoteError> shown) {\n  HERE\n  <p>a</p>\n}\n",
};

const HANDLER: Body = Body {
    path: "ui/a.component.lr",
    item: "A",
    source: "component A(Note one) {\n  <button on:click=@{() => {\n    HERE\n  }}>a</button>\n}\n",
};

const EXPOSED: Body = Body {
    path: "routes/a.server.lr",
    item: "a",
    source: "@public\nexpose function Result<Note, NoteError> a(Note one, Note other) {\n  HERE\n  return Ok(other)\n}\n",
};

const TEST: Body = Body {
    path: "lib/a.test.lr",
    item: "a note",
    source: "test \"a note\" {\n  Note one = Note { id: \"n\", text: \"t\" }\n  HERE\n}\n",
};
