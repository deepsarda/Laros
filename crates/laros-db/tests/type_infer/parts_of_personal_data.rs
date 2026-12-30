//! What comes out of a labeled value has the label too (Language specification → Types → Labels, rule 1): an entry of a
//! map, a match in a text, what a method of the app's own passes on, and an item of a loop or an index. A log masks by
//! the type, so personal data in a plain `string` would be printed.

use laros_diagnostics::messages::{T010, T014, T020};
use laros_diagnostics::{Code, Message};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Basket { List<string> names }
record Person { string name; Pii<string> email }
impl Basket {
  function void each(void f(string name, number at)) { self.names.forEach(f) }
  function U run<U>(U f(List<string> all)) { return f(self.names) }
}
function void keep(Pii<string> text) {}
function void print(string text) { log.info(\"seen\", text: text) }
function void show(Pii<List<string>> emails, Pii<List<string>>? maybe, Pii<List<string?>> gaps, List<Pii<string>> secrets, Pii<string> email, Pii<Map<string, string>> phones, Pii<Basket> basket, Basket open, List<string> names, Pii<number> position, Person who) {
  ",
    after: "\n}\n",
};

/// The type that's written for a lambda's parameter, and the one that it gets.
fn is_given(name: &str, written: &str, given: &str) -> Vec<Says> {
    let message: Message = T010::LambdaParam {
        name,
        written,
        given,
    }
    .into();
    vec![message.into()]
}

fn needs_reveal(inner: &str) -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner }.into()]
}

fn needs_reveal_behind_null(inner: &str) -> Vec<Says> {
    vec![T010::LabelBehindNull { inner }.into()]
}

fn no_reveal(ty: &str) -> Vec<Says> {
    let name = "reveal";
    vec![T014::NoSuchMember { ty, name }.into()]
}

fn mismatch(found: &str, expected: &str) -> Vec<Says> {
    vec![T010::Mismatch { found, expected }.into()]
}

fn holds(declared: &str, actual: &str) -> Vec<Says> {
    vec![T020::ElementMismatch { declared, actual }.into()]
}

#[test]
fn a_lambda_gets_labeled_entries_matches_and_names() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "phones.forEach((Pii<MapEntry<string, string>> e) => keep(e.key))",
                &[
                    "phones: Pii<Map<string, string>>",
                    "e: Pii<MapEntry<string, string>>",
                    "e.key: Pii<string>",
                    "keep(e.key): void",
                    "(Pii<MapEntry<string, string>> e) => keep(e.key): (Pii<MapEntry<string, string>>) => void",
                    "phones.forEach((Pii<MapEntry<string, string>> e) => keep(e.key)): void",
                ],
            ),
            (
                "Pii<Map<string, number>> all = phones.mapValues((Pii<string> v) => v.length)",
                &[
                    "phones: Pii<Map<string, string>>",
                    "v: Pii<string>",
                    "v.length: Pii<number>",
                    "(Pii<string> v) => v.length: (Pii<string>) => Pii<number>",
                    "phones.mapValues((Pii<string> v) => v.length): Pii<Map<string, number>>",
                ],
            ),
            (
                "Pii<string> loud = email.replaceAll(\"a\", with: (Pii<RegexMatch> m) => m.text.toUpperCase())",
                &[
                    "email: Pii<string>",
                    "\"a\": string",
                    "m: Pii<RegexMatch>",
                    "m.text: Pii<string>",
                    "m.text.toUpperCase(): Pii<string>",
                    "(Pii<RegexMatch> m) => m.text.toUpperCase(): (Pii<RegexMatch>) => Pii<string>",
                    "email.replaceAll(\"a\", with: (Pii<RegexMatch> m) => m.text.toUpperCase()): Pii<string>",
                ],
            ),
            (
                "email.split(\"@\").forEach((Pii<string> part) => keep(part))",
                &[
                    "email: Pii<string>",
                    "\"@\": string",
                    "email.split(\"@\"): Pii<List<string>>",
                    "part: Pii<string>",
                    "keep(part): void",
                    "(Pii<string> part) => keep(part): (Pii<string>) => void",
                    "email.split(\"@\").forEach((Pii<string> part) => keep(part)): void",
                ],
            ),
            // A method of the app's own, on a labeled record and on a plain one.
            (
                "basket.each((Pii<string> n, Pii<number> at) => keep(n))",
                &[
                    "basket: Pii<Basket>",
                    "n: Pii<string>",
                    "keep(n): void",
                    "(Pii<string> n, Pii<number> at) => keep(n): (Pii<string>, Pii<number>) => void",
                    "basket.each((Pii<string> n, Pii<number> at) => keep(n)): void",
                ],
            ),
            (
                "open.each((string n, number at) => print(n))",
                &[
                    "open: Basket",
                    "n: string",
                    "print(n): void",
                    "(string n, number at) => print(n): (string, number) => void",
                    "open.each((string n, number at) => print(n)): void",
                ],
            ),
        ],
        vec![
            (
                "phones.forEach((MapEntry<string, string> «e») => print(e.key))",
                is_given(
                    "e",
                    "MapEntry<string, string>",
                    "Pii<MapEntry<string, string>>",
                ),
            ),
            (
                "Map<string, number> all = «phones.mapValues((Pii<string> v) => v.length)»",
                needs_reveal("Map<string, number>"),
            ),
            (
                "Pii<string> loud = email.replaceAll(\"a\", with: (RegexMatch «m») => m.text.toUpperCase())",
                is_given("m", "RegexMatch", "Pii<RegexMatch>"),
            ),
            (
                "email.split(\"@\").forEach((string «part») => print(part))",
                is_given("part", "string", "Pii<string>"),
            ),
            (
                "basket.each((string «n», Pii<number> at) => print(n))",
                is_given("n", "string", "Pii<string>"),
            ),
            (
                "basket.each((Pii<string> n, number «at») => log.info(\"name\", at: at))",
                is_given("at", "number", "Pii<number>"),
            ),
        ],
    );
}

/// So nobody gets the plain text by holding the method first.
#[test]
fn a_method_that_is_held_gives_a_labeled_value() {
    assert_rows(
        IN_SHOW,
        &[(
            "() => Pii<string> lower = email.toLowerCase\n  keep(lower())",
            &[
                "email: Pii<string>",
                "email.toLowerCase: () => Pii<string>",
                "lower(): Pii<string>",
                "keep(lower()): void",
            ],
        )],
        vec![(
            "() => string lower = «email.toLowerCase»\n  print(lower())",
            mismatch("() => Pii<string>", "() => string"),
        )],
    );
}

#[test]
fn an_item_of_a_loop_and_of_an_index_is_labeled() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "for (Pii<string> e of emails) { keep(e) }",
                &[
                    "emails: Pii<List<string>>",
                    "e: Pii<string>",
                    "keep(e): void",
                ],
            ),
            (
                "Pii<string>? one = emails[0]",
                &[
                    "emails: Pii<List<string>>",
                    "0: number",
                    "emails[0]: Pii<string>?",
                ],
            ),
            // The list is plain, and which item it is says something about the person.
            (
                "Pii<string>? one = names[position]",
                &[
                    "names: List<string>",
                    "position: Pii<number>",
                    "names[position]: Pii<string>?",
                ],
            ),
            (
                "mut Pii<List<string>> left = emails\n  left[position] = \"a\"",
                &[
                    "emails: Pii<List<string>>",
                    "left: Pii<List<string>>",
                    "position: Pii<number>",
                    "left[position]: Pii<string>",
                    "\"a\": string",
                ],
            ),
        ],
        vec![
            (
                "for (string e of «emails») { print(e) }",
                holds("string", "Pii<string>"),
            ),
            (
                "string? one = «names[position]»",
                needs_reveal_behind_null("string"),
            ),
            (
                "mut List<string> left = names\n  left[0] = «email»",
                needs_reveal("string"),
            ),
            // A plain list would say afterwards where the item was put.
            (
                "mut List<string> left = names\n  left[«position»] = \"a\"",
                vec![Says::Something(Code::T024)],
            ),
        ],
    );
}

/// A labeled type is written in one way: the `?` outside the label (rule 8), and one label for the whole value.
#[test]
fn a_type_has_its_question_mark_outside_and_one_label() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<List<number>>? all = maybe?.map((Pii<string> e) => e.length)",
                &[
                    "maybe: Pii<List<string>>?",
                    "e: Pii<string>",
                    "e.length: Pii<number>",
                    "(Pii<string> e) => e.length: (Pii<string>) => Pii<number>",
                    "maybe?.map((Pii<string> e) => e.length): Pii<List<number>>?",
                ],
            ),
            (
                "for (Pii<string>? gap of gaps) { keep(gap ?? email) }",
                &[
                    "gaps: Pii<List<string?>>",
                    "gap: Pii<string>?",
                    "email: Pii<string>",
                    "gap ?? email: Pii<string>",
                    "keep(gap ?? email): void",
                ],
            ),
            // A label inside a labeled list adds nothing.
            (
                "Pii<List<Pii<string>>> all = emails\n  Pii<List<string>> same = all",
                &["emails: Pii<List<string>>", "all: Pii<List<string>>"],
            ),
            (
                "Pii<List<string>> all = secrets",
                &["secrets: List<Pii<string>>"],
            ),
            // `void` holds nothing that could be personal.
            (
                "basket.run((Pii<List<string>> all) => all.forEach(keep))",
                &[
                    "basket: Pii<Basket>",
                    "all: Pii<List<string>>",
                    "keep: (Pii<string>) => void",
                    "all.forEach(keep): void",
                    "(Pii<List<string>> all) => all.forEach(keep): (Pii<List<string>>) => void",
                    "basket.run((Pii<List<string>> all) => all.forEach(keep)): void",
                ],
            ),
        ],
        vec![
            (
                "for (string? gap of «gaps») { print(gap ?? \"\") }",
                holds("string?", "Pii<string>?"),
            ),
            // The label of a list is also on how many items it has.
            (
                "List<Pii<string>> all = «emails»",
                mismatch("Pii<List<string>>", "List<Pii<string>>"),
            ),
        ],
    );
}

/// The `?` is outside the label (rule 8), so a value that may be missing is told apart from one that's only labeled:
/// its label comes off with `?.reveal`.
#[test]
fn a_labeled_value_that_may_be_missing_says_how_its_label_comes_off() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<List<string>>? all = maybe",
                &["maybe: Pii<List<string>>?"],
            ),
            // The `null` is taken care of, and the label stays.
            (
                "Pii<List<string>> all = maybe ?? []",
                &[
                    "maybe: Pii<List<string>>?",
                    "[]: List<string>",
                    "maybe ?? []: Pii<List<string>>",
                ],
            ),
        ],
        vec![
            (
                "List<string>? all = «maybe»",
                needs_reveal_behind_null("List<string>"),
            ),
            (
                "Pii<string>? first = maybe?.first\n  print(«first»)",
                mismatch("Pii<string>?", "string"),
            ),
            // Only the label is wrong here, and there only the `null`.
            ("List<string>? all = «emails»", needs_reveal("List<string>")),
            (
                "Pii<List<string>> all = «maybe»",
                vec![
                    T010::MaybeNull {
                        found: "Pii<List<string>>?",
                    }
                    .into(),
                ],
            ),
            // Another type gets no advice about a label.
            (
                "List<number>? all = «maybe»",
                mismatch("Pii<List<string>>?", "List<number>?"),
            ),
        ],
    );
}

/// "`reveal` is a method of one labeled value" (Security, rule 1 on `reveal`). A labeled list is one, and so is a labeled
/// record. A list of labeled values and a record with a labeled field aren't.
#[test]
fn a_labeled_list_is_revealed_as_one_value_and_a_list_of_labeled_values_is_not() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "List<string> all = emails.reveal(\"For the export\")",
                &[
                    "emails: Pii<List<string>>",
                    "\"For the export\": string",
                    "emails.reveal(\"For the export\"): List<string>",
                ],
            ),
            (
                "Basket plain = basket.reveal(\"For the export\")",
                &[
                    "basket: Pii<Basket>",
                    "\"For the export\": string",
                    "basket.reveal(\"For the export\"): Basket",
                ],
            ),
            (
                "List<string> all = secrets.map((Pii<string> one) => one.reveal(\"For the export\"))",
                &[
                    "secrets: List<Pii<string>>",
                    "one: Pii<string>",
                    "\"For the export\": string",
                    "one.reveal(\"For the export\"): string",
                    "(Pii<string> one) => one.reveal(\"For the export\"): (Pii<string>) => string",
                    "secrets.map((Pii<string> one) => one.reveal(\"For the export\")): List<string>",
                ],
            ),
            (
                "string plain = who.email.reveal(\"For the export\")",
                &[
                    "who: Person",
                    "who.email: Pii<string>",
                    "\"For the export\": string",
                    "who.email.reveal(\"For the export\"): string",
                ],
            ),
        ],
        vec![
            (
                "List<string> all = «secrets.reveal»(\"For the export\")",
                no_reveal("List<Pii<string>>"),
            ),
            (
                "Person plain = «who.reveal»(\"For the export\")",
                no_reveal("Person"),
            ),
        ],
    );
}
