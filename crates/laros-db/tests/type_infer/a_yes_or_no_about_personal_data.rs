//! "A yes or no that's worked out has no label", and "a yes or no that's stored keeps its label" (Language specification
//! → Types → Labels, rule 6). A comparison and an `is` are in `what_a_test_of_personal_data_gives`.

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row stands in a function of server code, which may give markup to `html.render`.
const IN_SHOW: InProject<'static> = InProject {
    path: "lib/patients.server.lr",
    item: "show",
    before: "\
import { Mail } from \"~/ui/mail.component\"
record Patient { string name; Pii<string> email; Pii<boolean> smokes; boolean isNew; number age }
impl Patient {
  function boolean isOld() { return self.age > 80 }
  function string label() { return \"@{self.name}!\" }
}
union Check = Done(boolean passed) | Open
newtype Consent(boolean)
function void show(Patient patient, Patient other, List<Patient> patients, Pii<Patient> hidden, Pii<List<boolean>> flags, Pii<Consent> consent, Pii<Check> check, Pii<Result<boolean, string>> answer, Pii<number> salary, boolean isOpen) {",
    after: "}\n",
    beside: &[(
        "ui/mail.component.lr",
        "component Mail(Pii<boolean> same) { <p>@{if (same) \"yes\" else \"no\"}</p> }\n",
    )],
    without_a_type: &[],
};

/// A label comes off only with `reveal`.
fn labeled(inner: &'static str) -> Says {
    T010::LabelNeedsReveal { inner }.into()
}

/// That goes for "every property or function that answers with a `boolean`, like `user.email.isEmpty`".
#[test]
fn what_a_function_or_a_property_answers_has_no_label() {
    IN_SHOW.assert_types(&[
        (
            "boolean a = patient.email.isEmpty",
            &[
                "patient: Patient",
                "patient.email: Pii<string>",
                "patient.email.isEmpty: boolean",
            ],
        ),
        // A method of the app's own.
        (
            "boolean a = hidden.isOld()",
            &["hidden: Pii<Patient>", "hidden.isOld(): boolean"],
        ),
        (
            "boolean a = math.isWhole(salary)",
            &[
                "math: no type",
                "salary: Pii<number>",
                "math.isWhole(salary): boolean",
            ],
        ),
    ]);
    // Any other answer has it.
    IN_SHOW.assert_mistakes(vec![
        (
            "number a = «patient.email.length»",
            labeled("number"),
            "Pii<number> a = patient.email.length",
        ),
        (
            "string a = «hidden.label()»",
            labeled("string"),
            "Pii<string> a = hidden.label()",
        ),
        (
            "number a = «math.round(salary)»",
            labeled("number"),
            "Pii<number> a = math.round(salary)",
        ),
    ]);
}

#[test]
fn a_function_that_answers_yes_or_no_is_held_as_one() {
    IN_SHOW.assert_right(&["(string) => boolean ends = patient.email.endsWith"]);
}

#[test]
fn a_stored_yes_or_no_keeps_its_label() {
    let maybe_labeled = T010::LabelBehindNull { inner: "boolean" }.into();
    IN_SHOW.assert_mistakes(vec![
        (
            "boolean a = «patient.smokes»",
            labeled("boolean"),
            "Pii<boolean> a = patient.smokes",
        ),
        // It's stored in a record, a list, a newtype, a case or a result that has the label as a whole.
        (
            "boolean a = «hidden.isNew»",
            labeled("boolean"),
            "boolean a = patient.isNew",
        ),
        (
            "boolean? a = «flags.first»",
            maybe_labeled,
            "Pii<boolean>? a = flags.first",
        ),
        (
            "boolean a = «consent.value»",
            labeled("boolean"),
            "Pii<boolean> a = consent.value",
        ),
        (
            "if (check is Done) { boolean a = «check.passed» }",
            labeled("boolean"),
            "if (check is Done) { Pii<boolean> a = check.passed }",
        ),
        (
            "boolean a = «answer.orBug(\"no answer\")»",
            labeled("boolean"),
            "Pii<boolean> a = answer.orBug(\"no answer\")",
        ),
    ]);
}

/// "An `if`, `@if`, `while` or `match` may branch on it", and what's worked out from it is plain again.
#[test]
fn a_stored_yes_or_no_may_be_asked() {
    IN_SHOW.assert_types(&[
        (
            "string a = if (patient.smokes) \"yes\" else \"no\"",
            &[
                "patient: Patient",
                "patient.smokes: Pii<boolean>",
                "\"yes\": string",
                "\"no\": string",
                "if (patient.smokes) \"yes\" else \"no\": string",
            ],
        ),
        (
            "boolean a = !patient.smokes && isOpen",
            &[
                "patient: Patient",
                "patient.smokes: Pii<boolean>",
                "!patient.smokes: boolean",
                "isOpen: boolean",
                "!patient.smokes && isOpen: boolean",
            ],
        ),
        (
            "boolean a = patient.smokes == other.smokes",
            &[
                "patient: Patient",
                "patient.smokes: Pii<boolean>",
                "other: Patient",
                "other.smokes: Pii<boolean>",
                "patient.smokes == other.smokes: boolean",
            ],
        ),
    ]);
    IN_SHOW.assert_right(&[
        "while (patient.smokes) { return }",
        "string a = match (patient.smokes) {\n  true => \"yes\"\n  false => \"no\"\n}",
        "List<Patient> a = patients.filter((Patient p) => p.smokes)",
    ]);
}

/// "A label follows text built from the value" (rule 2), and what's worked out has none to follow.
#[test]
fn a_text_built_from_a_yes_or_no_has_the_label_of_a_stored_one() {
    IN_SHOW.assert_mistakes(vec![
        (
            "string a = «json.stringify(patient.smokes)»",
            labeled("string"),
            "string a = json.stringify(patient.email == other.email)",
        ),
        (
            "string a = «html.render(<Mail same=@{patient.smokes} />)»",
            labeled("string"),
            "string a = html.render(<Mail same=@{patient.email == other.email} />)",
        ),
    ]);
}
