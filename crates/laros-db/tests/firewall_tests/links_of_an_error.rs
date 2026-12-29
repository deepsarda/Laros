//! The links that say how one error comes from another place (`via`), each printed with where it stands.

use laros_db::{LarosDb, file_items};
use laros_diagnostics::{Anchor, Arg, Diagnostic, ItemPart, Link, messages::F007};

use crate::{ShownLink, fp, shown};

#[test]
fn each_link_of_an_error_has_its_place_its_text_and_its_note() {
    let mut db = LarosDb::new();
    let path = fp("lib/chain.lr");
    let src = "function number first() { return missing() }\n";
    let sf = db.set_file(path, src);
    let lf = sf.laros(&db).expect("Laros file");
    let item = &file_items(&db, lf).items[0];

    let anchor = Anchor::Item {
        item: item.key.clone(),
        part: ItemPart::Name,
    };
    let diag =
        Diagnostic::new(F007::Function { name: "missing" }, anchor.clone()).with_chain([Link {
            at: anchor,
            note: Arg::Text(Box::from("via first")),
        }]);

    let rendered = shown(&db, &[diag]);
    assert_eq!(rendered.len(), 1);
    let name_start = src.find("first").unwrap() as u32;
    let name_range = name_start..name_start + 5;
    assert_eq!(
        rendered[0].chain,
        vec![ShownLink {
            at: (String::from("lib/chain.lr"), Some(name_range)),
            text: Some(String::from("first")),
            note: String::from("via first"),
        }]
    );
}
