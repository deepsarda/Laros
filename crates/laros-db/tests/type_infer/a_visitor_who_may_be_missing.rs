//! `uses Viewer?` (Language specification → Clauses → uses, rules 2 and 6): the name "is `null` for a visitor who
//! isn't signed in", and it's "tested like any nullable".

use laros_diagnostics::messages::T014;

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const IDENTITY: (&str, &str) = (
    "identity.server.lr",
    "\
newtype UserId(string)
newtype SessionId(string)
record SessionData { UserId userId; SessionId id }
record Viewer { UserId userId; string name }

@maxAge(30d)
session SessionData

@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId, name: \"Asha\" } }
",
);

pub(crate) const FOR_ANYONE: InProject<'_> = InProject {
    path: "greeting.server.lr",
    item: "greeting",
    before: "\
import { Viewer, UserId } from \"./identity.server\"
function string nameOf(Viewer viewer) { return viewer.name }
@public
expose function void greeting() uses Viewer? {",
    after: "}",
    beside: &[IDENTITY],
    without_a_type: &[],
};

#[test]
fn a_test_for_null_or_a_match_makes_it_a_viewer() {
    FOR_ANYONE.assert_types(&[
        (
            "boolean signedIn = Viewer != null",
            &[
                "Viewer: Viewer?",
                "null: Viewer?",
                "Viewer != null: boolean",
            ],
        ),
        (
            "if (Viewer != null) { string name = Viewer.name }",
            &[
                "Viewer: Viewer?",
                "null: Viewer?",
                "Viewer != null: boolean",
                "Viewer: Viewer",
                "Viewer.name: string",
            ],
        ),
        (
            "if (Viewer == null) { return }\nstring name = nameOf(Viewer)",
            &[
                "Viewer: Viewer?",
                "null: Viewer?",
                "Viewer == null: boolean",
                "Viewer: Viewer",
                "nameOf(Viewer): string",
            ],
        ),
        (
            "string name = match (Viewer) { null => \"guest\"; Viewer v => v.name }",
            &[
                "Viewer: Viewer?",
                "\"guest\": string",
                "v: Viewer",
                "v.name: string",
                "match (Viewer) { null => \"guest\"; Viewer v => v.name }: string",
            ],
        ),
        (
            "string name = Viewer?.name ?? \"guest\"",
            &[
                "Viewer: Viewer?",
                "Viewer?.name: string?",
                "\"guest\": string",
                "Viewer?.name ?? \"guest\": string",
            ],
        ),
        ("Viewer? who = Viewer", &["Viewer: Viewer?"]),
    ]);
}

#[test]
fn a_viewer_who_may_be_missing_is_tested_first() {
    let null_before = |name| {
        T014::NullableReceiver {
            inner: "Viewer",
            name,
        }
        .into()
    };
    let mismatch = |expected, found| -> Says { does_not_fit(found, expected).into() };
    FOR_ANYONE.assert_mistakes(vec![
        (
            "string name = «Viewer.name»",
            null_before("name"),
            "string name = Viewer?.name ?? \"guest\"",
        ),
        (
            "if (Viewer == null) { string name = «Viewer.name» }",
            null_before("name"),
            "if (Viewer != null) { string name = Viewer.name }",
        ),
        (
            "string name = nameOf(«Viewer»)",
            mismatch("Viewer", "Viewer?"),
            "if (Viewer != null) { string name = nameOf(Viewer) }",
        ),
        (
            "UserId? id = Viewer?.userId; UserId sure = «id»",
            mismatch("UserId", "UserId?"),
            "UserId? id = Viewer?.userId",
        ),
    ]);
}

/// `requires` promises that there is one, so there's nothing to test.
#[test]
fn a_viewer_who_is_required_is_never_missing() {
    let required = InProject {
        before: "\
import { Viewer } from \"./identity.server\"
expose function string greeting() requires Viewer {",
        ..FOR_ANYONE
    };
    required.assert_types(&[(
        "return Viewer.name",
        &["Viewer: Viewer", "Viewer.name: string"],
    )]);
}
