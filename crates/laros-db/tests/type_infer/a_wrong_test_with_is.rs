//! `if (shape is Circel) { return shape.radius }`: the slip has its error, and nothing else is one (Language
//! specification → Expressions → is). What the test would have said about `shape` isn't known, where it's true and where
//! it's false. As soon as the test doesn't count any more, `shape` is a `Shape` again.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T012, T014};

use crate::rows_in_a_project::assert_files;

/// Checks the lines of a function, each time with what's said at the marks.
#[track_caller]
fn assert_lines(rows: Vec<(&str, Vec<Message>)>) {
    let in_a_file = |line: &str| {
        format!(
            "\
record Circle {{ number radius }}
record Square {{ number side }}
record Dot {{ number at }}
union Shape = type Circle | type Square
union Three = type Circle | type Square | type Dot
union Order = Paid(number sum) | Open(string why)
record Post {{ Shape? shape; string title }}
function number show(Shape shape, Shape? maybe, Three three, Order order, Circle circle, Post? post) {{
{line}
return 0
}}
"
        )
    };
    let rows: Vec<_> = rows
        .into_iter()
        .map(|(line, says)| (in_a_file(line), says))
        .collect();
    let rows = rows
        .iter()
        .map(|(text, says)| ("lib/a.lr", text.as_str(), says.clone()));
    assert_files(&[], rows.collect());
}

/// Checks each line with a slip, which has only the one error, and the same line without it.
#[track_caller]
fn assert_only(says: impl Fn() -> Message, wrong: &str, right: &str, lines: &[&str]) {
    let rows = lines.iter().map(|line| {
        let marked = line.replace("TEST", &format!("«{wrong}»"));
        (marked, line.replace("TEST", right))
    });
    let rows: Vec<_> = rows.collect();
    let rows = rows
        .iter()
        .flat_map(|(marked, right)| [(marked.as_str(), vec![says()]), (right.as_str(), vec![])]);
    assert_lines(rows.collect());
}

fn near(target: &str, found: &str, near: &str) -> Message {
    T012::NotMemberNear {
        target,
        found,
        near,
    }
    .into()
}

#[test]
fn nothing_follows_from_a_wrong_test_where_it_is_true() {
    let slip = || near("Circel", "Shape", "Circle");
    assert_only(
        slip,
        "shape is Circel",
        "shape is Circle",
        &[
            "if (TEST) { return shape.radius }",
            "if (TEST && shape.radius > 1) { return shape.radius }",
            "boolean isBig = TEST && shape.radius > 1",
            "number size = if (TEST) shape.radius else 0",
            "while (TEST) { log.info(\"seen\", radius: shape.radius) }",
            "if (!(TEST)) { return 0 }\nreturn shape.radius",
            "if (order is Paid && TEST) { return shape.radius + order.sum }",
        ],
    );
    assert_only(
        slip,
        "maybe is Circel",
        "maybe is Circle",
        &["if (TEST) { return maybe.radius }"],
    );
    assert_only(
        || near("Payd", "Order", "Paid"),
        "order is Payd",
        "order is Paid",
        &["if (TEST) { return order.sum }"],
    );
}

#[test]
fn nothing_follows_from_a_wrong_test_where_it_is_false() {
    assert_only(
        || near("Circel", "Shape", "Circle"),
        "shape is Circel",
        "shape is Circle",
        &[
            "if (TEST) { return 1 } else { return shape.side }",
            "if (TEST) { return 1 }\nreturn shape.side",
            "if (order is Open) { return 0 } else if (TEST) { return 1 }\nreturn shape.side",
            "if (!(TEST)) { return shape.side }",
            "number size = if (TEST) 1 else shape.side",
            "boolean isBig = TEST || shape.side > 1",
        ],
    );
    assert_only(
        || near("Sqare", "Shape", "Square"),
        "shape is Sqare",
        "shape is Square",
        &["if (shape is Circle) { return shape.radius } else if (TEST) { return shape.side }"],
    );
    assert_only(
        || near("Payd", "Order", "Paid"),
        "order is Payd",
        "order is Paid",
        &["if (TEST) { return 1 }\nreturn order.why.length"],
    );
}

/// A type that's there, but that the value never is.
#[test]
fn nothing_follows_from_a_test_for_a_type_that_the_value_never_is() {
    assert_lines(vec![
        (
            "if («shape is Dot») { return shape.at }",
            vec![
                T012::NotMember {
                    target: "Dot",
                    found: "Shape",
                }
                .into(),
            ],
        ),
        ("if (three is Dot) { return three.at }", vec![]),
        (
            "if («circle is Square») { return circle.side }",
            vec![T012::NotTestable { found: "Circle" }.into()],
        ),
        ("if (shape is Square) { return shape.side }", vec![]),
    ]);
}

/// Of the two tests one is right, and where either may be true the value could be what the wrong one means.
#[test]
fn nothing_is_known_of_a_value_behind_a_right_test_or_a_wrong_one() {
    let not_in_open = T014::FieldNotInEachCase {
        r#type: "Order",
        name: "sum",
        none: "Open",
        value: "order",
        case: "Paid",
    };
    assert_lines(vec![
        (
            "if (shape is Circle || «shape is Circel») { return shape.radius }",
            vec![near("Circel", "Shape", "Circle")],
        ),
        (
            "if (order is Paid || «order is Opne») { return order.sum }",
            vec![near("Opne", "Order", "Open")],
        ),
        ("if (order is Paid) { return order.sum }", vec![]),
        // Behind two right ones, it's still an `Order`.
        (
            "if (order is Paid || order is Open) { return «order.sum» }",
            vec![not_in_open.into()],
        ),
    ]);
}

#[test]
fn a_value_has_its_type_again_where_a_wrong_test_does_not_count_any_more() {
    let no_last = T014::NoSuchMember {
        ty: "Shape",
        name: "last",
    };
    let slip = || near("Circel", "Shape", "Circle");
    assert_lines(vec![
        (
            "if («shape is Circel») { log.info(\"seen\") }\nShape same = shape\nreturn «shape.last»",
            vec![slip(), no_last.into()],
        ),
        (
            "if («shape is Circel») { log.info(\"seen\") }\nnumber side = if (shape is Circle) 0 else shape.side",
            vec![slip()],
        ),
        (
            "if (shape is Circle) { log.info(\"seen\") }\nShape same = shape",
            vec![],
        ),
    ]);
}

#[test]
fn a_mistake_about_another_value_keeps_its_error_behind_a_wrong_test() {
    let slip = || near("Circel", "Shape", "Circle");
    assert_lines(vec![
        (
            "if («shape is Circel») { return shape.radius + «circle.side» }",
            vec![
                slip(),
                T014::NoSuchMember {
                    ty: "Circle",
                    name: "side",
                }
                .into(),
            ],
        ),
        (
            "if (shape is Circle) { return shape.radius + circle.radius }",
            vec![],
        ),
        // `post` is there where its `shape` is something, whatever that is.
        (
            "if («post?.shape is Circel») { return post.shape.radius + post.title.length }",
            vec![slip()],
        ),
        (
            "if (post?.shape is Circle) { return post.shape.radius + post.title.length }",
            vec![],
        ),
        (
            "if («post?.shape is Circel») { return «post.title.lenth» }",
            vec![
                slip(),
                T014::Near {
                    ty: "string",
                    name: "lenth",
                    near: "length",
                }
                .into(),
            ],
        ),
        (
            "if (!(«post?.shape is Circel»)) { return «post.title».length }",
            vec![
                slip(),
                T014::NullableReceiver {
                    inner: "Post",
                    name: "title",
                }
                .into(),
            ],
        ),
    ]);
}

/// The same for the name that a pattern gives the value.
#[test]
fn nothing_follows_from_a_wrong_type_in_a_pattern() {
    assert_lines(vec![
        (
            "return match (shape) { Circle c => c.radius\nSquare s => s.side\n«Dot d» => d.nope }",
            vec![
                T012::NotMember {
                    target: "Dot",
                    found: "Shape",
                }
                .into(),
            ],
        ),
        (
            "return match (three) { Circle c => c.radius\nSquare s => s.side\nDot d => d.at }",
            vec![],
        ),
        (
            "return match (shape) { «Circel» c => c.radius\nSquare s => s.side }",
            vec![
                F034::Near {
                    name: "Circel",
                    near: "Circle",
                }
                .into(),
            ],
        ),
        (
            "return match (shape) { Circle c => c.radius\nSquare s => s.side }",
            vec![],
        ),
    ]);
}
