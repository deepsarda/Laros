//! The places that say which type they want, and what's read by it: a bare case or currency, `{}`,
//! a name after a `null` arm, a chain with `?.`, a text with a label (Language specification →
//! Types, under The expected type).

use laros_diagnostics::messages::{T010, T012, T014, T020};

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, does_not_fit, types_of_all_expressions, wrong_errors,
};

const TYPES: &str = "\
union Light = Shade | HalfSun | Sun
union Plan = Free | Pro
union Lights = type Light | type List<Light>
record Address { string city }
record User { string name; string? nickname; Address address; Pii<string> email }
record Fee { Currency paid; number minor }
function string code(Currency of) { return of.code }
";

fn function(body: &str) -> String {
    format!(
        "{TYPES}function void show(Plan plan, string? s, User? maybe, User user, Result<number, string> saved, List<Plan> plans, List<Plan>? some, number n, Currency currency) {{\n{body}\n}}\n"
    )
}

fn in_show(source: &str) -> Program<'_> {
    Program {
        path: "lib/a.lr",
        item: "show",
        source,
        beside: &[],
    }
}

/// Checks a right body with the types of all its expressions, and wrong ones that look like it with their error.
fn assert_read(right: &[(&str, &[&str])], alike: Vec<(&str, Says)>) {
    let rows = right.len() + alike.len();
    let mut wrong = Vec::new();
    for (body, types) in right {
        match types_of_all_expressions(in_show(&function(body))) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{body}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{body}\n  is right, and has:\n{errors}")),
        }
    }
    for (body, says) in alike {
        if let Some(difference) = wrong_errors(in_show(&function(body)), &[says]) {
            wrong.push(format!("{body}\n{difference}"));
        }
    }
    assert_no_row_is_wrong(rows, &wrong);
}

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn nullable(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

#[test]
fn a_for_reads_the_cases_of_its_list_by_the_type_of_its_variable() {
    assert_read(
        &[
            (
                "for (Light each of [Shade, Sun]) {}",
                &["Shade: Light", "Sun: Light", "[Shade, Sun]: List<Light>"],
            ),
            (
                "for (Light? each of [Shade, null]) {}",
                &[
                    "Shade: Light",
                    "null: Light?",
                    "[Shade, null]: List<Light?>",
                ],
            ),
        ],
        vec![
            (
                "for (Light each of [Shade, «\"Sun\"»]) {}",
                T010::CaseAsText {
                    case: "Sun",
                    r#union: "Light",
                }
                .into(),
            ),
            (
                "for (Light each of «plans») {}",
                T020::ElementMismatch {
                    declared: "Light",
                    actual: "Plan",
                }
                .into(),
            ),
        ],
    );
}

/// `Lights` has a single list, so that's what a list goes to.
#[test]
fn a_list_where_a_union_with_a_list_goes_is_read_by_its_items_type() {
    assert_read(
        &[
            (
                "Lights all = [Shade, Sun]",
                &["Shade: Light", "Sun: Light", "[Shade, Sun]: List<Light>"],
            ),
            ("Lights none = []", &["[]: List<Light>"]),
        ],
        vec![("Lights all = [Shade, «n»]", mismatch("number", "Light"))],
    );
}

#[test]
fn a_bare_case_is_read_by_the_other_side_of_a_comparison() {
    assert_read(
        &[
            (
                "boolean isFree = Free == plan",
                &["Free: Plan", "plan: Plan", "Free == plan: boolean"],
            ),
            (
                "boolean isFree = plan == Free",
                &["plan: Plan", "Free: Plan", "plan == Free: boolean"],
            ),
            (
                "boolean isPaid = Free != plan",
                &["Free: Plan", "plan: Plan", "Free != plan: boolean"],
            ),
        ],
        vec![(
            "boolean isFree = «\"Free\"» == plan",
            T010::CaseAsText {
                case: "Free",
                r#union: "Plan",
            }
            .into(),
        )],
    );
}

#[test]
fn a_bare_currency_is_read_where_a_currency_is_expected() {
    let near = || {
        T012::NotMemberNear {
            target: "Eurr",
            found: "Currency",
            near: "Eur",
        }
        .into()
    };
    assert_read(
        &[
            // The design's own line.
            ("Currency chosen = Inr", &["Inr: Inr"]),
            ("Currency? chosen = Inr", &["Inr: Inr"]),
            (
                "string shown = code(Inr)",
                &["Inr: Inr", "code(Inr): string"],
            ),
            (
                "Fee fee = Fee { paid: Inr, minor: 500 }",
                &[
                    "Inr: Inr",
                    "500: number",
                    "Fee { paid: Inr, minor: 500 }: Fee",
                ],
            ),
            (
                "boolean isInr = currency == Inr",
                &["currency: Currency", "Inr: Inr", "currency == Inr: boolean"],
            ),
            (
                "boolean isInr = Inr == currency",
                &["Inr: Inr", "currency: Currency", "Inr == currency: boolean"],
            ),
            (
                "boolean isInr = currency is Inr",
                &["currency: Currency", "currency is Inr: boolean"],
            ),
            (
                "string sign = match (currency) {\n  Inr => \"₹\"\n  Usd => \"$\"\n  _ => \"\"\n}",
                &[
                    "currency: Currency",
                    "\"₹\": string",
                    "\"$\": string",
                    "\"\": string",
                    "match (currency) { Inr => \"₹\" Usd => \"$\" _ => \"\" }: string",
                ],
            ),
        ],
        vec![
            ("Currency chosen = «Eurr»", near()),
            ("string shown = code(«Eurr»)", near()),
            ("Fee fee = Fee { paid: «Eurr», minor: 500 }", near()),
            ("boolean isEur = currency == «Eurr»", near()),
            ("boolean isEur = «Eurr» == currency", near()),
            ("boolean isEur = «currency is Eurr»", near()),
            (
                "string sign = match (currency) {\n  «Eurr» => \"€\"\n  _ => \"\"\n}",
                near(),
            ),
        ],
    );
}

#[test]
fn a_name_after_a_null_arm_is_not_nullable() {
    assert_read(
        &[
            (
                "string shown = match (s) {\n  null => \"none\"\n  given => given.trim()\n}",
                &[
                    "s: string?",
                    "\"none\": string",
                    "given: string",
                    "given.trim(): string",
                    "match (s) { null => \"none\" given => given.trim() }: string",
                ],
            ),
            (
                "string shown = match (s) {\n  null | \"\" => \"none\"\n  given => given.trim()\n}",
                &[
                    "s: string?",
                    "\"none\": string",
                    "given: string",
                    "given.trim(): string",
                    "match (s) { null | \"\" => \"none\" given => given.trim() }: string",
                ],
            ),
        ],
        vec![(
            "string shown = match (s) {\n  \"\" => \"none\"\n  given => «given.trim»()\n}",
            nullable("string", "trim"),
        )],
    );
}

#[test]
fn a_chain_with_an_optional_step_is_null_as_a_whole() {
    assert_read(
        &[
            (
                "number? length = s?.trim().length",
                &[
                    "s: string?",
                    "s?.trim(): string?",
                    "s?.trim().length: number?",
                ],
            ),
            (
                "string? city = maybe?.address.city",
                &[
                    "maybe: User?",
                    "maybe?.address: Address?",
                    "maybe?.address.city: string?",
                ],
            ),
        ],
        vec![
            // Parentheses end the chain.
            (
                "number? length = «(s?.trim()).length»",
                nullable("string", "length"),
            ),
            // The member is nullable itself.
            (
                "number? length = «maybe?.nickname.length»",
                nullable("string", "length"),
            ),
            (
                "number length = «s?.trim().length»",
                mismatch("number?", "number"),
            ),
        ],
    );
}

/// The left side of a `??` may be `null` whatever is expected, so an error there names both types without a `?`, which
/// nobody wrote.
#[test]
fn the_left_side_of_a_fallback_is_read_by_the_type_that_is_expected() {
    assert_read(
        &[
            (
                "List<Plan> all = some ?? []",
                &[
                    "some: List<Plan>?",
                    "[]: List<Plan>",
                    "some ?? []: List<Plan>",
                ],
            ),
            (
                "Pii<string> domain = user.email.split(\"@\").last ?? \"none\"",
                &[
                    "user: User",
                    "user.email: Pii<string>",
                    "\"@\": string",
                    "user.email.split(\"@\"): Pii<List<string>>",
                    "user.email.split(\"@\").last: Pii<string>?",
                    "\"none\": string",
                    "user.email.split(\"@\").last ?? \"none\": Pii<string>",
                ],
            ),
            (
                "string domain = user.email.split(\"@\").last?.reveal(\"It's their own page\") ?? \"none\"",
                &[
                    "user: User",
                    "user.email: Pii<string>",
                    "\"@\": string",
                    "user.email.split(\"@\"): Pii<List<string>>",
                    "user.email.split(\"@\").last: Pii<string>?",
                    "\"It's their own page\": string",
                    "user.email.split(\"@\").last?.reveal(\"It's their own page\"): string?",
                    "\"none\": string",
                    "user.email.split(\"@\").last?.reveal(\"It's their own page\") ?? \"none\": string",
                ],
            ),
        ],
        vec![
            (
                "List<Light> all = «some» ?? []",
                mismatch("List<Plan>", "List<Light>"),
            ),
            // A label has its own sentence, which names the way out: `?.reveal`, since there may be no value.
            (
                "string domain = «user.email.split(\"@\").last» ?? \"none\"",
                T010::LabelBeforeFallback { inner: "string" }.into(),
            ),
        ],
    );
}

#[test]
fn empty_braces_behind_an_arrow_are_a_block_unless_a_map_is_expected() {
    assert_read(
        &[
            // Braces that hold statements are a block, so they have no type of their own in the list.
            (
                "mut number ones = 0\nmatch (n) {\n  1 => { ones += 1 }\n  _ => {}\n}",
                &[
                    "0: number",
                    "n: number",
                    "ones: number",
                    "1: number",
                    "{}: void",
                    "match (n) { 1 => { ones += 1 } _ => {} }: void",
                ],
            ),
            (
                "mut string problem = \"\"\nmatch (saved) {\n  Ok(_) => {}\n  Err(e) => { problem = e }\n}",
                &[
                    "\"\": string",
                    "saved: Result<number, string>",
                    "{}: void",
                    "problem: string",
                    "e: string",
                    "match (saved) { Ok(_) => {} Err(e) => { problem = e } }: void",
                ],
            ),
            (
                "Map<string, number> ages = match (n) {\n  1 => { \"Asha\": 21 }\n  _ => {}\n}",
                &[
                    "n: number",
                    "\"Asha\": string",
                    "21: number",
                    "{ \"Asha\": 21 }: Map<string, number>",
                    "{}: Map<string, number>",
                    "match (n) { 1 => { \"Asha\": 21 } _ => {} }: Map<string, number>",
                ],
            ),
            (
                "plans.forEach((Plan each) => {})",
                &[
                    "plans: List<Plan>",
                    "{}: void",
                    "(Plan each) => {}: (Plan) => void",
                    "plans.forEach((Plan each) => {}): void",
                ],
            ),
        ],
        vec![(
            "number next = match (n) {\n  1 => 2\n  _ => «{}»\n}",
            mismatch("void", "number"),
        )],
    );
}

#[test]
fn a_text_with_a_label_in_it_carries_the_label() {
    assert_read(
        &[
            (
                "Pii<string> greeting = \"Hi @{user.email}\"",
                &[
                    "user: User",
                    "user.email: Pii<string>",
                    "\"Hi @{user.email}\": Pii<string>",
                ],
            ),
            (
                "Pii<string> greeting = \"Hi @{user.name}\"",
                &[
                    "user: User",
                    "user.name: string",
                    "\"Hi @{user.name}\": string",
                ],
            ),
        ],
        vec![(
            "string greeting = «\"Hi @{user.email}\"»",
            T010::LabelNeedsReveal { inner: "string" }.into(),
        )],
    );
}
