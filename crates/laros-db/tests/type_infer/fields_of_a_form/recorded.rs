//! What type checking keeps of a field for the code that's made from it: which field of the record it is, and where its
//! value is read, so that the other places get the field itself.

use std::cmp::Reverse;

use laros_db::DbLocate;
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Locate};
use laros_types::MemberRef;

use crate::{infer_named, item_key, make_db};

const PATH: &str = "ui/edit.component.lr";

const SOURCE: &str = "\
record Input { string title; PlainDate day }
function void save(Input input) {}
component TextField(Field<string> field) { <input field=@{field} /> }

component Edit(Draft<Input> draft) {
  Form<Input, void, never> form = formFor(save)
  derived string title = form.title
  derived number length = form.title.length
  derived boolean edited = form.day.edited
  <TextField field=@{form.title} />
  <TextField field=@{draft.title} />
  <p>@{draft.day?.year ?? nothing}</p>
  <button on:click=@{() => form.day = null}>No day</button>
}
";

#[test]
fn each_field_is_one_of_its_record_and_is_marked_where_its_value_is_read() {
    let db = make_db(&[(PATH, SOURCE)]);
    let result = infer_named(&db, PATH, "Edit");
    assert_eq!(result.diagnostics, []);
    let types = &result.block;

    let members = types.members.iter().map(|(id, member)| {
        let (kind, owner, index) = if let MemberRef::Field { owner, index } = member {
            ("a member", owner, index)
        } else if let MemberRef::FormField { owner, index } = member {
            ("a field", owner, index)
        } else if let MemberRef::StdMember { key, .. } = member {
            return (*id, format!("a function of {}", key.file));
        } else {
            panic!("{member:?}")
        };
        (*id, format!("{kind} of {}, number {index}", owner.name()))
    });
    let reads = types.field_reads.iter();
    let reads = reads.map(|id| (*id, "its value is read".to_owned()));

    let locate = DbLocate::new(&db);
    let mut kept: Vec<_> = members
        .chain(reads)
        .map(|(id, says)| {
            let body = BodyRef {
                item: item_key(&db, PATH, "Edit"),
                part: BodyPart::Block,
            };
            let node = BodyNode::Expr(id.into_raw());
            let range = locate.range(&Anchor::Body { body, node });
            let range = range.expect("a place");
            (usize::from(range.start())..usize::from(range.end()), says)
        })
        .collect();
    kept.sort_by_key(|(place, says)| (place.end, Reverse(place.start), says.clone()));
    let kept: Vec<String> = kept
        .into_iter()
        .map(|(place, says)| format!("{}: {says}", &SOURCE[place]))
        .collect();
    assert_eq!(
        kept,
        [
            "formFor: a function of .laros/std/Task.lr",
            "form.title: a field of Input, number 0",
            "form.title: its value is read",
            "form.title: a field of Input, number 0",
            "form.title: its value is read",
            "form.title.length: a member of string, number 0",
            "form.day: a field of Input, number 1",
            "form.day.edited: a member of Field, number 1",
            // The two components get the field itself.
            "form.title: a field of Input, number 0",
            "draft.title: a field of Input, number 0",
            "draft.day: a field of Input, number 1",
            "draft.day: its value is read",
            "draft.day?.year: a member of PlainDate, number 0",
            // What's assigned has the type of the value, too.
            "form.day: a field of Input, number 1",
            "form.day: its value is read",
        ]
    );
}
