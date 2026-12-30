//! `{ ok: true; id: string } | { ok: false; error: string }`, which a function of a package gives without a name for
//! either object. An `is` or a `match` needs a name, so what's said shows the two ways to get along without one.

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const SAVES: &str = r#"
export type Saved = { ok: true; id: string };
export type NotSaved = { ok: false; error: string };
export function save(id: string): { ok: true; id: string } | { ok: false; error: string } { throw 1; }
export function saveOrNot(id: string): Saved | { ok: false; error: string } { throw 1; }
export function saveNamed(id: string): Saved | NotSaved { throw 1; }
"#;

/// A row is what a function does with the text `id`.
const IN_WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "\
import { save, saveOrNot, saveNamed, Saved, NotSaved } from \"~/bindings/saves.ts\"
record Answer { boolean ok; string? id; string? error }
function Result<string, JsError> work(string id) {",
    after: "}\n",
    beside: &[("bindings/saves.ts", SAVES)],
    without_a_type: &[],
};

/// Both have an `ok`, and it's a `boolean` in both.
#[test]
fn a_field_that_both_have_is_read_without_a_name_for_either() {
    IN_WORK.assert_right(&[
        "return Ok(if ((save(id)?).ok) \"saved\" else \"\")",
        "return Ok(if ((saveOrNot(id)?).ok) \"saved\" else \"\")",
        "return Ok(if ((saveNamed(id)?).ok) \"saved\" else \"\")",
    ]);
}

#[test]
fn a_field_of_one_of_them_needs_a_record_or_a_name_for_each() {
    let nameless =
        |r#type: &'static str| -> Says { T014::FieldNotOnNameless { r#type, name: "id" }.into() };
    let as_a_record = "Answer it = save(id)?\n return Ok(it.id ?? \"\")";
    let by_name =
        "return Ok(match (saveNamed(id)?) { Saved it => it.id; NotSaved it => it.error })";
    IN_WORK.assert_mistakes(vec![
        (
            "return Ok(«(save(id)?).id»)",
            nameless("{ ok: true; id: string } | { ok: false; error: string }"),
            as_a_record,
        ),
        // The other help: each object gets a name in the binding file.
        (
            "return Ok(«(save(id)?).id»)",
            nameless("{ ok: true; id: string } | { ok: false; error: string }"),
            by_name,
        ),
        (
            "return Ok(«(saveOrNot(id)?).id»)",
            nameless("Saved | { ok: false; error: string }"),
            &as_a_record.replace("save(", "saveOrNot("),
        ),
        // Where both have a name, they can be told apart.
        (
            "return Ok(«(saveNamed(id)?).id»)",
            T014::FieldNotInEachCase {
                r#type: "Saved | NotSaved",
                name: "id",
                none: "NotSaved",
                value: "value",
                case: "Saved",
            }
            .into(),
            by_name,
        ),
    ]);
}
