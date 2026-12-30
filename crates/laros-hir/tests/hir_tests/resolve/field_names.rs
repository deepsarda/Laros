//! A field's bare name (Language specification → Expressions → Type names as values): "There are
//! three such places: `FieldError`'s `field:` and `itemField:`, and the first argument of
//! `@field`. A bare name there is always a field's, whatever else has that name in scope." Which
//! record has the field waits for type checking (Compiler → 10. The front end → What waits for
//! type checking), so the name's resolution says just that, and no error.

use laros_hir::{Expr, Stmt};

use crate::resolve::resolve_first_item;
use crate::resolve::whole_file::{maybe_a_text, not_declared, resolve_whole_file};

/// A record with a list of records, each with a field that nothing else is named like, and a
/// `@validate` method that builds its errors.
const INVOICE: &str = "\
record Line { string item; number quantity }
record Invoice { List<Line> lines; string total }
impl Invoice {
  @validate
  function List<FieldError> check() {
    return [
      FieldError { field: total, message: \"a\" },
      FieldError { message: \"b\", itemField: quantity, item: 2, field: lines },
    ]
  }
}
union SaveError = @field(total, \"c\") Taken | NotFound
";

#[test]
fn a_bare_name_in_each_of_the_three_places_waits_for_its_record() {
    let file = resolve_whole_file("lib/invoice.lr", INVOICE);
    assert_eq!(file.errors, []);
    assert_eq!(
        file.names,
        [
            "1:15 string = std string",
            "1:28 number = std number",
            "2:18 List = std List",
            "2:23 Line = record Line",
            "2:36 string = std string",
            "3:6 Invoice = record Invoice",
            "5:12 List = std List",
            "5:17 FieldError = std FieldError",
            "7:7 FieldError = std FieldError",
            "7:27 total = a field, by the record around it",
            "8:7 FieldError = std FieldError",
            "8:45 quantity = a field, by the record around it",
            "8:71 lines = a field, by the record around it",
            "12:26 total = a field, by the record around it",
            "12:46 NotFound = std NotFound",
        ]
    );
}

/// The same places, where the names are a constant's, a function's, a parameter's and a
/// local's too. Outside the three places each name is what the scope says.
#[test]
fn a_bare_field_name_is_never_the_constant_function_parameter_or_local_of_that_name() {
    let src = "\
string total = \"0\"
function number quantity() { return 1 }
record Invoice { string total; number quantity; number due; number paid }
function List<FieldError> check(number due) {
  number paid = quantity()
  return [
    FieldError { field: total, item: paid, itemField: quantity, message: total },
    FieldError { field: due, item: due, itemField: paid, message: total },
  ]
}
union SaveError = @field(total, total) A | @field(quantity, \"b\") B
";
    let file = resolve_whole_file("lib/invoice.lr", src);
    assert_eq!(file.errors, []);
    assert_eq!(
        file.names,
        [
            "1:1 string = std string",
            "2:10 number = std number",
            "3:18 string = std string",
            "3:32 number = std number",
            "3:49 number = std number",
            "3:61 number = std number",
            "4:10 List = std List",
            "4:15 FieldError = std FieldError",
            "4:33 number = std number",
            "5:3 number = std number",
            "5:17 quantity = function quantity",
            "7:5 FieldError = std FieldError",
            "7:25 total = a field, by the record around it",
            "7:38 paid = local 5:10",
            "7:55 quantity = a field, by the record around it",
            "7:74 total = constant total",
            "8:5 FieldError = std FieldError",
            "8:25 due = a field, by the record around it",
            "8:36 due = local 4:40",
            "8:52 paid = a field, by the record around it",
            "8:67 total = constant total",
            "11:26 total = a field, by the record around it",
            "11:33 total = constant total",
            "11:51 quantity = a field, by the record around it",
        ]
    );
}

/// "**`null` means the input as a whole**" (API reference → 11.1 Forms → Field checks), so it
/// stays the value `null`: there's no name to wait for.
#[test]
fn a_null_field_is_null_and_no_name() {
    let src = "\
function FieldError f() {
  return FieldError { field: null, itemField: null, message: \"a\" }
}
";
    let file = resolve_whole_file("lib/a.lr", src);
    assert_eq!(file.errors, []);
    assert_eq!(
        file.names,
        [
            "1:10 FieldError = std FieldError",
            "2:10 FieldError = std FieldError",
        ]
    );
    let (body, resolution) =
        resolve_first_item("lib/a.lr", laros_hir::FileKind::Ordinary, src, false);
    assert_eq!(resolution.expr_resolutions.iter().count(), 0);
    let [(_, Stmt::Return(Some(built)))] = body.stmts.iter().collect::<Vec<_>>()[..] else {
        panic!("one return: {}", body.dump());
    };
    let Expr::Record { fields, .. } = &body.exprs[*built] else {
        panic!("a record literal: {}", body.dump());
    };
    let values: Vec<(&str, &Expr)> = fields
        .iter()
        .map(|(name, value)| (name.as_str(), &body.exprs[*value]))
        .collect();
    assert_eq!(
        values[..2],
        [("field", &Expr::Null), ("itemField", &Expr::Null)]
    );
}

/// Each place beside the three, where the same bare name is a value's: its own error, and
/// nothing else in the file.
#[test]
fn a_bare_name_beside_the_three_places_is_looked_up_like_any_other() {
    for (src, at) in [
        // The other fields of a `FieldError`, and the message of `@field`.
        (
            "function FieldError f() { return FieldError { field: a, item: nope, message: \"b\" } }\n",
            "1:63",
        ),
        (
            "function FieldError f() { return FieldError { field: a, message: nope } }\n",
            "1:66",
        ),
        ("union E = @field(a, nope) A\n", "1:21"),
        // A field with the name of one of the three places, in another record.
        (
            "record R { string field }\nfunction R f() { return R { field: nope } }\n",
            "2:36",
        ),
        (
            "record R { string itemField }\nfunction R f() { return R { itemField: nope } }\n",
            "2:40",
        ),
        // A `FieldError` that is the file's own.
        (
            "record FieldError { string field }\nfunction FieldError f() { return FieldError { field: nope } }\n",
            "2:54",
        ),
        // An argument with the name, and the first argument of a call and of another attribute.
        (
            "function void g(string field) { }\nfunction void f() { g(field: nope) }\n",
            "2:30",
        ),
        (
            "function void g(string field) { }\nfunction void f() { g(nope) }\n",
            "2:23",
        ),
        ("record R { @check(nope) string a }\n", "1:19"),
    ] {
        let file = resolve_whole_file("lib/a.lr", src);
        // An attribute's name isn't told as a text.
        let unknown = if src.contains('@') {
            not_declared
        } else {
            maybe_a_text
        };
        assert_eq!(file.errors, [unknown(at, "nope")], "{src}");
    }
}
