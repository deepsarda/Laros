//! The type of each name that a pattern makes, and of the matched value beside it (Language specification → Patterns →
//! Pattern forms).

use laros_diagnostics::messages::{T014, T025};

use crate::programs::{assert_no_row_is_wrong, types_of_all_expressions};

use super::{In, assert_errors};

/// Checks right statements, and the types of all their expressions.
fn assert_types(place: In, rows: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (body, types) in rows {
        match types_of_all_expressions(place.program(&place.source(body))) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{body}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{body}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn a_name_has_the_type_of_what_it_stands_for() {
    assert_types(
        In::Function,
        &[
            // Members that are types, in both forms.
            (
                "string x = match (who) {
                  User u   => u.username
                  Admin(a) => a.name
                }",
                &[
                    "who: Account",
                    "u: User",
                    "u.username: string",
                    "a: Admin",
                    "a.name: string",
                    "match (who) { User u => u.username Admin(a) => a.name }: string",
                ],
            ),
            (
                "string? x = match (actor) {
                  User u  => u.name
                  Admin m => m.name
                  Guest g => g.nickname
                }",
                &[
                    "actor: Actor",
                    "u: User",
                    "u.name: string",
                    "m: Admin",
                    "m.name: string",
                    "g: Guest",
                    "g.nickname: string?",
                    "match (actor) { User u => u.name Admin m => m.name Guest g => g.nickname }: string?",
                ],
            ),
            (
                "number x = match (width) {
                  number n => n
                  Auto     => 0
                }",
                &[
                    "width: Width",
                    "n: number",
                    "0: number",
                    "match (width) { number n => n Auto => 0 }: number",
                ],
            ),
            // The values of a case, in their order, and those of a union with a type of its own.
            (
                "boolean x = match (door) {
                  Open(w, p) => w && p == Free
                  Closed     => false
                }",
                &[
                    "door: Door",
                    "w: boolean",
                    "p: Plan",
                    "Free: Plan",
                    "p == Free: boolean",
                    "w && p == Free: boolean",
                    "false: boolean",
                    "match (door) { Open(w, p) => w && p == Free Closed => false }: boolean",
                ],
            ),
            (
                "User? x = match (loaded) {
                  Got(item) => item
                  Missed    => null
                }",
                &[
                    "loaded: Loaded<User>",
                    "item: User",
                    "null: User?",
                    "match (loaded) { Got(item) => item Missed => null }: User?",
                ],
            ),
            // One name for one type on both sides of a bar.
            (
                "number x = match (shape) {
                  Circle(n) | Rect(n, _) => n
                }",
                &[
                    "shape: Shape",
                    "n: number",
                    "match (shape) { Circle(n) | Rect(n, _) => n }: number",
                ],
            ),
            // Cases in cases.
            (
                r#"string x = match (saved) {
                  Ok(note)                    => note.title
                  Err(TitleError(Empty))      => ""
                  Err(TitleError(TooLong(m))) => "@{m}"
                  Err(SaveError e)            => if (e == Full) "full" else "stale"
                }"#,
                &[
                    "saved: Result<Note, NoteError>",
                    "note: Note",
                    "note.title: string",
                    "\"\": string",
                    "m: number",
                    "\"@{m}\": string",
                    "e: SaveError",
                    "Full: SaveError",
                    "e == Full: boolean",
                    "\"full\": string",
                    "\"stale\": string",
                    "if (e == Full) \"full\" else \"stale\": string",
                    "match (saved) { Ok(note) => note.title Err(TitleError(Empty)) => \"\" Err(TitleError(TooLong(m))) => \"@{m}\" Err(SaveError e) => if (e == Full) \"full\" else \"stale\" }: string",
                ],
            ),
            (
                "TitleError? x = match (checked) {
                  Ok(_)  => null
                  Err(e) => e
                }",
                &[
                    "checked: Result<string, TitleError>",
                    "null: TitleError?",
                    "e: TitleError",
                    "match (checked) { Ok(_) => null Err(e) => e }: TitleError?",
                ],
            ),
        ],
    );
}

#[test]
fn an_arm_gives_its_type_to_the_name_and_not_to_the_matched_value() {
    assert_types(
        In::Function,
        &[
            (
                "Account x = match (who) {
                  User u  => who
                  Admin a => a
                }",
                &[
                    "who: Account",
                    "who: Account",
                    "a: Admin",
                    "match (who) { User u => who Admin a => a }: Account",
                ],
            ),
            // Below `null`, a name holds a value, and the matched variable may still be `null`.
            (
                "string? x = match (text) {
                  null => text
                  t    => t.trim()
                }",
                &[
                    "text: string?",
                    "text: string?",
                    "t: string",
                    "t.trim(): string",
                    "match (text) { null => text t => t.trim() }: string?",
                ],
            ),
            (
                r#"string x = match (text) {
                  string t => t
                  _        => text ?? ""
                }"#,
                &[
                    "text: string?",
                    "t: string",
                    "text: string?",
                    "\"\": string",
                    "text ?? \"\": string",
                    "match (text) { string t => t _ => text ?? \"\" }: string",
                ],
            ),
            (
                "Plan x = match (choice) {
                  null => Free
                  p    => p
                }",
                &[
                    "choice: Plan?",
                    "Free: Plan",
                    "p: Plan",
                    "match (choice) { null => Free p => p }: Plan",
                ],
            ),
            // Above it, the name may be `null` too.
            (
                r#"string? x = match (text) {
                  "a" => null
                  t   => t
                }"#,
                &[
                    "text: string?",
                    "null: string?",
                    "t: string?",
                    "match (text) { \"a\" => null t => t }: string?",
                ],
            ),
        ],
    );
}

#[test]
fn a_name_on_both_sides_of_a_bar_has_one_type() {
    assert_errors(
        In::Function,
        vec![
            (
                "string x = match (setting) {
                  Amount(v) | Label(«v») => \"set\"
                }",
                vec![
                    T025::TwoTypes {
                        name: "v",
                        first: "number",
                        second: "string",
                    }
                    .into(),
                ],
            ),
            (
                "string x = match (who) {
                  User u | «Admin u» => u.name
                }",
                vec![
                    T025::TwoTypes {
                        name: "u",
                        first: "User",
                        second: "Admin",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

#[test]
fn the_matched_value_may_still_be_null_in_an_arm_below_null() {
    assert_errors(
        In::Function,
        vec![(
            r#"string x = match (text) {
              null => ""
              _    => «text.trim»()
            }"#,
            vec![
                T014::NullableReceiver {
                    inner: "string",
                    name: "trim",
                }
                .into(),
            ],
        )],
    );
}
