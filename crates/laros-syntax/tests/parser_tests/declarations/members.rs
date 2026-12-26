//! What a declaration's members may hold (Language specification → Declarations and Types): a
//! function's body, an interface's signatures, a field's parts, a parameter's attributes, and what
//! stands in a store. Each mistake is one error, and the members around it stay.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S100, S101, S109, S110, S111, S112, S114, S118},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// `S100` at the name of the function declared by `header`, as in `function void save`.
fn no_body(input: &str, header: &str) -> Diag {
    let name = header.rsplit(' ').next().unwrap_or(header);
    let end = at(input, header, 0).end;
    diag(S100 { name }, end - name.len()..end, name)
}

/// A `FunctionDecl` ends in a `Block` (Declarations → Functions), so one that ends after its header
/// is one error at its name, and the declaration below it starts afresh.
#[test]
fn a_function_with_no_body_is_one_error_at_its_name() {
    let input = concat!(
        "function void a()\n",
        "function string b(string s)\n",
        "function void c() requires Viewer\n",
        "@public\n",
        "expose function void d()\n",
        "function void below()\n",
        "{\n",
        "}\n",
        "function void e()\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            no_body(input, "function void a"),
            no_body(input, "function string b"),
            no_body(input, "function void c"),
            no_body(input, "function void d"),
            no_body(input, "function void e"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 6);
}

#[test]
fn several_methods_in_a_row_with_no_body_are_one_error_each() {
    let input = concat!(
        "store S {\n",
        "  mut number n = 0\n",
        "  function void a()\n",
        "  function void b()\n",
        "  function void ok() { n = 1 }\n",
        "}\n",
        "impl R {\n",
        "  function void c()\n",
        "  function void d()\n",
        "  @validate\n",
        "  function void fine() { }\n",
        "}\n",
        "function void outer() {\n",
        "  function void e()\n",
        "  function void g()\n",
        "  save()\n",
        "}\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &["a", "b", "c", "d", "e", "g"]
            .map(|name| no_body(input, &format!("function void {name}"))),
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 9);
}

/// The `{` was left out, so the `}` is the end of the body that isn't there: "one mistake gives
/// one message".
#[test]
fn a_lone_brace_after_a_function_with_no_body_is_part_of_the_one_error() {
    for input in [
        "function void f()\n}\nfunction void g() { }\n",
        "function void f()\n  log.info(\"a\")\n}\nfunction void g() { }\n",
        "store S {\n  function void f()\n  }\n  function void g() { }\n}\nnumber n = 1\n",
    ] {
        let checked = assert_errors(Entry::File, input, &[no_body(input, "function void f")]);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2, "{input}");
    }
}

/// `FunctionSig = "function" ReturnType identifier "(" [ Params ] ")"` (Types → Interfaces), so
/// none of a function declaration's other parts goes there.
#[test]
fn what_a_signature_cant_have_is_one_error_that_names_it() {
    let input = concat!(
        "interface N {\n",
        "  function void a() { save() }\n",
        "  @pure\n",
        "  function void b()\n",
        "  function void c<T>(T x)\n",
        "  function void d() requires Viewer\n",
        "  function void e() where T is N\n",
        "  function string ok(Self other, number n = 1)\n",
        "}\n",
    );
    // Each quick fix takes its text out, with the space beside it.
    let extra = |written: &str| {
        let text = at(input, written, 0);
        let with_space = text.start - 1..text.end;
        diag(S101::AnythingElse {}, text, written).safe_over(with_space, "")
    };
    let body = at(input, "{ save() }", 0);
    let pure = at(input, "@pure\n  ", 0);
    let checked = assert_parse(
        "interface_functions_with_more_than_a_signature",
        Entry::File,
        input,
        &[
            diag(S101::Body {}, body.start..body.start + 1, "{")
                .safe_over(body.start - 1..body.end, ""),
            diag(S101::AnythingElse {}, at(input, "@pure", 0), "@pure").safe_over(pure, ""),
            diag(S101::AnythingElse {}, at(input, "<T>", 0), "<T>"),
            extra("requires Viewer"),
            extra("where T is N"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::INTERFACE_DECL), 1);
}

/// `CaseField = { Attribute } Type identifier` (Types → Unions) and `TagParam = { Attribute } Type
/// identifier` have no default value, and no field is written as a function's signature: only a
/// parameter is (`SignatureParam`, Declarations → Functions).
#[test]
fn a_field_with_a_part_it_cant_have_is_one_error_at_that_part() {
    let input = concat!(
        "union U = Circle(number radius = 1) | Rect(number width)\n",
        "tag T(string id = \"a\")\n",
        "record R { void changed(number v); string b }\n",
        "union V = One(void named(number v))\n",
        "tag W(void done(number v))\n",
        "collection P from \"x/*.md\" { string a = \"x\"; void saved(number v) }\n",
        "record Ok { (number) => void changed; number n = 1 }\n",
        "function void fine(void changed(number v), number n = 1) { }\n",
    );
    let no_default = |owner: Arg, default: &str| {
        diag(
            S109 {
                kind: owner,
                what: NoteId::ADefaultValue,
                fix: NoteId::RemoveIt.with([default]),
            },
            at(input, default, 0),
            default,
        )
    };
    let no_params = |owner: Arg, name: &str| {
        let params = "(number v)";
        let start = at(input, &format!("void {name}{params}"), 0).end - params.len();
        diag(
            S109 {
                kind: owner,
                what: NoteId::ParametersOfItsOwn,
                fix: NoteId::GiveItAFunctionType.with([format!("(number) => void {name}")]),
            },
            start..start + params.len(),
            params,
        )
    };
    assert_parse(
        "fields_with_parts_they_cant_have",
        Entry::File,
        input,
        &[
            no_default(Arg::from(NoteId::ACaseField), "= 1"),
            no_default(Arg::from(NoteId::ATagParameter), "= \"a\""),
            no_params(Arg::from(NoteId::AField), "changed"),
            no_params(Arg::from(NoteId::ACaseField), "named"),
            no_params(Arg::from(NoteId::ATagParameter), "done"),
            no_params(Arg::from(NoteId::AField), "saved"),
        ],
    );
}

/// Where attributes stand is Language specification → Attributes: before a declaration, a field
/// and a tag's parameter, and not before a function's, a component's, a page's or a layout's
/// parameter (`Param = Type identifier …`).
#[test]
fn attributes_on_a_parameter_that_takes_none_are_one_error() {
    let input = concat!(
        "function void f(@email string a, number n) { }\n",
        "component C(@one @two(1) number n = 1) { <p>a</p> }\n",
        "page P(@slug string s) { <p>a</p> }\n",
        "layout L(@main Markup children) { <main>a</main> }\n",
        "function void g() { xs.map((@item string a) => a) }\n",
        "record R { @email string a }\n",
        "union U = One(@named(\"x\") string a)\n",
        "tag T(@owner string id)\n",
        "config { env { @masked string key } }\n",
    );
    let attrs = |owner: Arg, written: &str| {
        diag(
            S110 {
                of: owner,
                attribute: written,
            },
            at(input, written, 0),
            written,
        )
    };
    assert_errors(
        Entry::File,
        input,
        &[
            attrs(Arg::from(NoteId::AFunction), "@email"),
            attrs(Arg::from(NoteId::AComponent), "@one @two(1)"),
            attrs(Arg::from(NoteId::APage), "@slug"),
            attrs(Arg::from(NoteId::ALayout), "@main"),
            attrs(Arg::from(NoteId::ALambda), "@item"),
        ],
    );
}

/// A union's case with no fields and a `tag` with no parameters are written without parentheses:
/// "a tag with no parameters is written without parentheses: `tag Catalog`" (Declarations → Other
/// declarations, rule 1), and `[ "(" List1(CaseField) ")" ]` holds one field at least.
#[test]
fn empty_parentheses_after_a_case_or_a_tag_are_one_error() {
    let input = concat!(
        "union Size = Small() | Large | One(number n)\n",
        "tag Catalog()\n",
        "tag Ok\n",
        "tag Fine(string id)\n",
        "function void f() { }\n",
    );
    let empty = |name: &str| {
        let start = at(input, &format!("{name}()"), 0).end - 2;
        diag(S111 { name }, start..start + 2, "()").safe("")
    };
    assert_parse(
        "empty_parentheses_after_a_name",
        Entry::File,
        input,
        &[empty("Small"), empty("Catalog")],
    );
}

/// `SessionDecl = "session" TypeName`, and `requires` and `uses` list names (Effects and contexts →
/// Clauses).
#[test]
fn type_arguments_where_only_a_types_name_goes_are_one_error() {
    let input = concat!(
        "session Data<string>\n",
        "function void f() requires Viewer<string>\n",
        "  uses Theme<A, B> { }\n",
        "page P() uses Mode<A> { <p>a</p> }\n",
        "session Ok\n",
        "function void g() requires Viewer uses Theme { }\n",
    );
    let arguments = |name: &str, written: &str| {
        let start = at(input, &format!("{name}{written}"), 0).start + name.len();
        diag(S112 {}, start..start + written.len(), written).safe("")
    };
    assert_parse(
        "type_arguments_after_a_plain_name",
        Entry::File,
        input,
        &[
            arguments("Data", "<string>"),
            arguments("Viewer", "<string>"),
            arguments("Theme", "<A, B>"),
            arguments("Mode", "<A>"),
        ],
    );
}

/// Types → Generics: a function, a record, a union and a component take type parameters.
#[test]
fn type_parameters_on_a_declaration_that_takes_none_are_one_error() {
    let input = concat!(
        "page P<T>() { <p>a</p> }\n",
        "layout L<T>(Markup children) { <main>a</main> }\n",
        "store S<T> { mut number n = 1 }\n",
        "newtype Id<T>(string)\n",
        "tag Row<T>(string a)\n",
        "impl Paged<T> { function void f() { } }\n",
        "record R<T> { T a }\n",
        "union U<T> = Some(T value) | None\n",
        "component C<T>(T a) { <p>a</p> }\n",
        "function void f<T>(T a) { }\n",
    );
    let none = |owner: Arg, name: &str| {
        let start = at(input, &format!("{name}<T>"), 0).start + name.len();
        diag(
            S114 {
                kind: owner,
                fix: NoteId::RemoveIt.with(["<T>"]),
            },
            start..start + 3,
            "<T>",
        )
    };
    let paged = at(input, "Paged<T>", 0);
    assert_parse(
        "type_parameters_where_none_go",
        Entry::File,
        input,
        &[
            none(Arg::from(NoteId::APage), "P"),
            none(Arg::from(NoteId::ALayout), "L"),
            none(Arg::from(NoteId::AStore), "S"),
            none(Arg::from(NoteId::ANewtype), "Id"),
            none(Arg::from(NoteId::ATag), "Row"),
            diag(
                S114 {
                    kind: NoteId::TheTypeInAnImpl,
                    fix: NoteId::WriteAGenericFunction,
                },
                paged.start + 5..paged.end,
                "<T>",
            ),
        ],
    );
}

/// `S118` over `written`, with where to move it.
fn not_in_a_store(input: &str, written: &str, fix: impl Into<Arg>) -> Diag {
    diag(
        S118 {
            found: written,
            fix,
        },
        at(input, written, 0),
        written,
    )
}

/// `StoreDecl = "store" identifier "{" Lines( { Attribute } ( ValueDecl | FunctionDecl ) ) "}"`
/// (Declarations → Stores).
#[test]
fn what_a_store_cant_hold_is_one_error_that_says_where_it_goes() {
    let input = concat!(
        "store S {\n",
        "  record R { string a }\n",
        "  mut number n = 0\n",
        "  union U = A | B\n",
        "  if (n == 1) { n = 2 }\n",
        "  </p>\n",
        "  derived number d = n\n",
        "  ref dom.HTMLElement el\n",
        "  mount Chart c = Chart()\n",
        "  effect { n = 1 }\n",
        "  n = 3\n",
        "  log.info(\"a\")\n",
        "  <p>a</p>\n",
        "  return 1\n",
        "  url mut string q = \"\"\n",
        "  local mut string l = \"\"\n",
        "  source number s = f()\n",
        "  number ok = 1\n",
        "  function void add() { n = n + 1 }\n",
        "}\n",
        "function void below() { }\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            not_in_a_store(input, "record R { string a }", NoteId::MoveOutOfTheStore),
            not_in_a_store(input, "union U = A | B", NoteId::MoveOutOfTheStore),
            not_in_a_store(input, "if (n == 1) { n = 2 }", NoteId::MoveToAStoreFunction),
            not_in_a_store(input, "</p>", NoteId::MoveToAComponent),
            not_in_a_store(input, "ref dom.HTMLElement el", NoteId::StoreHasNoMarkup),
            not_in_a_store(input, "mount Chart c = Chart()", NoteId::StoreHasNoMarkup),
            not_in_a_store(input, "effect { n = 1 }", NoteId::StoreHasNoMarkup),
            not_in_a_store(input, "n = 3", NoteId::MoveToAStoreFunction),
            not_in_a_store(input, "log.info(\"a\")", NoteId::MoveToAStoreFunction),
            not_in_a_store(input, "<p>a</p>", NoteId::MoveToAComponent),
            not_in_a_store(input, "return 1", NoteId::MoveToAStoreFunction),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// "A file is its imports, then its declarations and setup statements", so an import goes to the
/// top of the file, and no function can hold one.
#[test]
fn an_import_in_a_store_is_sent_to_the_top_of_the_file() {
    let input = "store S {\n  import { b } from \"y\"\n  number n = 1\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[not_in_a_store(
            input,
            "import { b } from \"y\"",
            NoteId::MoveToTheTopOfTheFile,
        )],
    );
}

#[test]
fn several_refused_members_of_a_store_are_one_error_each() {
    let input = concat!(
        "store S { record A { string a }; mut number n = 1\n",
        "  if (n == 1) { }; mut number m = 1 }\n",
        "number b = 1\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[
            not_in_a_store(input, "record A { string a }", NoteId::MoveOutOfTheStore),
            not_in_a_store(input, "if (n == 1) { }", NoteId::MoveToAStoreFunction),
        ],
    );
}

/// `EnvBlock = "env" "{" Lines(EnvDecl) "}"` and `SettingBlock = identifier "{" Fields(ConfigEntry)
/// "}"`: both lists may be empty.
#[test]
fn blocks_of_the_config_with_nothing_in_them_are_valid() {
    let input = "config {\n  env { }\n  cookies { }\n}\nrecord R { string s }\n";
    assert_parse(
        "config_blocks_with_nothing_in_them",
        Entry::File,
        input,
        &[],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_members() {
    for (name, entry, input) in [
        (
            "function_with_only_a_closing_brace",
            Entry::File,
            "function void f()\n}\nfunction void g() { }\n",
        ),
        (
            "function_with_a_body_and_only_a_closing_brace",
            Entry::File,
            "function void f()\n  log.info(\"a\")\n}\nfunction void g() { }\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
