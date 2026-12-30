//! An `<option>`, a radio button and a checkbox stand for a typed value, which fits what they're bound to.

use laros_diagnostics::messages::{T010, T023, T026};

use crate::programs::{Around, Says, assert_rows_alone};

use super::{mismatch, not_a_text, red_in_quotes};

const WITH_STATE: Around = Around {
    path: "ui/pick.component.lr",
    item: "Pick",
    before: "\
newtype UserId(string)
union Color = Red | Green | Blue
union Size = Small | Large
record User { UserId id; string name }
component Pick(List<User> users, User user, boolean shown) {
  mut Color color = Red
  mut Color? maybe = null
  mut Set<Color> colors = Set()
  mut User? chosen = null
  mut UserId? owner = null
  mut number amount = 1
  mut string text = \"\"
",
    after: "\n}\n",
};

/// `value="Red"`, HTML's own way, where the choice is an `expected`.
fn quoted_for(tag: &str, expected: &str) -> Vec<Says> {
    vec![
        T023::PropIsNoText {
            component: tag,
            prop: "value",
            expected,
        }
        .into(),
    ]
}

#[test]
fn an_option_has_a_value_of_the_type_that_its_select_is_bound_to() {
    assert_rows_alone(
        WITH_STATE,
        &[
            (
                "<select field=@{color}><option value=@{Red}>a</option><option value=@{Color.Green}>b</option></select>",
                &[
                    "color: Color",
                    "Red: Color",
                    "Color: no type",
                    "Color.Green: Color",
                ],
            ),
            // `null` while none is chosen.
            (
                "<select field=@{maybe}><option value=@{Red}>a</option></select>",
                &["maybe: Color?", "Red: Color"],
            ),
            // An empty text chooses none again.
            (
                "<select field=@{maybe}><option value=\"\">None</option><option value=@{Red}>a</option></select>",
                &["maybe: Color?", "Red: Color"],
            ),
            (
                "<select multiple field=@{colors}><option value=@{Red}>a</option></select>",
                &["colors: Set<Color>", "Red: Color"],
            ),
            (
                "<select field=@{color}><optgroup label=\"a\"><option value=@{Red}>a</option></optgroup></select>",
                &["color: Color", "Red: Color"],
            ),
            (
                "<select field=@{color}>@if (shown) { <option value=@{Red}>a</option> }</select>",
                &["color: Color", "shown: boolean", "Red: Color"],
            ),
            (
                "<select field=@{owner}>@for (User u of users; key u.id) { <option value=@{u.id}>@{u.name}</option> }</select>",
                &[
                    "owner: UserId?",
                    "users: List<User>",
                    "u: User",
                    "u.id: UserId",
                    "u: User",
                    "u.id: UserId",
                    "u: User",
                    "u.name: string",
                ],
            ),
            (
                "<select field=@{amount}><option value=@{10}>10</option></select>",
                &["amount: number", "10: number"],
            ),
            (
                "<select field=@{text}><option value=\"tea\">Tea</option></select>",
                &["text: string"],
            ),
            // Without a `value`, it stands for its text.
            (
                "<select field=@{text}><option>Tea</option></select>",
                &["text: string"],
            ),
        ],
        vec![
            (
                "<select field=@{color}><option value=@{«\"Red\"»}>a</option></select>",
                red_in_quotes(),
            ),
            (
                "<select field=@{color}><option «value»=\"Red\">a</option></select>",
                quoted_for("option", "Color"),
            ),
            (
                "<select field=@{amount}><option «value»=\"10\">10</option></select>",
                quoted_for("option", "number"),
            ),
            (
                "<select field=@{color}><«option»>Red</option></select>",
                mismatch("Color", "string"),
            ),
            // Some frameworks keep the whole object there, and a choice is written as text.
            (
                "<select field=@{chosen}><option value=@{«user»}>a</option></select>",
                not_a_text("value", "User"),
            ),
            // One color is always chosen.
            (
                "<select field=@{color}><option «value»=\"\">None</option></select>",
                vec![T026::NothingChosen { expected: "Color" }.into()],
            ),
            (
                "<select field=@{color}><option value=@{«user.id»}>a</option></select>",
                mismatch("Color", "UserId"),
            ),
            (
                "<select field=@{color}><option value=@{«Size.Small»}>a</option></select>",
                vec![Says::Sentence(
                    T010::UnionForUnion {
                        found: "Size",
                        expected: "Color",
                        value: "Size.Small",
                    }
                    .into(),
                )],
            ),
            (
                "<select multiple field=@{colors}><option value=@{«1»}>a</option></select>",
                mismatch("Color", "number"),
            ),
        ],
    );
}

#[test]
fn radio_buttons_with_one_target_choose_one_value() {
    assert_rows_alone(
        WITH_STATE,
        &[
            (
                "<label>a <input type=\"radio\" field=@{color} value=@{Red} /></label>",
                &["color: Color", "Red: Color"],
            ),
            // The attributes come in any order.
            (
                "<label>a <input value=@{Red} field=@{maybe} type=\"radio\" /></label>",
                &["Red: Color", "maybe: Color?"],
            ),
            (
                "<label>a <input type=\"radio\" field=@{owner} value=@{user.id} /></label>",
                &["owner: UserId?", "user: User", "user.id: UserId"],
            ),
        ],
        vec![
            (
                "<input type=\"radio\" field=@{color} value=@{«\"Red\"»} />",
                red_in_quotes(),
            ),
            (
                "<input type=\"radio\" field=@{color} «value»=\"Red\" />",
                quoted_for("input", "Color"),
            ),
        ],
    );
}

#[test]
fn checkboxes_with_a_value_collect_a_set() {
    assert_rows_alone(
        WITH_STATE,
        &[(
            "<label>a <input type=\"checkbox\" field=@{colors} value=@{Red} /></label>",
            &["colors: Set<Color>", "Red: Color"],
        )],
        vec![
            (
                "<input type=\"checkbox\" field=@{colors} value=@{«\"Red\"»} />",
                red_in_quotes(),
            ),
            (
                "<input type=\"checkbox\" field=@{colors} «value»=\"Red\" />",
                quoted_for("input", "Color"),
            ),
        ],
    );
}

#[test]
fn without_a_target_a_choice_is_read_by_itself() {
    assert_rows_alone(
        WITH_STATE,
        &[
            (
                "<select aria-label=\"a\"><option value=@{Color.Red} selected=@{shown}>a</option></select>",
                &["Color: no type", "Color.Red: Color", "shown: boolean"],
            ),
            (
                "<select aria-label=\"a\"><option value=\"tea\">a</option></select>",
                &[],
            ),
        ],
        vec![
            (
                "<select><option value=@{«Red»}>a</option></select>",
                vec![T010::UnreadableBareCase { case: "Red" }.into()],
            ),
            // A record can't be written as text.
            (
                "<select><option value=@{«user»}>a</option></select>",
                not_a_text("value", "User"),
            ),
        ],
    );
}
