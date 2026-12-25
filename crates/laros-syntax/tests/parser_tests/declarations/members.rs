//! What a declaration's members may hold (Language specification → Declarations and Types): a
//! function's body, an interface's signatures, a field's parts, a parameter's attributes, and what
//! stands in a store. Each mistake is one error, and the members around it stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// `S100` at the name of the function declared by `header`, as in `function void save`.
fn no_body(input: &str, header: &str) -> Diag {
    let name = header.rsplit(' ').next().unwrap_or(header);
    let end = at(input, header, 0).end;
    diag(
        Code::S100,
        end - name.len()..end,
        name,
        &format!("`{name}` has no body"),
        "Write its body after its header, between `{` and `}`.",
    )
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
    let checked = assert_parse(
        "functions_with_no_body",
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
    let checked = assert_parse(
        "methods_with_no_body",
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
    for (name, input) in [
        (
            "function_with_only_a_closing_brace",
            "function void f()\n}\nfunction void g() { }\n",
        ),
        (
            "function_with_a_body_and_only_a_closing_brace",
            "function void f()\n  log.info(\"a\")\n}\nfunction void g() { }\n",
        ),
        (
            "method_with_only_a_closing_brace",
            "store S {\n  function void f()\n  }\n  function void g() { }\n}\nnumber n = 1\n",
        ),
    ] {
        let checked = assert_parse(
            name,
            Entry::File,
            input,
            &[no_body(input, "function void f")],
        );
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
    let extra = |written: &str, what: &str| {
        diag(
            Code::S101,
            at(input, written, 0),
            written,
            &format!("a function in an interface is a signature, so it can't have {what}"),
            "Write only `function`, its return type, its name and its parameters.",
        )
    };
    let body = at(input, "{ save() }", 0);
    let checked = assert_parse(
        "interface_functions_with_more_than_a_signature",
        Entry::File,
        input,
        &[
            diag(
                Code::S101,
                body.start..body.start + 1,
                "{",
                "a function in an interface is a signature, so it can't have a body",
                "Write only `function`, its return type, its name and its parameters.",
            ),
            extra("@pure", "an attribute"),
            extra("<T>", "type parameters"),
            extra("requires Viewer", "a clause"),
            extra("where T is N", "a clause"),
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
    let no_default = |owner: &str, default: &str| {
        diag(
            Code::S109,
            at(input, default, 0),
            default,
            &format!("{owner} is a type and a name, so it can't have a default value"),
            &format!("Remove `{default}`."),
        )
    };
    let no_params = |owner: &str, name: &str| {
        let params = "(number v)";
        let start = at(input, &format!("void {name}{params}"), 0).end - params.len();
        diag(
            Code::S109,
            start..start + params.len(),
            params,
            &format!("{owner} is a type and a name, so it can't have parameters of its own"),
            &format!("Give it a function type, like `(number) => void {name}`."),
        )
    };
    let case_field = "a field of a union's case";
    let tag_param = "a tag's parameter";
    assert_parse(
        "fields_with_parts_they_cant_have",
        Entry::File,
        input,
        &[
            no_default(case_field, "= 1"),
            no_default(tag_param, "= \"a\""),
            no_params("a field", "changed"),
            no_params(case_field, "named"),
            no_params(tag_param, "done"),
            no_params("a field", "saved"),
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
    let attrs = |owner: &str, written: &str| {
        diag(
            Code::S110,
            at(input, written, 0),
            written,
            &format!("a parameter of {owner} takes no attributes"),
            &format!(
                "Remove `{written}`. A record's fields take attributes, so a record can hold a \
                 value that needs one."
            ),
        )
    };
    assert_parse(
        "attributes_on_parameters",
        Entry::File,
        input,
        &[
            attrs("a function", "@email"),
            attrs("a component", "@one @two(1)"),
            attrs("a page", "@slug"),
            attrs("a layout", "@main"),
            attrs("a lambda", "@item"),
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
        diag(
            Code::S111,
            start..start + 2,
            "()",
            &format!("the parentheses of `{name}` have nothing in them"),
            &format!("Write `{name}` without them."),
        )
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
        diag(
            Code::S112,
            start..start + written.len(),
            written,
            &format!("only a type's name goes here, so `{written}` can't follow it"),
            &format!("Write `{name}` alone."),
        )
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
    let none = |owner: &str, name: &str| {
        let start = at(input, &format!("{name}<T>"), 0).start + name.len();
        diag(
            Code::S114,
            start..start + 3,
            "<T>",
            &format!("{owner} takes no type parameters"),
            "Remove `<T>`.",
        )
    };
    let paged = at(input, "Paged<T>", 0);
    assert_parse(
        "type_parameters_where_none_go",
        Entry::File,
        input,
        &[
            none("a page", "P"),
            none("a layout", "L"),
            none("a store", "S"),
            none("a newtype", "Id"),
            none("a tag", "Row"),
            diag(
                Code::S114,
                paged.start + 5..paged.end,
                "<T>",
                "the type in an `impl` takes no type parameters",
                "Write a generic function instead, like `function boolean isEmpty<T>(Paged<T> \
                 page)`.",
            ),
        ],
    );
}

/// `S118` over `written`, with where to move it.
fn not_in_a_store(input: &str, written: &str, fix: &str) -> Diag {
    diag(
        Code::S118,
        at(input, written, 0),
        written,
        &format!("a store holds values and functions, so `{written}` can't stand in it"),
        fix,
    )
}

const TO_THE_TOP_LEVEL: &str = "Move it out of the store, to the top level of the file.";
const TO_A_FUNCTION: &str = "Move it into a function of the store.";
const TO_A_COMPONENT: &str = "Move it into a component, whose body holds markup.";
const NEEDS_MARKUP: &str = "Move it into a component: `ref`, `mount` and `effect` need markup of \
                            their own, and a store has none.";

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
    let checked = assert_parse(
        "store_with_lines_it_cant_hold",
        Entry::File,
        input,
        &[
            not_in_a_store(input, "record R { string a }", TO_THE_TOP_LEVEL),
            not_in_a_store(input, "union U = A | B", TO_THE_TOP_LEVEL),
            not_in_a_store(input, "if (n == 1) { n = 2 }", TO_A_FUNCTION),
            not_in_a_store(input, "</p>", TO_A_COMPONENT),
            not_in_a_store(input, "ref dom.HTMLElement el", NEEDS_MARKUP),
            not_in_a_store(input, "mount Chart c = Chart()", NEEDS_MARKUP),
            not_in_a_store(input, "effect { n = 1 }", NEEDS_MARKUP),
            not_in_a_store(input, "n = 3", TO_A_FUNCTION),
            not_in_a_store(input, "log.info(\"a\")", TO_A_FUNCTION),
            not_in_a_store(input, "<p>a</p>", TO_A_COMPONENT),
            not_in_a_store(input, "return 1", TO_A_FUNCTION),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// "A file is its imports, then its declarations and setup statements", so an import goes to the
/// top of the file, and no function can hold one.
#[test]
fn an_import_in_a_store_is_sent_to_the_top_of_the_file() {
    let input = "store S {\n  import { b } from \"y\"\n  number n = 1\n}\n";
    assert_parse(
        "store_with_an_import",
        Entry::File,
        input,
        &[not_in_a_store(
            input,
            "import { b } from \"y\"",
            "Move it to the top of the file, above every declaration.",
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
    assert_parse(
        "store_with_refused_members",
        Entry::File,
        input,
        &[
            not_in_a_store(input, "record A { string a }", TO_THE_TOP_LEVEL),
            not_in_a_store(input, "if (n == 1) { }", TO_A_FUNCTION),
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
