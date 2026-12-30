//! `field=` binds each control to the type that people enter in it: the table of API reference → 14.4.

use laros_diagnostics::messages::T027;

use crate::programs::{
    Around, Program, Says, assert_no_row_is_wrong, assert_rows_alone, types_of_all_expressions,
    wrong_errors,
};

use super::red_in_quotes;

fn other_type(control: &str, expected: &str, found: &str) -> Vec<Says> {
    vec![
        T027::OtherType {
            control,
            expected,
            found,
        }
        .into(),
    ]
}

const WITH_STATE: Around = Around {
    path: "ui/edit.component.lr",
    item: "Edit",
    before: "\
union Color = Red | Green
component Edit(boolean shown) {
  mut string title = \"\"
  mut string? nick = null
  url mut string query = \"\"
  local mut string draft = \"\"
  mut boolean done = false
  mut boolean? sure = null
  mut number? age = null
  mut number size = 1
  mut PlainDate? day = null
  mut PlainDate start = \"2026-10-03\"
  mut PlainTime? hour = null
  mut PlainDateTime? meeting = null
  mut Instant? sent = null
  mut Color color = Red
  mut Set<Color> colors = Set()
  mut List<Color> list = []
  mut Upload? photo = null
  mut List<Upload> photos = []
  mut List<string> tags = []
  <label>a ",
    after: "</label>\n}\n",
};

#[test]
fn a_box_for_text_is_bound_to_a_string() {
    let boxes = [
        "<input field=@{title} />",
        "<input type=\"text\" field=@{title} />",
        "<input type=\"search\" field=@{title} />",
        "<input type=\"email\" field=@{title} />",
        "<input type=\"url\" field=@{title} />",
        "<input type=\"tel\" field=@{title} />",
        "<textarea field=@{title} />",
    ];
    let title: &[&str] = &["title: string"];
    let mut right = boxes.map(|it| (it, title)).to_vec();
    right.push((
        "<input type=\"search\" field=@{query} />",
        &["query: string"],
    ));
    right.push(("<textarea field=@{draft} />", &["draft: string"]));
    assert_rows_alone(
        WITH_STATE,
        &right,
        vec![
            // Without a `type`, it's a box for text.
            (
                "<input field=@{«size»} />",
                other_type("<input>", "string", "number"),
            ),
            (
                "<input field=@{«done»} />",
                other_type("<input>", "string", "boolean"),
            ),
            // An empty box holds an empty text, and never `null`.
            (
                "<input field=@{«nick»} />",
                other_type("<input>", "string", "string?"),
            ),
            (
                "<input type=\"email\" field=@{«nick»} />",
                other_type("<input type=\"email\">", "string", "string?"),
            ),
            (
                "<textarea field=@{«tags»} />",
                other_type("<textarea>", "string", "List<string>"),
            ),
        ],
    );
}

#[test]
fn a_box_for_a_number_a_date_or_a_time_is_bound_to_one_that_may_be_null() {
    assert_rows_alone(
        WITH_STATE,
        &[
            ("<input type=\"number\" field=@{age} />", &["age: number?"]),
            ("<input type=\"date\" field=@{day} />", &["day: PlainDate?"]),
            (
                "<input type=\"time\" field=@{hour} />",
                &["hour: PlainTime?"],
            ),
            (
                "<input type=\"datetime-local\" field=@{meeting} />",
                &["meeting: PlainDateTime?"],
            ),
        ],
        vec![
            // `null` while what's typed isn't a number, or no day is picked.
            (
                "<input type=\"number\" field=@{«size»} />",
                other_type("<input type=\"number\">", "number?", "number"),
            ),
            (
                "<input type=\"date\" field=@{«start»} />",
                other_type("<input type=\"date\">", "PlainDate?", "PlainDate"),
            ),
            // In JavaScript, each of them gives a text.
            (
                "<input type=\"number\" field=@{«title»} />",
                other_type("<input type=\"number\">", "number?", "string"),
            ),
            (
                "<input type=\"date\" field=@{«title»} />",
                other_type("<input type=\"date\">", "PlainDate?", "string"),
            ),
            (
                "<input type=\"time\" field=@{«day»} />",
                other_type("<input type=\"time\">", "PlainTime?", "PlainDate?"),
            ),
            (
                "<input type=\"datetime-local\" field=@{«sent»} />",
                other_type(
                    "<input type=\"datetime-local\">",
                    "PlainDateTime?",
                    "Instant?",
                ),
            ),
        ],
    );
}

#[test]
fn a_checkbox_a_slider_a_color_and_a_file_have_a_type_each() {
    assert_rows_alone(
        WITH_STATE,
        &[
            (
                "<input type=\"checkbox\" field=@{done} />",
                &["done: boolean"],
            ),
            // A slider always stands somewhere.
            ("<input type=\"range\" field=@{size} />", &["size: number"]),
            (
                "<input type=\"color\" field=@{title} />",
                &["title: string"],
            ),
            (
                "<input type=\"file\" field=@{photo} />",
                &["photo: Upload?"],
            ),
            (
                "<input type=\"file\" multiple field=@{photos} />",
                &["photos: List<Upload>"],
            ),
        ],
        vec![
            (
                "<input type=\"checkbox\" field=@{«sure»} />",
                other_type("<input type=\"checkbox\">", "boolean", "boolean?"),
            ),
            (
                "<input type=\"checkbox\" field=@{«title»} />",
                other_type("<input type=\"checkbox\">", "boolean", "string"),
            ),
            (
                "<input type=\"range\" field=@{«age»} />",
                other_type("<input type=\"range\">", "number", "number?"),
            ),
            (
                "<input type=\"color\" field=@{«color»} />",
                other_type("<input type=\"color\">", "string", "Color"),
            ),
            (
                "<input type=\"file\" field=@{«photos»} />",
                other_type("<input type=\"file\">", "Upload?", "List<Upload>"),
            ),
            (
                "<input type=\"file\" multiple field=@{«photo»} />",
                other_type("<input type=\"file\" multiple>", "List<Upload>", "Upload?"),
            ),
            (
                "<input type=\"file\" field=@{«title»} />",
                other_type("<input type=\"file\">", "Upload?", "string"),
            ),
        ],
    );
}

/// Each is one mistake, and nothing is said about the values of the choices.
#[test]
fn choices_are_bound_to_one_value_and_with_multiple_or_several_boxes_to_a_set() {
    assert_rows_alone(
        WITH_STATE,
        &[
            (
                "<select field=@{color}><option value=@{Red}>a</option></select>",
                &["color: Color", "Red: Color"],
            ),
            (
                "<select multiple field=@{colors}><option value=@{Red}>a</option></select>",
                &["colors: Set<Color>", "Red: Color"],
            ),
            (
                "<input type=\"checkbox\" field=@{colors} value=@{Red} />",
                &["colors: Set<Color>", "Red: Color"],
            ),
        ],
        vec![
            (
                "<select field=@{«colors»}><option value=@{Red}>a</option></select>",
                other_type("<select>", "Color", "Set<Color>"),
            ),
            (
                "<select multiple field=@{«color»}><option value=@{Red}>a</option></select>",
                other_type("<select multiple>", "Set<Color>", "Color"),
            ),
            (
                "<input type=\"checkbox\" field=@{«colors»} />",
                other_type("<input type=\"checkbox\">", "boolean", "Set<Color>"),
            ),
            // A set has each of them once, as the boxes do.
            (
                "<input type=\"checkbox\" field=@{«list»} value=@{Red} />",
                other_type("<input type=\"checkbox\">", "Set<Color>", "List<Color>"),
            ),
            // One box is on or off, and in HTML it often has a value too.
            (
                "<input type=\"checkbox\" field=@{«done»} value=\"yes\" />",
                other_type("<input type=\"checkbox\">", "Set<string>", "boolean"),
            ),
        ],
    );
}

#[test]
fn field_goes_on_a_control() {
    assert_rows_alone(
        WITH_STATE,
        &[],
        vec![(
            "<b «field»=@{title}>a</b>",
            vec![T027::NotAControl { tag: "b" }.into()],
        )],
    );
}

/// A component with a control for one field of a form, as the guide's `TextField` is.
fn control_for(field: &str, control: &str) -> String {
    format!(
        "union Color = Red | Green\ncomponent Edit(Field<{field}> f, boolean shown) {{\n  <label>a {control}</label>\n}}\n"
    )
}

fn edit(source: &str) -> Program<'_> {
    Program {
        path: "ui/edit.component.lr",
        item: "Edit",
        source,
        beside: &[],
    }
}

/// Rows of a field's type and a control for it: right ones, and wrong ones with all their errors.
fn assert_fields_of_a_form(right: &[(&str, &str)], alike: Vec<(&str, &str, Vec<Says>)>) {
    let rows = right.len() + alike.len();
    let mut wrong = Vec::new();
    for (field, control) in right {
        match types_of_all_expressions(edit(&control_for(field, control))) {
            Ok(types) if types.contains(&format!("f: Field<{field}>")) => {}
            Ok(types) => wrong.push(format!(
                "Field<{field}> and {control}\n  has the types {types:#?}"
            )),
            Err(errors) => wrong.push(format!(
                "Field<{field}> and {control}\n  is right, and has:\n{errors}"
            )),
        }
    }
    for (field, control, says) in alike {
        if let Some(difference) = wrong_errors(edit(&control_for(field, control)), &says) {
            wrong.push(format!("Field<{field}> and {control}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(rows, &wrong);
}

/// A field of a form keeps what's typed until it can be read, so its type has no `null` for that.
#[test]
fn a_field_of_a_form_is_bound_by_the_type_of_the_field() {
    assert_fields_of_a_form(
        &[
            ("string", "<input field=@{f} />"),
            ("Pii<string>", "<input type=\"email\" field=@{f} />"),
            ("string", "<textarea field=@{f} />"),
            ("number", "<input type=\"number\" field=@{f} />"),
            ("PlainDate", "<input type=\"date\" field=@{f} />"),
            ("boolean", "<input type=\"checkbox\" field=@{f} />"),
            ("Upload", "<input type=\"file\" field=@{f} />"),
            (
                "Color",
                "<select field=@{f}><option value=@{Red}>a</option></select>",
            ),
            ("Color", "<input type=\"radio\" field=@{f} value=@{Red} />"),
            (
                "Set<Color>",
                "<input type=\"checkbox\" field=@{f} value=@{Red} />",
            ),
        ],
        vec![
            (
                "number",
                "<input field=@{«f»} />",
                other_type("<input>", "string", "number"),
            ),
            (
                "string",
                "<input type=\"number\" field=@{«f»} />",
                other_type("<input type=\"number\">", "number", "string"),
            ),
            (
                "boolean",
                "<input field=@{«f»} />",
                other_type("<input>", "string", "boolean"),
            ),
            (
                "Color",
                "<select field=@{f}><option value=@{«\"Red\"»}>a</option></select>",
                red_in_quotes(),
            ),
        ],
    );
}

/// A text is saved as it's typed, and every other box shows what's in it.
#[test]
fn a_password_and_a_box_for_passwords_belong_together() {
    let in_the_open = || -> Vec<Says> { vec![T027::PasswordInTheOpen {}.into()] };
    assert_fields_of_a_form(
        &[
            ("Password", "<input type=\"password\" field=@{f} />"),
            // With a button that shows it.
            (
                "Password",
                "<input type=@{if (shown) \"text\" else \"password\"} field=@{f} />",
            ),
            (
                "Password",
                "<input type=@{if (shown) { \"text\" } else { \"password\" }} field=@{f} />",
            ),
            (
                "Password",
                "<input type=@{match (shown) { true => { \"text\" }; false => { \"password\" } }} field=@{f} />",
            ),
            // People have to see the digits that they copy.
            (
                "Password",
                "<input autocomplete=\"one-time-code\" inputmode=\"numeric\" field=@{f} />",
            ),
        ],
        vec![
            ("Password", "<input field=@{«f»} />", in_the_open()),
            (
                "Password",
                "<input type=\"text\" field=@{«f»} />",
                in_the_open(),
            ),
            (
                "string",
                "<input type=\"password\" field=@{«f»} />",
                other_type("<input type=\"password\">", "Password", "string"),
            ),
            (
                "string",
                "<input type=@{if (shown) \"text\" else \"password\"} field=@{«f»} />",
                other_type("<input type=\"password\">", "Password", "string"),
            ),
            (
                "string",
                "<input type=@{if (shown) { \"text\" } else { \"password\" }} field=@{«f»} />",
                other_type("<input type=\"password\">", "Password", "string"),
            ),
            (
                "string",
                "<input type=@{match (shown) { true => { \"text\" }; false => { \"password\" } }} field=@{«f»} />",
                other_type("<input type=\"password\">", "Password", "string"),
            ),
            (
                "string",
                "<input autocomplete=\"one-time-code\" field=@{«f»} />",
                other_type(
                    "<input autocomplete=\"one-time-code\">",
                    "Password",
                    "string",
                ),
            ),
        ],
    );
    assert_rows_alone(
        WITH_STATE,
        &[],
        vec![(
            "<input type=\"password\" field=@{«title»} />",
            other_type("<input type=\"password\">", "Password", "string"),
        )],
    );
}
