//! "A tagged member is named from its tag's value": of `{ type: "payment.done"; … } | { type: "payment.failed"; … }`, the
//! cases are `PaymentDone` and `PaymentFailed` (API reference → 7.3 → Naming a package's union members). An arm holds the
//! whole object, and in braces "the compiler writes the tag".

use laros_db::{ItemId, LarosDb, type_decl};
use laros_diagnostics::BodyPart;
use laros_diagnostics::messages::{T002, T010, T012, T014, T015, T025};
use laros_hir::ExprId;
use laros_types::{BodyTypes, TypeDeclKind, UnionMemberKind};

use crate::fields_of_a_union::fields;
use crate::into_a_union_and_back::ways;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::mismatch;

const EVENT: &str =
    "{ type: \"payment.done\"; amount: number } | { type: \"payment.failed\"; why: string }";

/// A row is a whole function `work`.
const EVENTS: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Event, StripeEvent, CheckoutPaidEvent, CheckoutExpiredEvent } from \"~/bindings/events.ts\"
import { Message, send, Means, Card, Cash, Flight, Plane, Balloon, Stamp, press } from \"~/bindings/events.ts\"
import { Tool, CustomTool, SearchTool, Sign, Block } from \"~/bindings/events.ts\"",
    after: "",
    beside: &[("bindings/events.ts", include_str!("events.ts"))],
    without_a_type: &[],
};

#[test]
fn a_case_named_from_its_tag_holds_the_whole_object() {
    let event = format!("event: {EVENT}");
    EVENTS.assert_types(&[
        (
            "function number work(Event event) { return if (event is PaymentDone) event.amount else 0 }",
            &[
                &event,
                "event is PaymentDone: boolean",
                "event: { type: \"payment.done\"; amount: number }",
                "event.amount: number",
                "0: number",
                "if (event is PaymentDone) event.amount else 0: number",
            ],
        ),
        (
            "function string work(Event event) { return match (event) { PaymentDone(done) => done.type; PaymentFailed(failed) => failed.why; Unlisted(tag, _) => tag } }",
            &[
                &event,
                "done: { type: \"payment.done\"; amount: number }",
                "done.type: \"payment.done\"",
                "failed: { type: \"payment.failed\"; why: string }",
                "failed.why: string",
                "tag: string",
                "match (event) { PaymentDone(done) => done.type; PaymentFailed(failed) => failed.why; Unlisted(tag, _) => tag }: string",
            ],
        ),
        // An object that the package's types don't list has no known shape.
        (
            "function JsValue? work(Event event) { return match (event) { PaymentDone(_) | PaymentFailed(_) => null; Unlisted(_, value) => value } }",
            &[
                &event,
                "null: JsValue?",
                "value: JsValue",
                "match (event) { PaymentDone(_) | PaymentFailed(_) => null; Unlisted(_, value) => value }: JsValue?",
            ],
        ),
    ]);
    EVENTS.assert_right(&[
        "function string work(Event? event) { return match (event) { null => \"\"
           Event.PaymentDone(_) | Event.PaymentFailed(_) => \"known\"
           Event.Unlisted(tag, _) => tag } }",
        "function boolean work(Event? event) { return event is Event.PaymentFailed }",
        // "A case's name alone takes the case, whatever it holds" (Patterns, rule 2).
        "function string work(Event event) { return match (event) { PaymentDone => \"paid\"
           Event.PaymentFailed => \"failed\"
           Unlisted => \"\" } }",
        "function string work(StripeEvent event) { return match (event) { CheckoutSessionCompleted | CheckoutExpiredEvent => \"known\"
           Unlisted(tag, _) => tag } }",
        // The object of a named type has its tag's name, and its type's as well.
        "function string work(StripeEvent event) { return if (event is CheckoutSessionExpired) event.reason else \"\" }",
        "function string work(StripeEvent event) { return if (event is CheckoutExpiredEvent) event.reason else \"\" }",
        "function number work(StripeEvent event) { return match (event) { CheckoutPaidEvent paid => paid.total
           CheckoutSessionExpired(expired) => expired.reason.length
           Unlisted(_, _) => 0 } }",
        // Where two fields tell the objects apart, the first one names them.
        "function number work(Sign sign) { return match (sign) { Circle(c) => c.r
           Square(s) => s.side
           Unlisted(_, _) => 0 } }",
        // The library has a type `Link` too.
        "function string work(Block block) { return if (block is Link) block.url else \"\" }",
        "function string work(Block block) { return match (block) { Link(link) => link.url
           Text => \"text\"
           Unlisted => \"\" } }",
    ]);
}

#[test]
fn an_object_goes_into_its_union_and_is_read_out_of_it() {
    EVENTS.assert_kept(
        BodyPart::Block,
        ways,
        &[
            (
                "function StripeEvent work(CheckoutPaidEvent event) { return «event» }",
                &["into CheckoutPaidEvent | CheckoutExpiredEvent.checkout.session.completed"],
            ),
            (
                "function number work(StripeEvent event) { return if (event is CheckoutPaidEvent) «event».total else 0 }",
                &["out of CheckoutPaidEvent | CheckoutExpiredEvent.checkout.session.completed"],
            ),
            ("function StripeEvent work(StripeEvent event) { return event }", &[]),
        ],
    );
}

/// "Its case `Unlisted` counts as having the fields that all the listed cases have" (Language specification → Types → A
/// field that every case has, rule 4).
#[test]
fn a_field_that_every_listed_object_has_is_read_without_a_test() {
    let event = "event: CheckoutPaidEvent | CheckoutExpiredEvent";
    EVENTS.assert_types(&[
        (
            "function string work(StripeEvent event) { return event.id }",
            &[event, "event.id: string"],
        ),
        // Both have the same text there.
        (
            "function string work(StripeEvent event) { return event.object }",
            &[event, "event.object: \"event\""],
        ),
        (
            "function string work(Message message) { return message.content }",
            &[
                "message: SystemMessage | UserMessage",
                "message.content: string",
            ],
        ),
    ]);
    EVENTS.assert_right(&[
        "function string work(StripeEvent event) { return if (event is CheckoutSessionCompleted) event.id else event.id }",
        // One that isn't listed has it too.
        "function string work(StripeEvent event) { return if (event is Unlisted) event.id else \"\" }",
        "record StripeHook { string id; StripeEvent event }
function StripeHook work(StripeEvent event) { return StripeHook { id: event.id, event: event } }",
    ]);
}

fn not_in(none: &str, r#type: &str, name: &str, (value, case): (&str, &str)) -> Says {
    T014::FieldNotInEachCase {
        r#type,
        name,
        none,
        value,
        case,
    }
    .into()
}

/// An object that isn't listed was read "by the same types" as the fields that all the listed ones have, so nobody knows
/// whether it has a `reason`, though no other listed one is left.
#[test]
fn an_unlisted_object_has_no_more_fields_behind_a_test_for_a_listed_one() {
    let stripe = "CheckoutPaidEvent | CheckoutExpiredEvent";
    EVENTS.assert_right(&[
        "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted) { return \"\" }\n  return event.id\n}",
        "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted) { return \"\" }\n  return match (event) { CheckoutSessionExpired(expired) => expired.reason; Unlisted(_, _) => event.id }\n}",
        // Every listed one is left, and has it.
        "function string work(StripeEvent event) {\n  if (event is Unlisted) { return \"\" }\n  return event.id\n}",
    ]);
    EVENTS.assert_mistakes(vec![
        (
            "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted) { return \"\" }\n  return «event.reason»\n}",
            not_in("Unlisted", stripe, "reason", ("event", "CheckoutSessionExpired")),
            "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted || event is Unlisted) { return \"\" }\n  return event.reason\n}",
        ),
        (
            "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted) { return \"\" }\n  return «match (event) { CheckoutSessionExpired(expired) => expired.reason }»\n}",
            T025::LeftOut {
                cases: "`Unlisted`",
                example: "Unlisted(tag, value)",
            }
            .into(),
            "function string work(StripeEvent event) {\n  if (event is Unlisted) { return \"\" }\n  return match (event) { CheckoutSessionCompleted(paid) => paid.id; CheckoutSessionExpired(expired) => expired.reason }\n}",
        ),
    ]);
}

#[test]
fn a_field_that_differs_between_the_objects_or_that_one_lacks_needs_a_test() {
    let stripe = "CheckoutPaidEvent | CheckoutExpiredEvent";
    EVENTS.assert_mistakes(vec![
        // `event.type` is another text in each.
        (
            "function string work(StripeEvent event) { return «event.type» }",
            T014::FieldOfTwoTypes {
                r#type: stripe,
                name: "type",
                first: "\"checkout.session.completed\"",
                case: "CheckoutSessionCompleted",
                second: "\"checkout.session.expired\"",
                other: "CheckoutSessionExpired",
                value: "event",
            }
            .into(),
            "function string work(StripeEvent event) { return if (event is CheckoutSessionCompleted) event.type else \"\" }",
        ),
        (
            "function number work(StripeEvent event) { return «event.total» }",
            not_in("CheckoutSessionExpired", stripe, "total", ("event", "CheckoutSessionCompleted")),
            "function number work(StripeEvent event) { return if (event is CheckoutSessionCompleted) event.total else 0 }",
        ),
        (
            "function number work(Event event) { return «event.amount» }",
            not_in("PaymentFailed", EVENT, "amount", ("event", "PaymentDone")),
            "function number work(Event event) { return if (event is PaymentDone) event.amount else 0 }",
        ),
        // No tag names these two, so their types do.
        (
            "function number work(Means means) { return «means.amount» }",
            not_in("Card", "Card | Cash", "amount", ("means", "Cash")),
            "function number work(Means means) { return if (means is Cash) means.amount else 0 }",
        ),
        (
            "function string work(StripeEvent event) { return if (event is CheckoutSessionCompleted) «event.reason» else \"\" }",
            T014::NoSuchMember {
                ty: "CheckoutPaidEvent",
                name: "reason",
            }
            .into(),
            "function string work(StripeEvent event) { return if (event is CheckoutSessionExpired) event.reason else \"\" }",
        ),
    ]);
}

/// "A `match` on a package's union names every case the package lists, and `Unlisted`. A `_` arm there is a compile error."
#[test]
fn a_match_names_each_object_and_unlisted() {
    let right =
        "function string work(Event event) { return match (event) { PaymentDone(_) => \"paid\"
           PaymentFailed(failed) => failed.why
           Unlisted(tag, _) => tag } }";
    let left_out = |cases, example| -> Says { T025::LeftOut { cases, example }.into() };
    let nearly = || -> Says {
        T012::NotMemberNear {
            target: "PaymentDon",
            found: EVENT,
            near: "PaymentDone",
        }
        .into()
    };
    EVENTS.assert_mistakes(vec![
        (
            "function string work(Event event) { return «match (event) { PaymentDone(_) => \"paid\"
           Unlisted(tag, _) => tag }» }",
            left_out("`PaymentFailed`", "PaymentFailed(value)"),
            right,
        ),
        (
            "function string work(Event event) { return «match (event) { PaymentDone(_) => \"paid\"
           PaymentFailed(failed) => failed.why }» }",
            left_out("`Unlisted`", "Unlisted(tag, value)"),
            right,
        ),
        (
            "function string work(Event event) { return match (event) { PaymentDone(_) => \"paid\"
           «_» => \"\" } }",
            T025::AlsoCatches {
                cases: "`PaymentFailed` and `Unlisted`",
                example: "PaymentFailed(value)",
            }
            .into(),
            right,
        ),
        (
            "function string work(Event event) { return match (event) { «PaymentDon(_)» => \"paid\"
           PaymentFailed(failed) => failed.why
           Unlisted(tag, _) => tag } }",
            nearly(),
            right,
        ),
        (
            "function string work(Event event) { return match (event) { PaymentDone => \"paid\"
           PaymentFailed => \"failed\"
           «PaymentDone(done)» => done.type
           Unlisted => \"\" } }",
            T025::NeverMatches {}.into(),
            "function string work(Event event) { return match (event) { PaymentDone(done) => done.type
           PaymentFailed => \"failed\"
           Unlisted => \"\" } }",
        ),
        (
            "function boolean work(Event event) { return «event is PaymentDon» }",
            nearly(),
            "function boolean work(Event event) { return event is PaymentDone }",
        ),
    ]);
}

/// The field with the tag and its text, for each case that's built.
fn written_tags(db: &LarosDb, types: &BodyTypes) -> Vec<(ExprId, String)> {
    let built = types.cases.iter().map(|(id, (union, member))| {
        let key = union.key().expect("a union of the package");
        let declared = type_decl(db, ItemId::new(db, key.clone())).expect("its declaration");
        let TypeDeclKind::Union { members, .. } = &declared.kind else {
            panic!("{key:?} is no union");
        };
        let member = &members[*member];
        let UnionMemberKind::TaggedObject { field, .. } = &member.kind else {
            panic!("{member:?} has no tag");
        };
        (*id, format!("{}: {}", field.as_str(), member.tag))
    });
    built.collect()
}

#[test]
fn a_case_in_front_of_braces_writes_the_tag() {
    EVENTS.assert_types(&[(
        "function Message work(string q) { return Message.System { content: q } }",
        &[
            "q: string",
            "Message.System { content: q }: SystemMessage | UserMessage",
        ],
    )]);
    EVENTS.assert_kept(
        BodyPart::Block,
        written_tags,
        &[(
            "function Result<void, JsError> work(string q) { return send([«Message.System { content: \"Be brief.\" }», «Message.User { content: q, name: \"Asha\" }»]) }",
            &["role: system", "role: user"],
        )],
    );
    EVENTS.assert_right(&[
        "function Message work(string q) { return Message.System { role: \"system\", content: q } }",
        "function Message work(string q) { return Message.System { content: q, metadata: { source: \"web\" } } }",
        // Without a name, the fields say which object it is.
        "function Message work(string q) { return { role: \"system\", content: q } }",
        "function Message? work(string q) { return Message.User { content: q } }",
    ]);
}

#[test]
fn the_braces_behind_a_case_have_each_required_field_and_no_other() {
    let right = "function Message work(string q) { return Message.User { content: q } }";
    let record = "UserMessage";
    EVENTS.assert_mistakes(vec![
        (
            "function Message work(string q) { return «Message.User { name: q }» }",
            T015::MissingField {
                record,
                field: "content",
            }
            .into(),
            right,
        ),
        (
            "function Message work(string q) { return Message.User { content: q, «colour»: q } }",
            T015::UnknownField {
                record,
                field: "colour",
                fields: "`role`, `content` and `name`",
            }
            .into(),
            right,
        ),
        (
            "function Message work(string q) { return Message.User { «contnt»: q } }",
            T015::NearField {
                record,
                field: "contnt",
                near: "content",
            }
            .into(),
            right,
        ),
        (
            "function Message work(string q) { return Message.User { content: «3» } }",
            mismatch("number", "string"),
            right,
        ),
        // It's no value without its fields.
        (
            "function Message work(string q) { return «Message.User» }",
            T010::RecordForAValue { name: "User" }.into(),
            right,
        ),
    ]);
}

/// Its name is found through the `null` that the union ends in, and beside a type of yours with the case's name.
#[test]
fn a_case_in_front_of_braces_may_be_of_a_union_with_null() {
    let right = "function Result<void, JsError> work() { return press(Stamp.Round { size: 1 }) }";
    let beside_a_round = InProject {
        before: "import { Stamp, press } from \"~/bindings/events.ts\"\nrecord Round { number size }",
        ..EVENTS
    };
    EVENTS.assert_right(&[
        "function Result<void, JsError> work() { return press(Round { size: 1 }) }",
        "function Result<void, JsError> work() { return press(null) }",
        "function Stamp work() { return Stamp.Flat { side: 2 } }",
    ]);
    beside_a_round.assert_right(&[right]);
    EVENTS.assert_mistakes(vec![(
        "function Result<void, JsError> work() { return press(«Stamp.Roun» { size: 1 }) }",
        T002::NothingInIt {
            name: "Roun",
            of: "Stamp",
        }
        .into(),
        right,
    )]);
}

/// Where one of them has no tag or may leave it out, or two tags give one name, the objects are types and nothing more.
/// Such a union has no `Unlisted` either.
#[test]
fn objects_that_no_tag_names_are_matched_by_their_types() {
    EVENTS.assert_right(&[
        "function number work(Means means) { return match (means) { Card card => card.digits.length
           Cash cash => cash.amount } }",
        "function number work(Means means) { return if (means is Card) means.digits.length else means.amount }",
        "function string work(Means means) { return match (means) { Card => \"card\"
           Means.Cash => \"cash\" } }",
        "function number work(Flight flight) { return match (flight) { Plane plane => plane.seats
           Balloon balloon => balloon.height } }",
        "function string work(Tool tool) { return match (tool) { CustomTool custom => custom.name
           SearchTool search => search.url } }",
    ]);
    EVENTS.assert_mistakes(vec![
        (
            "function boolean work(Means means) { return «means is Credit» }",
            T012::NotMember {
                target: "Credit",
                found: "Card | Cash",
            }
            .into(),
            "function boolean work(Means means) { return means is Card }",
        ),
        (
            "function boolean work(Flight flight) { return «flight is ByAir» }",
            T012::NotMember {
                target: "ByAir",
                found: "Plane | Balloon",
            }
            .into(),
            "function boolean work(Flight flight) { return flight is Plane }",
        ),
    ]);
}

/// "An arm narrows the matched value as `is` does" (Language specification → Patterns → Pattern forms, rule 11).
#[test]
fn an_arm_for_a_tagged_object_narrows_the_matched_value() {
    EVENTS.assert_types_both_ways(&[
        (
            [
                "function void work(Event event) { match (event) { PaymentDone => { § }; PaymentFailed | Unlisted => {} } }",
                "function void work(Event event) { if (event is PaymentDone) { § } }",
            ],
            "number amount = event.amount",
            &[
                "event: { type: \"payment.done\"; amount: number }",
                "event.amount: number",
            ],
        ),
        (
            [
                "function void work(StripeEvent event) { match (event) { CheckoutSessionCompleted | CheckoutSessionExpired => { § }; Unlisted => {} } }",
                "function void work(StripeEvent event) { if (event is CheckoutSessionCompleted || event is CheckoutSessionExpired) { § } }",
            ],
            "string id = event.id",
            &[
                "event: CheckoutPaidEvent | CheckoutExpiredEvent",
                "event.id: string",
            ],
        ),
        // The last one that's left.
        (
            [
                "function void work(Event event) {\n  match (event) { PaymentDone | Unlisted => { return }; PaymentFailed(failed) => {} }\n  §\n}",
                "function void work(Event event) {\n  if (event is PaymentDone || event is Unlisted) { return }\n  §\n}",
            ],
            "string why = event.why",
            &[
                "event: { type: \"payment.failed\"; why: string }",
                "event.why: string",
            ],
        ),
    ]);
}

/// The code that's made from a read needs to know where the field stands: each of a package's objects has it itself, also
/// where a test has ruled some of them out.
#[test]
fn a_read_behind_a_test_is_kept_with_the_place_of_the_field() {
    let of_the_object = "id of every CheckoutPaidEvent | CheckoutExpiredEvent, in its value";
    EVENTS.assert_kept(
        BodyPart::Block,
        fields,
        &[
            (
                "function string work(StripeEvent event) { return «event.id» }",
                &[of_the_object],
            ),
            (
                "function string work(StripeEvent event) {\n  if (event is CheckoutSessionCompleted) { return \"\" }\n  return «event.id»\n}",
                &[of_the_object],
            ),
            (
                "function string work(StripeEvent event) {\n  if (event is Unlisted) { return \"\" }\n  return «event.id»\n}",
                &[of_the_object],
            ),
            (
                "function string work(StripeEvent event) { return if (event is Unlisted) «event.id» else \"\" }",
                &[of_the_object],
            ),
        ],
    );
}
