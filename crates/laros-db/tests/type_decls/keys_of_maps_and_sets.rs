//! The keys of a `Map` and the items of a `Set` that a field, a parameter or a return type writes (Language
//! specification → Types → Collections, rule 4). Those in a body are in `type_infer`.

use laros_diagnostics::messages::T011;

use crate::{RenderedDiag, file_diags_rendered, make_db};

#[test]
fn a_type_that_equality_cannot_compare_is_an_error_where_it_is_the_key_or_the_item() {
    let src = concat!(
        "record Shelf { Map<() => void, string> steps; Set<Markup> parts }\n",
        "union Drawer = Full(Set<() => void> all) | Empty\n",
        "function Map<Regex, number> count(List<Set<Regex>> rules) { return {} }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let key = |what, place, nth| {
        RenderedDiag::expected(T011::MapKey { what }, "lib/a.lr", src, place, nth)
    };
    let item = |what, place, nth| {
        RenderedDiag::expected(T011::SetItem { what }, "lib/a.lr", src, place, nth)
    };
    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            key("functions", "() => void", 0),
            item("`Markup` values", "Markup", 0),
            item("functions", "() => void", 1),
            key("`Regex` values", "Regex", 0),
            item("`Regex` values", "Regex", 1),
        ]
    );
}

#[test]
fn a_type_that_equality_compares_part_by_part_and_a_type_parameter_may_be_one() {
    let src = concat!(
        "newtype UserId(string)\n",
        "record Place { number x; number y }\n",
        "record Shelf { Map<Place, () => void> steps; Set<UserId> owners; List<() => void> undo }\n",
        "union Drawer = Full(Map<List<Place>, Markup> all) | Empty\n",
        "function Map<K, Set<V>> kept<K, V>(Map<K, V> a, Set<K> b) { return {} }\n",
        "component Row(Map<UserId, Markup> cells) { <p>@{cells.length}</p> }\n",
    );
    let db = make_db(&[("ui/a.component.lr", src)]);
    assert_eq!(file_diags_rendered(&db, "ui/a.component.lr"), vec![]);
}
