//! The types that stand outside a parameter list: the record a `session` names, the interface
//! and the type of an `impl`'s head, a function type inside another type, a nested function's
//! clause, a timer's binding (Compiler → 10. The front end → Bodies, "What becomes a body":
//! "the record a `session` names, the interface and the type an `impl`'s head names … an
//! unknown type is reported once, at the type"). Each file below is resolved whole, every
//! declaration's two bodies, so an error reported twice, or by a second declaration, shows.

use laros_diagnostics::{
    Code, Message, NoteId,
    messages::{F034, S065},
};
use laros_hir::{BodyOwner, BodySourceMap, FileKind, classify_file_kind, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
    resolve_signature_alone,
};
use crate::resolve::{full, resolve_first_signature};
use crate::same_lines::assert_same_lines;
use crate::{fp, said, shown_errors, syntax_range};

/// An error as a reader sees it: its code, the bytes it's at, its message and its fix.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Reported {
    code: Code,
    at: std::ops::Range<usize>,
    message: String,
    fix: String,
}

impl Reported {
    /// This one with the quick fix `edit`, as [`crate::quick_fix`] writes it.
    fn fixed(mut self, edit: &str) -> Self {
        self.fix = format!("{}\n[quick fix, {edit}]", self.fix);
        self
    }

    /// One that says `message`, for a test that gives the rest.
    fn saying(message: impl Into<Message>) -> Self {
        let (code, message, fix) = said(message);
        Self {
            code,
            message,
            fix,
            at: 0..0,
        }
    }
}

/// Every error of the file `src`: its syntax's, then each declaration's in written order, an
/// `impl`'s functions after it, its signature body's before its block body's.
fn reported(path: &str, src: &str) -> Vec<Reported> {
    let path = fp(path);
    let parsed = parse_file(&path, src);
    let mut found: Vec<Reported> = shown_errors(&parsed)
        .iter()
        .map(|d| Reported {
            code: d.code(),
            at: syntax_range(d).into(),
            message: d.message.text(&parsed),
            fix: d.message.help(&parsed),
        })
        .collect();
    let kind = classify_file_kind(&path).kind;
    let (tree, map) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) =
        resolve_scope_among(&path, kind, &tree, std::slice::from_ref(&path), |_| None);
    assert_eq!(scope_errors, [], "{src}");
    for item in tree.all_items() {
        let decl = map.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
        let owner = BodyOwner::cast(decl).expect("a declaration");
        let (signature, signature_map) = lower_signature_alone(&owner);
        let (block, block_map) = lower_body_alone(&owner);
        assert_eq!(signature.diagnostics, [], "{src}");
        assert_eq!(block.diagnostics, [], "{src}");
        let mut add = |res, map: &BodySourceMap| {
            for (code, at, message, fix, _) in full(res) {
                let range = map
                    .node_range(&parsed.syntax(), at.to_body_node())
                    .unwrap_or_else(|| panic!("{at:?} places nowhere in {src}"));
                found.push(Reported {
                    code,
                    at: range.into(),
                    message,
                    fix,
                });
            }
        };
        let resolved = resolve_signature_alone(&item.key, kind, &signature, &scope);
        add(&resolved, &signature_map);
        add(
            &resolve_body_alone(&item.key, kind, &block, &scope),
            &block_map,
        );
    }
    found
}

/// The bytes of the `nth` `name` of `src`.
fn at(src: &str, name: &str, nth: usize) -> std::ops::Range<usize> {
    let start = src
        .match_indices(name)
        .nth(nth)
        .unwrap_or_else(|| panic!("`{name}` #{nth} not in {src}"))
        .0;
    start..start + name.len()
}

/// The unknown type `name`, at its `nth` place in `src`, with the nearest name offered for it.
fn no_type(src: &str, name: &str, nth: usize, near: Option<&str>) -> Reported {
    Reported {
        at: at(src, name, nth),
        ..match near {
            Some(near) => {
                Reported::saying(F034::Near { name, near }).fixed(&format!("not safe: `{near}`"))
            }
            None => Reported::saying(F034::Unknown { name }),
        }
    }
}

/// `src` below a record `Order`, which `Ordr` is one letter from.
fn beside_order(src: &str) -> String {
    format!("record Order {{ number id }}\n{src}")
}

#[test]
fn a_sessions_record_is_reported_at_its_name_when_nothing_declares_it() {
    let session = |record: &str| {
        format!("@maxAge(30d, renew: 1d)\nsession {record}\nrecord SessionData {{ string id }}\n")
    };
    let misspelled = session("SessionDat");
    assert_eq!(
        reported("lib/a.server.lr", &misspelled),
        [no_type(&misspelled, "SessionDat", 0, Some("SessionData"))]
    );
    assert_eq!(reported("lib/a.server.lr", &session("SessionData")), []);
}

/// The `impl`'s head alone: its function's body names nothing of it.
#[test]
fn an_impls_type_is_reported_once_at_the_head() {
    let src = beside_order("impl Ordr { function number a() { return 1 } }\n");
    assert_eq!(
        reported("lib/a.lr", &src),
        [no_type(&src, "Ordr", 0, Some("Order"))]
    );
}

#[test]
fn an_impls_interface_and_its_type_are_each_reported_at_their_own_name() {
    let src = beside_order(concat!(
        "interface Shape { function number a() }\n",
        "impl Shpe for Ordr { function number a() { return 1 } }\n",
    ));
    assert_eq!(
        reported("lib/a.lr", &src),
        [
            no_type(&src, "Shpe", 0, Some("Shape")),
            no_type(&src, "Ordr", 0, Some("Order")),
        ]
    );
}

#[test]
fn two_impls_of_one_unknown_type_are_reported_at_each_head() {
    let src = beside_order("impl Ordr { }\nimpl Ordr { }\n");
    assert_eq!(
        reported("lib/a.lr", &src),
        [
            no_type(&src, "Ordr", 0, Some("Order")),
            no_type(&src, "Ordr", 1, Some("Order")),
        ]
    );
}

/// A dotted type is a package's, read through a name an import brings in, so its first part is
/// what's unknown, whatever its last part is called.
#[test]
fn an_impls_dotted_type_is_reported_at_the_module_no_import_brings_in() {
    let src = beside_order("impl Strip.Order { }\n");
    let whole = concat!(
        "[Impl(ImplKey { target_type: Name(\"Strip . Order\"), interface_name: None })",
        " signature type 0 to part 1]"
    );
    assert_eq!(
        reported("lib/a.lr", &src),
        [Reported {
            at: at(&src, "Strip", 0),
            ..Reported::saying(F034::NothingImported { name: "Strip" })
                .fixed(&format!("not safe: `Order` Replace {whole}"))
        }]
    );
}

/// A record's type parameter is in scope in that record alone, so `T` in an `impl`'s head is a
/// type like any other, declared nowhere.
#[test]
fn a_records_type_parameter_is_unknown_in_an_impls_head() {
    let src = "record Page<T> { T first }\nimpl Comparable for T { }\n";
    let expected = Reported {
        at: at(src, "T", 2),
        ..Reported::saying(F034::SingleLetter { name: "T" })
    };
    assert_eq!(reported("lib/a.lr", src), [expected]);
}

/// The missing type is the syntax's one error: name resolution adds none.
#[test]
fn an_impl_with_no_type_is_one_syntax_error() {
    let src = "impl { }\n";
    assert_eq!(
        reported("lib/a.lr", src),
        [Reported {
            at: "impl".len().."impl".len(),
            ..Reported::saying(S065::Value {
                sign: "impl",
                what: NoteId::MissingType
            })
        }]
    );
}

/// A function type inside a function type: a parameter's, a union case's field's, and a nested
/// function's parameter's.
#[test]
fn an_unknown_type_of_a_function_type_inside_another_is_reported_once() {
    for src in [
        "function void f(void each(void visit(Ordr o))) { }\n",
        "union U = Case(((Ordr) => void) => void each) | Other\n",
        "function void f() {\n  function void g(void each(void visit(Ordr o))) { }\n}\n",
    ] {
        let src = beside_order(src);
        assert_eq!(
            reported("lib/a.lr", &src),
            [no_type(&src, "Ordr", 0, Some("Order"))],
            "{src}"
        );
    }
}

#[test]
fn a_nested_functions_constraint_is_reported_once() {
    let src =
        beside_order("function void f() {\n  function void g<T>(T t) where T is Ordr { }\n}\n");
    assert_eq!(
        reported("lib/a.lr", &src),
        [no_type(&src, "Ordr", 0, Some("Order"))]
    );
}

/// `everyFrame(Duration step) { … }` with another type.
#[test]
fn a_timers_unknown_type_is_reported_once() {
    let src = beside_order("component C() {\n  everyFrame(Ordr step) { }\n  <p>a</p>\n}\n");
    assert_eq!(
        reported("components/c.component.lr", &src),
        [no_type(&src, "Ordr", 0, Some("Order"))]
    );
}

#[test]
fn an_impls_signature_body_holds_the_interface_and_the_type_of_its_head() {
    let (body, _) = resolve_first_signature(
        "lib/a.lr",
        FileKind::Ordinary,
        concat!(
            "impl Comparable for Version { function number compare(Version other) { return 1 } }\n",
            "record Version { number major }\n",
        ),
    );
    assert_same_lines!(
        body.dump(),
        concat!(
            "root: b0\n",
            "interface: t0\n",
            "declared: t1\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"Comparable\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"Version\")] }, args: [] }\n",
        )
    );
}

/// `void each(void visit(number o))` is a function type whose one parameter is a function type.
/// Each part has its id in written order, a function type's return type first: `f`'s, `each`'s and
/// `visit`'s `void`.
#[test]
fn a_function_type_inside_a_parameters_function_type_is_one_inside_the_other() {
    let (body, res) = resolve_first_signature(
        "lib/a.lr",
        FileKind::Ordinary,
        "function void f(void each(void visit(number o))) { }\n",
    );
    assert_eq!(full(&res), []);
    assert_same_lines!(
        body.dump(),
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (each): t5\n",
            "returns: t0\n",
            "locals:\n",
            "  l0: Local { name: Name(\"each\"), origin: Param }\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
            "  t2: Named { path: Path { segments: [Name(\"void\")] }, args: [] }\n",
            "  t3: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
            "  t4: Function { params: [Idx(3)], ret: Idx(2) }\n",
            "  t5: Function { params: [Idx(4)], ret: Idx(1) }\n",
        )
    );
}
