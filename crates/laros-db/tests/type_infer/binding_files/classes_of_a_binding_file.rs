//! "A class is read by what other code can use: its public fields, methods and getters, its constructor, and the class
//! that it extends" (Compiler → 11. Type checking → At a package's and a binding file's boundary). What a class of a
//! package has in Laros, one of a binding file has too (API reference → 7.3 → Making a class instance, and handles).

use laros_diagnostics::messages::{T014, T015, T019};

use crate::programs::{Says, does_not_fit};

use super::REFUSALS;

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

pub(super) fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

/// "A getter is a field", and so is what the constructor declares. A field that holds a function is called as a method.
#[test]
fn an_object_has_the_fields_the_getters_and_the_methods_of_its_class() {
    REFUSALS.assert_types(&[
        (
            "function string show(SlugTaken taken) { return \"@{taken.slug} @{taken.note ?? taken.upper}\" }",
            &[
                "taken: SlugTaken",
                "taken.slug: string",
                "taken: SlugTaken",
                "taken.note: string?",
                "taken: SlugTaken",
                "taken.upper: string",
                "taken.note ?? taken.upper: string",
                "\"@{taken.slug} @{taken.note ?? taken.upper}\": string",
            ],
        ),
        (
            "function Result<List<string>, JsError> show(SlugTaken taken) { return taken.free() }",
            &[
                "taken: SlugTaken",
                "taken.free(): Result<List<string>, JsError>",
            ],
        ),
        (
            "function Result<string, JsError> show(SlugTaken taken) { return taken.retry(3) }",
            &[
                "taken: SlugTaken",
                "3: number",
                "taken.retry(3): Result<string, JsError>",
            ],
        ),
        // Its doc comment says `@nothrow`.
        (
            "function number show(SlugTaken taken) { return taken.size() }",
            &["taken: SlugTaken", "taken.size(): number"],
        ),
        // And so do those of functions that stand in a field.
        (
            "function string show(Timer timer) { return \"@{timer.label()}: @{timer.read()}\" }",
            &[
                "timer: Timer",
                "timer.label(): string",
                "timer: Timer",
                "timer.read(): number",
                "\"@{timer.label()}: @{timer.read()}\": string",
            ],
        ),
        (
            "function boolean show(Timer timer) { return timer.isDone() }",
            &["timer: Timer", "timer.isDone(): boolean"],
        ),
        (
            "function Result<number, JsError> show(Timer timer) { return timer.stop() }",
            &["timer: Timer", "timer.stop(): Result<number, JsError>"],
        ),
        // `part` has two forms, and its code is none of them.
        (
            "function Result<number, JsError> show(SlugTaken taken) { return taken.part(2) }",
            &[
                "taken: SlugTaken",
                "2: number",
                "taken.part(2): Result<number, JsError>",
            ],
        ),
        (
            "function number show(Square square) { return square.side }",
            &["square: Square", "square.side: number"],
        ),
        (
            "function Result<number, JsError> show(Cart cart) { return cart.join(cart).total() }",
            &[
                "cart: Cart",
                "cart: Cart",
                "cart.join(cart): Cart",
                "cart.join(cart).total(): Result<number, JsError>",
            ],
        ),
    ]);
}

#[test]
fn a_name_that_the_class_does_not_have_is_an_error() {
    REFUSALS.assert_mistakes(vec![
        (
            "function string show(SlugTaken taken) { return «taken.reason» }",
            no_member("SlugTaken", "reason"),
            "function string show(SlugTaken taken) { return taken.slug }",
        ),
        (
            "function string show(SlugTaken taken) { return «taken.slgu» }",
            T014::Near {
                ty: "SlugTaken",
                name: "slgu",
                near: "slug",
            }
            .into(),
            "function string show(SlugTaken taken) { return taken.slug }",
        ),
        // "What's `private`, `protected` or a `#name` isn't there for Laros."
        (
            "function string show(SlugTaken taken) { return «taken.cache» }",
            no_member("SlugTaken", "cache"),
            "function string show(SlugTaken taken) { return taken.upper }",
        ),
        (
            "function number show(SlugTaken taken) { return «taken.level» }",
            no_member("SlugTaken", "level"),
            "function number show(SlugTaken taken) { return taken.size() }",
        ),
        (
            "function number show(SlugTaken taken) { return «taken.tries» }",
            no_member("SlugTaken", "tries"),
            "function number show(SlugTaken taken) { return taken.size() }",
        ),
        // What's on the class isn't on its objects.
        (
            "function number show(SlugTaken taken) { return «taken.seen» }",
            no_member("SlugTaken", "seen"),
            "function number show() { return SlugTaken.seen }",
        ),
        (
            "function number show(Cart cart) { return «cart.amount» }",
            no_member("Cart", "amount"),
            "function Result<number, JsError> show(Cart cart) { return cart.total() }",
        ),
    ]);
}

#[test]
fn a_member_of_a_class_has_to_fit_where_it_goes() {
    REFUSALS.assert_mistakes(vec![
        (
            "function number show(SlugTaken taken) { return «taken.slug» }",
            mismatch("string", "number"),
            "function number show(SlugTaken taken) { return taken.slug.length }",
        ),
        (
            "function number show(SlugTaken taken) { return «taken.upper» }",
            mismatch("string", "number"),
            "function string show(SlugTaken taken) { return taken.upper }",
        ),
        (
            "function string show(SlugTaken taken) { return «taken.note» }",
            mismatch("string?", "string"),
            "function string? show(SlugTaken taken) { return taken.note }",
        ),
        (
            "function string show(Square square) { return «square.side» }",
            mismatch("number", "string"),
            "function string show(Square square) { return \"@{square.side}\" }",
        ),
        (
            "function Result<string, JsError> show(SlugTaken taken) { return taken.retry(«\"3\"») }",
            mismatch("string", "number"),
            "function Result<string, JsError> show(SlugTaken taken) { return taken.retry(3) }",
        ),
        (
            "function Result<string, JsError> show(SlugTaken taken) { return «taken.part(2)» }",
            mismatch("Result<number, JsError>", "Result<string, JsError>"),
            "function Result<string, JsError> show(SlugTaken taken) { return taken.part(\"2\") }",
        ),
        (
            "function string show(SlugTaken taken) { return «taken.part(\"a\")» }",
            T019::StillInResult { value: "string" }.into(),
            "function string show(SlugTaken taken) { return taken.part(\"a\").orBug(\"It has that part\") }",
        ),
    ]);
}

/// "Called by the class's name, which is also the type of its instance."
#[test]
fn calling_a_class_makes_an_object_of_it() {
    REFUSALS.assert_types(&[
        (
            "function Result<SlugTaken, JsError> show() { return SlugTaken(\"tea\") }",
            &[
                "\"tea\": string",
                "SlugTaken(\"tea\"): Result<SlugTaken, JsError>",
            ],
        ),
        // "An overloaded constructor is picked as an overloaded function is."
        (
            "function Result<Span, JsError> show() { return Span(1, 7) }",
            &[
                "1: number",
                "7: number",
                "Span(1, 7): Result<Span, JsError>",
            ],
        ),
        (
            "function Result<Cart, JsError> show() { return Cart() }",
            &["Cart(): Result<Cart, JsError>"],
        ),
    ]);
    REFUSALS.assert_right(&[
        "function Result<Span, JsError> show() { return Span(\"a week\") }",
        "function Result<number, JsError> show() { return Square(4).side }",
        "function Result<string, JsError> show() { return SlugTaken(\"tea\").part(\"end\") }",
    ]);
}

#[test]
fn what_a_constructor_is_given_has_to_fit_its_parameters() {
    REFUSALS.assert_mistakes(vec![
        (
            "function Result<SlugTaken, JsError> show() { return SlugTaken(«5») }",
            mismatch("number", "string"),
            "function Result<SlugTaken, JsError> show() { return SlugTaken(\"5\") }",
        ),
        (
            "function Result<SlugTaken, JsError> show() { return «SlugTaken()» }",
            T015::MissingArg {
                callee: "SlugTaken",
                name: "slug",
            }
            .into(),
            "function Result<SlugTaken, JsError> show() { return SlugTaken(\"tea\") }",
        ),
        (
            "function Result<SlugTaken, JsError> show() { return «SlugTaken(\"tea\", 3)» }",
            T015::WrongArgCount {
                callee: "SlugTaken",
                expected: "1 argument",
                found: "2",
            }
            .into(),
            "function Result<SlugTaken, JsError> show() { return SlugTaken(\"tea\") }",
        ),
        (
            "function Result<Square, JsError> show() { return Square(«\"4\"») }",
            mismatch("string", "number"),
            "function Result<Square, JsError> show() { return Square(4) }",
        ),
        // A number is for the constructor with two of them.
        (
            "function Result<Span, JsError> show() { return «Span(7)» }",
            T015::MissingArg {
                callee: "Span",
                name: "to",
            }
            .into(),
            "function Result<Span, JsError> show() { return Span(1, 7) }",
        ),
        // A class without a constructor takes nothing.
        (
            "function Result<Cart, JsError> show() { return «Cart(\"mine\")» }",
            T015::WrongArgCount {
                callee: "Cart",
                expected: "0 arguments",
                found: "1",
            }
            .into(),
            "function Result<Cart, JsError> show() { return Cart() }",
        ),
        // Making one can fail, like any call into a binding file.
        (
            "function SlugTaken show() { return «SlugTaken(\"tea\")» }",
            T019::StillInResult { value: "SlugTaken" }.into(),
            "function Result<string, JsError> show() { SlugTaken taken = SlugTaken(\"tea\")?\n return Ok(taken.slug) }",
        ),
    ]);
}

/// "An abstract class, or one with no public constructor, can't be called."
#[test]
fn a_class_that_nobody_else_can_make_an_object_of_is_not_called() {
    let not_callable = |name| Says::from(T015::ClassNotCallable { name });
    REFUSALS.assert_mistakes(vec![
        (
            "function Result<Figure, JsError> show() { return «Figure()» }",
            not_callable("Figure"),
            "function Result<Figure, JsError> show() { return Square(4) }",
        ),
        (
            "function Result<Ticket, JsError> show() { return «Ticket()» }",
            not_callable("Ticket"),
            "function Result<Ticket, JsError> show() { return Ticket.make() }",
        ),
        // By the name that this file gives it.
        (
            "function Result<Drawn, JsError> show() { return «Drawn()» }",
            not_callable("Drawn"),
            "function Result<Drawn, JsError> show() { return Square(4) }",
        ),
        // One of its objects is no class.
        (
            "function Result<number, JsError> show(Square square) { return «square()» }",
            T015::NotCallable { found: "Square" }.into(),
            "function Result<number, JsError> show(Square square) { return square.area() }",
        ),
    ]);
}

/// "A static member is called on the class's name."
#[test]
fn a_static_member_stands_on_the_class_itself() {
    REFUSALS.assert_types(&[
        (
            "function number show() { return SlugTaken.seen }",
            &["SlugTaken: typeof SlugTaken", "SlugTaken.seen: number"],
        ),
        (
            "function Result<string, JsError> show() { return SlugTaken.of(\"tea\").slug }",
            &[
                "SlugTaken: typeof SlugTaken",
                "\"tea\": string",
                "SlugTaken.of(\"tea\"): SlugTaken",
                "SlugTaken.of(\"tea\").slug: Result<string, JsError>",
            ],
        ),
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function string show() { return «SlugTaken.seen» }",
            mismatch("number", "string"),
            "function number show() { return SlugTaken.seen }",
        ),
        (
            "function Result<SlugTaken, JsError> show() { return SlugTaken.of(«5») }",
            mismatch("number", "string"),
            "function Result<SlugTaken, JsError> show() { return SlugTaken.of(\"5\") }",
        ),
        // What its objects have isn't on the class.
        (
            "function string show() { return «Ticket.id» }",
            no_member("typeof Ticket", "id"),
            "function Result<string, JsError> show() { return Ticket.make().id }",
        ),
    ]);
}
