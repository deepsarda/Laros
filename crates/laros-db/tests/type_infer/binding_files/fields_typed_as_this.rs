//! `query.not`: "A getter is a field; a method that returns `this` returns the class" (API reference → 7.3 → Making a
//! class instance, and handles). So a field typed `this` is the type of the object that it's read from. What a saved
//! package has is in `packages/fields_typed_as_this`.

use laros_diagnostics::messages::T010;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::LIB;
use super::classes_of_a_binding_file::no_member;

const TABLES: (&str, &str) = (
    "bindings/tables.ts",
    "\
export class Rows<T> {
  constructor(readonly first: T) {}
  get reversed(): this { return this; }
  pages: this[] = [];
  by = (one: T): this => this;
}
",
);

const QUERIES: (&str, &str) = (
    "bindings/queries.ts",
    "\
import { Rows } from \"./tables\";
export class Query {
  text: string = \"\";
  get not(): this { return this; }
  where = (by: string): this => this;
  limit: (to: number) => this = () => this;
  next: this | null = null;
  others: this[] = [];
  sorted(): this { return this; }
}
export class Users extends Query { age: number = 1; }
export class Towns extends Rows<string> { country: string = \"\"; }
export interface Step { name: string; next: this | null }
export interface Climb extends Step { height: number }
export function walk(step: Step): void {}
",
);

/// A row is a whole function `show` of an ordinary file.
const ON_QUERIES: InProject<'static> = InProject {
    path: "lib/on_queries.lr",
    before: "\
import { Query, Users, Towns, Step, Climb, walk } from \"~/bindings/queries.ts\"
import { Rows } from \"~/bindings/tables.ts\"
record Link { string name; Link? next }",
    beside: &[QUERIES, TABLES],
    ..LIB
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

#[test]
fn a_field_typed_as_this_is_the_type_of_its_object() {
    ON_QUERIES.assert_types(&[
        (
            "function Query show(Query query) { return query.not }",
            &["query: Query", "query.not: Query"],
        ),
        (
            "function string show(Query query) { return query.not.not.text }",
            &[
                "query: Query",
                "query.not: Query",
                "query.not.not: Query",
                "query.not.not.text: string",
            ],
        ),
        // Inside of another type.
        (
            "function Query? show(Query query) { return query.next }",
            &["query: Query", "query.next: Query?"],
        ),
        (
            "function List<Query> show(Query query) { return query.others }",
            &["query: Query", "query.others: List<Query>"],
        ),
        // What a function in a field gives, whether its type is written or not.
        (
            "function Result<Query, JsError> show(Query query) { return query.where(\"a\") }",
            &[
                "query: Query",
                "\"a\": string",
                "query.where(\"a\"): Result<Query, JsError>",
            ],
        ),
        (
            "function Result<Query, JsError> show(Query query) { return query.limit(3) }",
            &[
                "query: Query",
                "3: number",
                "query.limit(3): Result<Query, JsError>",
            ],
        ),
    ]);
}

/// `Users extends Query`, and `Towns extends Rows<string>`, which is in another file.
#[test]
fn a_field_of_a_parent_is_the_type_of_the_class_that_is_asked() {
    ON_QUERIES.assert_types(&[
        (
            "function number show(Users users) { return users.not.age }",
            &["users: Users", "users.not: Users", "users.not.age: number"],
        ),
        (
            "function Users? show(Users users) { return users.next }",
            &["users: Users", "users.next: Users?"],
        ),
        (
            "function List<Users> show(Users users) { return users.others }",
            &["users: Users", "users.others: List<Users>"],
        ),
        (
            "function Result<Users, JsError> show(Users users) { return users.where(\"a\") }",
            &[
                "users: Users",
                "\"a\": string",
                "users.where(\"a\"): Result<Users, JsError>",
            ],
        ),
        (
            "function string show(Towns towns) { return towns.reversed.country }",
            &[
                "towns: Towns",
                "towns.reversed: Towns",
                "towns.reversed.country: string",
            ],
        ),
        (
            "function List<Towns> show(Towns towns) { return towns.pages }",
            &["towns: Towns", "towns.pages: List<Towns>"],
        ),
        (
            "function Climb? show(Climb climb) { return climb.next }",
            &["climb: Climb", "climb.next: Climb?"],
        ),
    ]);
    ON_QUERIES.assert_right(&["function Query show(Users users) { return users.not }"]);
}

#[test]
fn a_field_of_a_generic_class_keeps_its_type_arguments() {
    ON_QUERIES.assert_types(&[
        (
            "function string show(Rows<string> rows) { return rows.reversed.first }",
            &[
                "rows: Rows<string>",
                "rows.reversed: Rows<string>",
                "rows.reversed.first: string",
            ],
        ),
        (
            "function Result<Rows<string>, JsError> show(Rows<string> rows) { return rows.by(\"a\") }",
            &[
                "rows: Rows<string>",
                "\"a\": string",
                "rows.by(\"a\"): Result<Rows<string>, JsError>",
            ],
        ),
    ]);
}

/// The object is the one that the braces make, and the walk through a type that holds itself comes to an end.
#[test]
fn a_field_typed_as_this_is_written_in_braces_and_held_as_a_record_of_yours() {
    ON_QUERIES.assert_right(&[
        "function Step show(Step other) { return { name: \"a\", next: other } }",
        "function Step show(Step other) { return Step { name: \"a\", next: other } }",
        "function Step show() { return { name: \"a\", next: null } }",
        "function Step show() { return { name: \"a\", next: { name: \"b\", next: null } } }",
        "function Climb show(Climb other) { return { name: \"a\", height: 1, next: other } }",
        "function Result<void, JsError> show(Step other) { return walk({ name: \"a\", next: other }) }",
        "function Link show(Step step) { return step }",
        "function Result<void, JsError> show(Link link) { return walk(link) }",
    ]);
}

#[test]
fn a_field_typed_as_this_has_to_fit_where_it_goes() {
    ON_QUERIES.assert_mistakes(vec![
        (
            "function Users show(Query query) { return «query.not» }",
            mismatch("Query", "Users"),
            "function Users show(Users users) { return users.not }",
        ),
        (
            "function string show(Query query) { return «query.not» }",
            mismatch("Query", "string"),
            "function string show(Query query) { return query.not.text }",
        ),
        (
            "function number show(Query query) { return «query.not.age» }",
            no_member("Query", "age"),
            "function number show(Users users) { return users.not.age }",
        ),
        (
            "function Query show(Query query) { return «query.next» }",
            T010::MaybeNull { found: "Query?" }.into(),
            "function Query show(Query query) { return query.next ?? query }",
        ),
        (
            "function Rows<number> show(Rows<string> rows) { return «rows.reversed» }",
            mismatch("Rows<string>", "Rows<number>"),
            "function Rows<string> show(Rows<string> rows) { return rows.reversed }",
        ),
        (
            "function Step show() { return { name: \"a\", next: «5» } }",
            mismatch("number", "Step?"),
            "function Step show(Step other) { return { name: \"a\", next: other } }",
        ),
        // Each step behind a `Climb` is one too.
        (
            "function Climb show(Step step) { return { name: \"a\", height: 1, next: «step» } }",
            mismatch("Step", "Climb?"),
            "function Climb show(Climb climb) { return { name: \"a\", height: 1, next: climb } }",
        ),
    ]);
}

/// "A handle's fields are the library's, not state", so any code may set them.
#[test]
fn a_field_typed_as_this_is_set_to_an_object_of_the_same_type() {
    ON_QUERIES.assert_mistakes(vec![
        (
            "function void show(Query query) { query.next = «5» }",
            mismatch("number", "Query?"),
            "function void show(Query query) { query.next = query }",
        ),
        (
            "function void show(Users users, Query query) { users.next = «query» }",
            mismatch("Query", "Users?"),
            "function void show(Users users, Query query) { query.next = users }",
        ),
        (
            "function void show(Users users, Query query) { users.others.append(«query») }",
            mismatch("Query", "Users"),
            "function void show(Users users, Query query) { query.others.append(users) }",
        ),
    ]);
}
