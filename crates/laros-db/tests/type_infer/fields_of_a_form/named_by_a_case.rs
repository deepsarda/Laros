//! `@field(email, "…") EmailTaken`: "when the save fails with that case through a form, the form puts" the message "on
//! that field's check. Anywhere else, it's the case as usual" (API reference → 11.1 Forms → Field checks). So the field
//! has to be one of the form's record, and the error is at the form: the union doesn't say which forms it's for.

use laros_diagnostics::messages::T015;

use crate::programs::{Program, Says, assert_no_row_is_wrong, wrong_errors};
use crate::rows_in_a_project::assert_files;

/// Some unions, right and wrong ones, and a function that fails with each.
const SERVER: (&str, &str) = (
    "accounts.server.lr",
    "\
record Signup { string username; string email; Pii<string> phone }
record Login { string username; string code }
record Taken { string by }

union SignupError = @field(email, \"It has an account.\") EmailTaken | @field(phone, \"Too short\") Short | Closed
union NameError = @field(username, \"It's taken.\") NameTaken | Closed
union SlipError = @field(emial, \"It has an account.\") EmailTaken | Closed
union TypeError = @field(emial, \"It has an account.\") type Taken | Closed
union FarError = Closed | @field(address, \"We don't deliver there.\") TooFar
union TwoError = @field(emial, \"a\") EmailTaken | @field(usernme, \"b\") NameTaken | @field(phone, \"c\") Short

@public
expose function Result<string, SignupError> signup(Signup s) { return Ok(s.email) }
@public
expose function Result<string, NameError> signupByName(Signup s) { return Ok(s.email) }
@public
expose function Result<string, SlipError> signupSlip(Signup s) { return Ok(s.email) }
@public
expose function Result<string, TypeError> signupType(Signup s) { return Ok(s.email) }
@public
expose function Result<string, FarError> signupFar(Signup s) { return Ok(s.email) }
@public
expose function Result<string, TwoError> signupTwo(Signup s) { return Ok(s.email) }
@public
expose function Result<string, NameError> login(Login l) { return Ok(l.code) }
@public
expose function Result<string, SignupError> loginLikeSignup(Login l) { return Ok(l.code) }

export function Result<string, SlipError> greeting(string name) { return if (name == \"\") Err(EmailTaken) else Ok(name) }
",
);

const IMPORT: &str = "\
import {
  Signup, Login, SignupError, NameError, SlipError, TypeError, FarError, TwoError,
  signup, signupByName, signupSlip, signupType, signupFar, signupTwo, login, loginLikeSignup,
} from \"~/accounts.server\"
";

fn no_field(case: &str, field: &str, record: &str, near: &str) -> Says {
    T015::NoFieldOfCase {
        case,
        field,
        record,
        near,
    }
    .into()
}

/// Checks a component that makes some forms or actions: what's said at each mark.
#[track_caller]
fn assert_says(rows: Vec<(&str, Vec<Says>)>) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (made, says) in rows {
        let source = format!("{IMPORT}component Shown() {{\n  {made}\n  <p>Hello</p>\n}}\n");
        let program = Program {
            path: "ui/shown.component.lr",
            item: "Shown",
            source: &source,
            beside: &[SERVER],
        };
        if let Some(difference) = wrong_errors(program, &says) {
            wrong.push(format!("{made}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

#[test]
fn a_form_has_an_error_for_each_case_that_names_no_field_of_its_record() {
    assert_says(vec![
        (
            "Form<Signup, string, SlipError> form = formFor(«signupSlip»)",
            vec![no_field("EmailTaken", "emial", "Signup", "email")],
        ),
        (
            "Form<Signup, string, TypeError> form = formFor(«signupType»)",
            vec![no_field("Taken", "emial", "Signup", "email")],
        ),
        // One that's like no field of the record is told the first.
        (
            "Form<Signup, string, FarError> form = formFor(«signupFar»)",
            vec![no_field("TooFar", "address", "Signup", "username")],
        ),
        (
            "Form<Signup, string, TwoError> form = formFor(««signupTwo»»)",
            vec![
                no_field("EmailTaken", "emial", "Signup", "email"),
                no_field("NameTaken", "usernme", "Signup", "username"),
            ],
        ),
        (
            "Form<Signup, string, SignupError> form = formFor(signup)",
            vec![],
        ),
    ]);
}

#[test]
fn a_union_for_two_forms_names_a_field_that_both_records_have() {
    assert_says(vec![
        (
            "Form<Signup, string, SignupError> one = formFor(signup)\n  Form<Login, string, SignupError> two = formFor(««loginLikeSignup»»)",
            vec![
                no_field("EmailTaken", "email", "Login", "username"),
                no_field("Short", "phone", "Login", "username"),
            ],
        ),
        (
            "Form<Signup, string, SlipError> one = formFor(«signupSlip»)\n  Form<Signup, string, SlipError> two = formFor(«signupSlip»)",
            vec![
                no_field("EmailTaken", "emial", "Signup", "email"),
                no_field("EmailTaken", "emial", "Signup", "email"),
            ],
        ),
        (
            "Form<Signup, string, NameError> one = formFor(signupByName)\n  Form<Login, string, NameError> two = formFor(login)",
            vec![],
        ),
    ]);
}

/// "Anywhere else, it's the case as usual."
#[test]
fn a_wrong_name_is_an_error_only_where_a_form_is_made() {
    assert_says(vec![(
        "Action<Signup, string, SlipError> sending = action(signupSlip)",
        vec![],
    )]);
    let route = "\
import { greeting } from \"~/accounts.server\"

@public
@get
function Response greet(Request req) {
  return match (greeting(\"Asha\")) {
    Ok(text) => Response(200, body: text)
    Err(EmailTaken) => Response(409, body: \"taken\")
    Err(Closed) => Response(410, body: \"closed\")
  }
}
";
    assert_files(
        &[],
        // The declarations themselves, and `greeting`, a plain function.
        vec![(SERVER.0, SERVER.1, vec![])],
    );
    assert_files(
        &[SERVER],
        vec![("routes/api/greet/route.server.lr", route, vec![])],
    );
}
