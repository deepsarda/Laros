//! "Each caller hands the rule the name written and the names it could have meant, of the same kind" (Compiler →
//! 12. Diagnostics → A nearest name). So which names are offered goes by what the misspelled one is written as.

use laros_db::DbLocate;
use laros_diagnostics::Message;

use crate::{errors_as, project};

/// A name of each kind, the file that has it, and what brings it in: a declaration or an import.
const NAMES: [(&str, &str, &str); 21] = [
    ("reload", "lib/a.lr", "function void reload() { }"),
    ("total", "lib/a.lr", "number total = 1"),
    ("currency", "lib/a.server.lr", "cookie Currency currency"),
    ("visits", "lib/a.server.lr", "metric Counter<Page> visits"),
    ("Orders", "lib/a.server.lr", "tag Orders"),
    (
        "Basket",
        "lib/a.store.lr",
        "store Basket { mut number size = 0 }",
    ),
    (
        "Panel",
        "lib/a.component.lr",
        "component Panel() { <p>a</p> }",
    ),
    ("Welcome", "routes/page.lr", "page Welcome() { <p>a</p> }"),
    (
        "Shell",
        "routes/layout.lr",
        "layout Shell(Markup children) { <main>@{children}</main> }",
    ),
    ("Person", "lib/a.lr", "record Person { string name }"),
    ("Shape", "lib/a.lr", "union Shape = Circle | Square"),
    ("Amount", "lib/a.lr", "newtype Amount(number)"),
    (
        "Named",
        "lib/a.lr",
        "interface Named { function string name() }",
    ),
    (
        "Article",
        "lib/a.content.lr",
        "collection Article from \"articles/*.md\" { string title }",
    ),
    (
        "Emblem",
        "lib/a.component.lr",
        "import Emblem from \"./emblem.svg\"",
    ),
    (
        "photo",
        "lib/a.component.lr",
        "import photo from \"./photo.png\"",
    ),
    ("charts", "lib/a.lr", "import * as charts from \"d3\""),
    ("Stripe", "lib/a.lr", "import Stripe from \"stripe\""),
    (
        "groupBy",
        "lib/a.lr",
        "import { groupBy } from \"es-toolkit\"",
    ),
    ("math", "lib/a.lr", ""),
    ("Duration", "lib/a.lr", ""),
];

/// What a name can be written as, with a `§` for it, and the names of [`NAMES`] that are offered for it then.
/// A name alone with a capital letter is a case of a union to the front end, so it has no error in a value's place.
const PLACES: [(&str, &str); 9] = [
    (
        "function void use() { log.info(§) }",
        "reload total currency visits photo charts groupBy math",
    ),
    (
        "function void use() { §() }",
        "reload total currency visits photo charts groupBy math",
    ),
    (
        "function void use() { log.info(§.id) }",
        "reload total currency visits Orders Basket Person Shape Amount Named Article photo charts Stripe groupBy math Duration",
    ),
    // Nothing of the file's can get a new value.
    ("function void use() { § = 5 }", ""),
    ("@reads(§) function void use() { }", "Orders"),
    (
        "function void use(§ it) { }",
        "Person Shape Amount Named Article Stripe groupBy Duration",
    ),
    (
        "component Use() uses § { <p>a</p> }",
        "Basket Person Shape Amount Named Article Stripe groupBy Duration",
    ),
    (
        "function void use(§.Line it) { }",
        "charts Stripe groupBy math",
    ),
    (
        "component Use() { <§ /> }",
        "Basket Panel Welcome Shell Emblem",
    ),
];

/// The name that `message` offers.
fn near_in(message: &Message, _: &DbLocate<'_>) -> String {
    format!("{:?}", message.word("near"))
}

#[test]
fn a_misspelled_name_is_offered_the_names_that_can_stand_in_its_place() {
    let offered = PLACES.map(|(place, _)| {
        let is_offered = |&&(name, path, brought): &&(&str, &str, &str)| {
            let misspelled = format!("{}{}", &name[..2], &name[3..]);
            let file = format!("{brought}\n{}\n", place.replace('§', &misspelled));
            let files = [
                (path, file.as_str()),
                ("lib/emblem.svg", ""),
                ("lib/photo.png", ""),
            ];
            let (db, _) = project(&files);
            let found = errors_as(&db, &files[..1], near_in);
            found.iter().any(|(.., near)| near.contains(name))
        };
        let names: Vec<&str> = NAMES.iter().filter(is_offered).map(|it| it.0).collect();
        (place, names.join(" "))
    });
    assert_eq!(
        offered,
        PLACES.map(|(place, names)| (place, String::from(names)))
    );
}
