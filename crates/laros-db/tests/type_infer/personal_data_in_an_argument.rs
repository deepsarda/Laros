//! Personal data as the argument of a function of the library that's called on a value: `names.appended(email)`
//! (Language specification → Types → Labels, rules 1, 5 and 6). What the function gives has the label then, unless it
//! answers with yes or no. One that gives nothing, or changes the value it's called on, has nowhere to put the label,
//! so it takes no personal data.

use laros_diagnostics::messages::T010;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name; Pii<string> email }
function string shorten(string text) { return text.take(10) }
function T? firstOf<T>(List<T> items) { return items[0] }
function Pii<string> shortenLabeled(Pii<string> text) { return text.take(10) }
function void show(string name, List<string> names, Set<string> tags, Map<string, User> byName, Map<string, string> phones, PlainDate day, User user, Pii<string> email, Pii<number> age, Pii<List<string>> emails) {
  ",
    after: "\n}\n",
};

/// A label comes off only with `reveal`.
fn labeled(inner: &str) -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner }.into()]
}

fn labeled_or_null(inner: &str) -> Vec<Says> {
    vec![T010::LabelBehindNull { inner }.into()]
}

/// "An argument, or the other operand, gives it to the result too" (rule 1).
#[test]
fn what_a_function_gives_has_the_label_of_its_argument() {
    assert_rows(
        IN_SHOW,
        &[
            // The `?` stands outside the label (rule 8).
            (
                "Pii<User>? one = byName[email]",
                &[
                    "byName: Map<string, User>",
                    "email: Pii<string>",
                    "byName[email]: Pii<User>?",
                ],
            ),
            (
                "Pii<number>? at = name.indexOf(\"a\", from: age)",
                &[
                    "name: string",
                    "\"a\": string",
                    "age: Pii<number>",
                    "name.indexOf(\"a\", from: age): Pii<number>?",
                ],
            ),
            (
                "Pii<string> text = name.replaceAll(\"a\", with: email)",
                &[
                    "name: string",
                    "\"a\": string",
                    "email: Pii<string>",
                    "name.replaceAll(\"a\", with: email): Pii<string>",
                ],
            ),
            // How much is left says how old the person is.
            (
                "Pii<string> start = name.take(age)",
                &[
                    "name: string",
                    "age: Pii<number>",
                    "name.take(age): Pii<string>",
                ],
            ),
            (
                "Pii<PlainDate> next = day.plus(days: age)",
                &[
                    "day: PlainDate",
                    "age: Pii<number>",
                    "day.plus(days: age): Pii<PlainDate>",
                ],
            ),
            // A copy with one more item, and one of a map.
            (
                "Pii<List<string>> all = names.appended(email)",
                &[
                    "names: List<string>",
                    "email: Pii<string>",
                    "names.appended(email): Pii<List<string>>",
                ],
            ),
            (
                "Pii<List<string>> all = names.appendedAll([\"a\", email])",
                &[
                    "names: List<string>",
                    "\"a\": string",
                    "email: Pii<string>",
                    "[\"a\", email]: List<Pii<string>>",
                    "names.appendedAll([\"a\", email]): Pii<List<string>>",
                ],
            ),
            (
                "Pii<Map<string, string>> all = phones.with(name, email)",
                &[
                    "phones: Map<string, string>",
                    "name: string",
                    "email: Pii<string>",
                    "phones.with(name, email): Pii<Map<string, string>>",
                ],
            ),
            // A text that's built from one is one (rule 2).
            (
                "Pii<string> text = name.replaceAll(\"a\", with: \"@{email}!\")",
                &[
                    "name: string",
                    "\"a\": string",
                    "email: Pii<string>",
                    "\"@{email}!\": Pii<string>",
                    "name.replaceAll(\"a\", with: \"@{email}!\"): Pii<string>",
                ],
            ),
            // Only one of the two branches has it.
            (
                "Pii<string> text = name.replaceAll(\"a\", with: if (name.isEmpty) email else \"b\")",
                &[
                    "name: string",
                    "\"a\": string",
                    "name: string",
                    "name.isEmpty: boolean",
                    "email: Pii<string>",
                    "\"b\": string",
                    "if (name.isEmpty) email else \"b\": Pii<string>",
                    "name.replaceAll(\"a\", with: if (name.isEmpty) email else \"b\"): Pii<string>",
                ],
            ),
            // Both have it.
            (
                "Pii<string> text = email.replaceAll(\"a\", with: user.email)",
                &[
                    "email: Pii<string>",
                    "\"a\": string",
                    "user: User",
                    "user.email: Pii<string>",
                    "email.replaceAll(\"a\", with: user.email): Pii<string>",
                ],
            ),
            // Neither has it.
            (
                "string text = name.replaceAll(\"a\", with: user.name)",
                &[
                    "name: string",
                    "\"a\": string",
                    "user: User",
                    "user.name: string",
                    "name.replaceAll(\"a\", with: user.name): string",
                ],
            ),
            (
                "User? one = byName[name]",
                &[
                    "byName: Map<string, User>",
                    "name: string",
                    "byName[name]: User?",
                ],
            ),
            (
                "List<string> all = names.appendedAll([\"a\", name])",
                &[
                    "names: List<string>",
                    "\"a\": string",
                    "name: string",
                    "[\"a\", name]: List<string>",
                    "names.appendedAll([\"a\", name]): List<string>",
                ],
            ),
        ],
        vec![
            ("User? one = «byName[email]»", labeled_or_null("User")),
            (
                "string text = «name.replaceAll(\"a\", with: email)»",
                labeled("string"),
            ),
            (
                "List<string> all = «names.appended(email)»",
                labeled("List<string>"),
            ),
            (
                "List<string> all = «names.appendedAll([\"a\", email])»",
                labeled("List<string>"),
            ),
            // The label is no reason to take another type.
            (
                "boolean same = name.endsWith(«age»)",
                vec![
                    T010::Mismatch {
                        found: "Pii<number>",
                        expected: "string",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// "A yes or no that's worked out has no label", also one that a function answers (rule 6).
#[test]
fn an_answer_of_yes_or_no_has_no_label_from_its_argument() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean same = name.endsWith(email)",
                &[
                    "name: string",
                    "email: Pii<string>",
                    "name.endsWith(email): boolean",
                ],
            ),
            (
                "boolean known = names.has(email)",
                &[
                    "names: List<string>",
                    "email: Pii<string>",
                    "names.has(email): boolean",
                ],
            ),
            (
                "boolean same = email.endsWith(user.email)",
                &[
                    "email: Pii<string>",
                    "user: User",
                    "user.email: Pii<string>",
                    "email.endsWith(user.email): boolean",
                ],
            ),
        ],
        // How many there are is no yes or no.
        vec![(
            "number many = «emails.count((Pii<string> e) => e == email)»",
            labeled("number"),
        )],
    );
}

/// The same goes for a function that's called on the name of a type or of a module: `math.round(age)`.
#[test]
fn a_function_on_a_type_or_a_module_labels_its_result_too() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<number> tens = math.round(age / 10)",
                &[
                    "math: no type",
                    "age: Pii<number>",
                    "10: number",
                    "age / 10: Pii<number>",
                    "math.round(age / 10): Pii<number>",
                ],
            ),
            (
                "Pii<number> larger = math.max(18, age)",
                &[
                    "math: no type",
                    "18: number",
                    "age: Pii<number>",
                    "math.max(18, age): Pii<number>",
                ],
            ),
            (
                "Pii<string> text = format.number(age)",
                &[
                    "format: no type",
                    "age: Pii<number>",
                    "format.number(age): Pii<string>",
                ],
            ),
            (
                "Pii<List<number>> years = List.range(0, age)",
                &[
                    "List: no type",
                    "0: number",
                    "age: Pii<number>",
                    "List.range(0, age): Pii<List<number>>",
                ],
            ),
            (
                "Pii<Set<string>> all = Set.from(emails)",
                &[
                    "Set: no type",
                    "emails: Pii<List<string>>",
                    "Set.from(emails): Pii<Set<string>>",
                ],
            ),
            (
                "number whole = math.round(2.5)",
                &["math: no type", "2.5: number", "math.round(2.5): number"],
            ),
            (
                "Set<string> all = Set.from(names)",
                &[
                    "Set: no type",
                    "names: List<string>",
                    "Set.from(names): Set<string>",
                ],
            ),
        ],
        vec![
            ("number tens = «math.round(age / 10)»", labeled("number")),
            ("string text = «format.number(age)»", labeled("string")),
            (
                "Set<string> all = «Set.from(emails)»",
                labeled("Set<string>"),
            ),
        ],
    );
}

/// A plain list would hold personal data afterwards, and nothing would say so.
#[test]
fn a_plain_value_takes_no_personal_data_in() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "mut Pii<List<string>> left = names\n  left.append(email)",
                &[
                    "names: List<string>",
                    "left: Pii<List<string>>",
                    "email: Pii<string>",
                    "left.append(email): void",
                ],
            ),
            (
                "mut List<string> left = names\n  left.append(name)",
                &[
                    "names: List<string>",
                    "left: List<string>",
                    "name: string",
                    "left.append(name): void",
                ],
            ),
            (
                "mut List<Pii<string>> left = [email]\n  left.append(user.email)",
                &[
                    "email: Pii<string>",
                    "[email]: List<Pii<string>>",
                    "left: List<Pii<string>>",
                    "user: User",
                    "user.email: Pii<string>",
                    "left.append(user.email): void",
                ],
            ),
        ],
        vec![
            (
                "mut List<string> left = names\n  left.append(«email»)",
                labeled("string"),
            ),
            (
                "mut List<string> left = names\n  left.appendAll(«emails»)",
                labeled("List<string>"),
            ),
            // Where an item was put says how old the person is.
            (
                "mut List<string> left = names\n  left.insert(name, at: «age»)",
                labeled("number"),
            ),
            (
                "mut List<string> left = names\n  left.removeAt(«age»)",
                labeled("number"),
            ),
            (
                "mut Set<string> left = tags\n  left.add(«email»)",
                labeled("string"),
            ),
            (
                "mut Map<string, string> left = phones\n  left.set(«email», name)",
                labeled("string"),
            ),
            (
                "mut Map<string, string> left = phones\n  left.set(name, «email»)",
                labeled("string"),
            ),
        ],
    );
}

/// "Give the function or the field the labeled type" (rule 5): a function of the project says itself what it takes.
#[test]
fn a_function_of_the_project_takes_what_it_declares() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<string> short = shortenLabeled(email)",
                &["email: Pii<string>", "shortenLabeled(email): Pii<string>"],
            ),
            (
                "string short = shorten(name)",
                &["name: string", "shorten(name): string"],
            ),
            // The `T` is labeled here, and the list isn't.
            (
                "Pii<string>? one = firstOf([email])",
                &[
                    "email: Pii<string>",
                    "[email]: List<Pii<string>>",
                    "firstOf([email]): Pii<string>?",
                ],
            ),
        ],
        vec![
            // With a type expected of it, and without one.
            ("string? one = firstOf(«emails»)", labeled("List<string>")),
            (
                "log.info(\"first\", one: firstOf(«emails»))",
                labeled("List<string>"),
            ),
            ("Pii<string> short = shorten(«email»)", labeled("string")),
            (
                "boolean same = name.endsWith(shorten(«email»))",
                labeled("string"),
            ),
            // The text that a function of its own gives isn't followed by the label.
            (
                "Pii<string> text = name.replaceAll(\"a\", with: (RegexMatch m) => «email»)",
                labeled("string"),
            ),
        ],
    );
}

/// `counts[email] = 1` puts the address into the map, like `counts.set(email, 1)`. "It takes no personal data", unless the
/// map has the label itself.
#[test]
fn an_entry_is_set_by_a_labeled_key_only_in_a_labeled_map() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "mut Pii<Map<string, string>> left = phones\n  left[email] = name",
                &[
                    "phones: Map<string, string>",
                    "left: Pii<Map<string, string>>",
                    "email: Pii<string>",
                    "left[email]: Pii<string>",
                    "name: string",
                ],
            ),
            (
                "mut Map<string, string> left = phones\n  left[name] = name",
                &[
                    "phones: Map<string, string>",
                    "left: Map<string, string>",
                    "name: string",
                    "left[name]: string",
                    "name: string",
                ],
            ),
        ],
        vec![(
            "mut Map<string, string> left = phones\n  left[«email»] = name",
            labeled("string"),
        )],
    );
}
