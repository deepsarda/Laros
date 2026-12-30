//! Who may change a part of a value, `todos[i].done = true` or `profile.tags.append("web")`, and who may not
//! (Language specification → Statements → Assignment).

mod after_a_test_for_null;
mod after_an_updating_call;
mod by_its_owner;
mod by_others;
mod where_nothing_may_be;

use laros_diagnostics::messages::{T015, T016};

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, does_not_fit, types_of_all_expressions, wrong_errors,
};

const TYPES: &str = "\
record Address { string city }
record Profile {
  string name
  number age
  Address? home
  List<string> tags
  Map<string, number> scores
}
record Todo { string title; boolean done; List<string> tags }
";

/// Where a row's body stands.
#[derive(Debug, Clone, Copy)]
enum In {
    /// A function that has a value of each kind to start from.
    Function,
    /// A component with a prop of each kind.
    Component,
    /// A store.
    Store,
    /// A component that uses a store of another file.
    UsesStore,
    /// A page with a parameter.
    Page,
}

const THEME: &str = "store Theme { mut string mode = \"light\"; mut List<string> recent = [] }\n";

impl In {
    fn source(self, body: &str) -> String {
        let header = match self {
            Self::Function => {
                "List<string> words = [\"a\"]\n\
                 function void change(Profile who, Profile? maybe, List<Todo> all, Map<string, number> ages, string key)"
            }
            Self::Component => "component TodoItem(Todo todo, List<string> names)",
            Self::Store => "store Cart",
            Self::UsesStore => "component ThemeButton() uses Theme",
            Self::Page => "page Invoice(number id)",
        };
        let import = if matches!(self, Self::UsesStore) {
            "import { Theme } from \"~/lib/theme.store\"\n"
        } else {
            ""
        };
        format!("{import}{TYPES}{header} {{\n{body}\n}}\n")
    }

    fn program(self, source: &str) -> Program<'_> {
        let (path, item) = match self {
            Self::Function => ("lib/a.lr", "change"),
            Self::Component => ("components/todo-item.component.lr", "TodoItem"),
            Self::Store => ("lib/cart.store.lr", "Cart"),
            Self::UsesStore => ("components/theme-button.component.lr", "ThemeButton"),
            Self::Page => ("routes/invoices/[id]/page.lr", "Invoice"),
        };
        let beside = &[("lib/theme.store.lr", THEME)];
        Program {
            path,
            item,
            source,
            beside,
        }
    }
}

/// Checks right programs: a body, and the types of all its expressions.
fn assert_types(rows: &[(In, &str, &[&str])]) {
    let mut wrong = Vec::new();
    for (place, body, types) in rows {
        match types_of_all_expressions(place.program(&place.source(body))) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{body}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{body}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

/// Checks wrong programs: a body with its one place marked, and what the error says.
fn assert_errors(rows: Vec<(In, &str, Says)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (place, body, says) in rows {
        if let Some(difference) = wrong_errors(place.program(&place.source(body)), &[says]) {
            wrong.push(format!("{body}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

fn not_mutable(name: &'static str) -> Says {
    T016::NotMutable { name }.into()
}

/// An updating method on what isn't `mut`, with the method that gives a new value.
fn needs_mut(name: &'static str, twin: &'static str) -> Says {
    T015::NeedsMutReceiver { name, twin }.into()
}

fn owned_outside(name: &'static str, owner: &'static str, here: &'static str) -> Says {
    T016::OwnedOutside { name, owner, here }.into()
}

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}
