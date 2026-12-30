//! "The name of a provided union is its value too" (Language specification → Expressions → Type names as values). So with
//! a `Viewer` that's a member, an admin or a bot, `Viewer.name` reads a field that every case has, and a test of `Viewer`
//! counts for it. Behind the dot a case is still a case, as in `Mode.Light`.

use laros_diagnostics::messages::{T010, T014, T033};

use crate::rows_in_a_project::InProject;

const PROVIDED: (&str, &str) = (
    "identity.server.lr",
    "\
record Kept { string id }
record Member { string id; string name; string phone }
record Admin { string id; string name; number level }
record Bot { string id; string name; string maker }
union Viewer = type Member | type Admin | type Bot
impl Viewer { function string label() { return self.name } }
union Mode = Light | Dark(number level)

@maxAge(30d)
session Kept

@identity(user: id)
function Viewer? currentViewer(Kept it) { return Member { id: it.id, name: \"Asha\", phone: \"\" } }

@provides
function Mode mode() { return Light }
",
);

/// A row is a whole function `work` on the server.
const ON_THE_SERVER: InProject<'static> = InProject {
    path: "orders.server.lr",
    item: "work",
    before: "import { Viewer, Member, Bot, Mode } from \"./identity.server\"",
    after: "",
    beside: &[PROVIDED],
    without_a_type: &[],
};

#[test]
fn a_field_that_every_case_has_is_read_by_the_name_of_the_type() {
    ON_THE_SERVER.assert_types(&[
        (
            "expose function string work() requires Viewer { return Viewer.name }",
            &["Viewer: Viewer", "Viewer.name: string"],
        ),
        (
            "@public\nexpose function string work() uses Viewer? { return Viewer?.name ?? \"guest\" }",
            &[
                "Viewer: Viewer?",
                "Viewer?.name: string?",
                "\"guest\": string",
                "Viewer?.name ?? \"guest\": string",
            ],
        ),
    ]);
    ON_THE_SERVER.assert_right(&[
        "@public\nexpose function string work() uses Viewer? {\n  if (Viewer == null) { return \"\" }\n  return Viewer.name\n}",
        "expose function string work() requires Viewer {\n  Viewer me = Viewer\n  return me.name\n}",
        "expose function string work() requires Viewer { return Viewer.label() }",
    ]);
}

#[test]
fn a_test_of_the_name_rules_a_case_out() {
    ON_THE_SERVER.assert_types(&[
        (
            "expose function string work() requires Viewer {\n  if (Viewer is Bot) { return Viewer.maker }\n  return Viewer.name\n}",
            &[
                "Viewer: Viewer",
                "Viewer is Bot: boolean",
                "Viewer: Bot",
                "Viewer.maker: string",
                "Viewer: Viewer",
                "Viewer.name: string",
            ],
        ),
        (
            "@public\nexpose function number work() uses Mode {\n  if (Mode is Light) { return 0 }\n  return Mode.level\n}",
            &[
                "Mode: Mode",
                "Mode is Light: boolean",
                "0: number",
                "Mode: Mode",
                "Mode.level: number",
            ],
        ),
    ]);
    ON_THE_SERVER.assert_right(&[
        "@public\nexpose function string work() uses Viewer? {\n  if (Viewer == null || Viewer is Bot) { return \"\" }\n  return Viewer.name\n}",
        "expose function string work() requires Viewer { return if (Viewer is Member) Viewer.phone else \"\" }",
    ]);
}

#[test]
fn a_case_behind_the_name_is_still_that_case() {
    ON_THE_SERVER.assert_types(&[
        // With a clause, so that the name alone is a value too.
        (
            "@public\nexpose function boolean work() uses Mode { return Mode == Mode.Light }",
            &[
                "Mode: Mode",
                "Mode: no type",
                "Mode.Light: Mode",
                "Mode == Mode.Light: boolean",
            ],
        ),
        (
            "function Mode work() { return Mode.Dark(2) }",
            &["Mode: no type", "2: number", "Mode.Dark(2): Mode"],
        ),
    ]);
    ON_THE_SERVER.assert_mistakes(vec![(
        "expose function boolean work() requires Viewer { return Viewer == «Viewer.Member» }",
        T010::RecordForAValue { name: "Member" }.into(),
        "expose function boolean work() requires Viewer { return Viewer is Member }",
    )]);
}

#[test]
fn a_name_that_not_every_case_has_is_an_error_at_the_whole_read() {
    let in_viewer =
        |code: &str| format!("expose function string work() requires Viewer {{\n  {code}\n}}");
    ON_THE_SERVER.assert_mistakes(vec![
        // Only a `Bot` has one.
        (
            &in_viewer("return «Viewer.maker»"),
            T014::FieldNotInEachCase {
                r#type: "Viewer",
                name: "maker",
                none: "Member",
                value: "Viewer",
                case: "Bot",
            }
            .into(),
            &in_viewer("return if (Viewer is Bot) Viewer.maker else \"\""),
        ),
        (
            &in_viewer("if (Viewer is Member) { return \"\" }\n  return «Viewer.maker»"),
            T014::FieldNotInEachCase {
                r#type: "Viewer",
                name: "maker",
                none: "Admin",
                value: "Viewer",
                case: "Bot",
            }
            .into(),
            &in_viewer(
                "if (Viewer is Member || Viewer is Admin) { return \"\" }\n  return Viewer.maker",
            ),
        ),
        // No case has one.
        (
            &in_viewer("return «Viewer.address»"),
            T014::NoSuchMember {
                ty: "Viewer",
                name: "address",
            }
            .into(),
            &in_viewer("return Viewer.id"),
        ),
        (
            &in_viewer("return «Viewer.nmae»"),
            T014::Near {
                ty: "Viewer",
                name: "nmae",
                near: "name",
            }
            .into(),
            &in_viewer("return Viewer.name"),
        ),
        // A slip in a case.
        (
            "@public\nexpose function boolean work() uses Mode { return Mode == «Mode.Lihgt» }",
            T014::Near {
                ty: "Mode",
                name: "Lihgt",
                near: "Light",
            }
            .into(),
            "@public\nexpose function boolean work() uses Mode { return Mode == Mode.Light }",
        ),
    ]);
}

/// "It can be read only where its clause is written."
#[test]
fn a_helper_without_a_clause_takes_the_union_as_a_parameter() {
    ON_THE_SERVER.assert_mistakes(vec![(
        "function string work() { return «Viewer».name }",
        T033::ReadInAHelper {
            function: "work",
            value: "Viewer",
        }
        .into(),
        "function string work(Viewer viewer) { return viewer.name }",
    )]);
}
