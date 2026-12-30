//! What a declaration's members may hold (Language specification → Declarations and Types): a
//! function's body, an interface's signatures, a field's parts, a parameter's attributes, and what
//! stands in a store. Each mistake is one error, and the members around it stay.

use laros_base::FilePath;
use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S100, S101, S109, S111, S112, S114, S118, S157},
};
use laros_syntax::{SyntaxKind, parse_file};

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, behind, diag};

/// `S100` at the name in `header`, all that a declaration has. The quick fix writes its braces.
fn no_body(input: &str, header: &str) -> Diag {
    let (before, _) = header.split_once('(').expect("parentheses");
    let name = before.rsplit(' ').next().unwrap_or(before);
    let whole = at(input, header, 0);
    let end = whole.start + before.len();
    let example = format!("{header} {{ … }}");
    diag(S100 { name, example }, end - name.len()..end, name)
        .safe_over(whole.end..whole.end, " { }")
}

/// The error behind the first `()`, where a `{` is missing above its lines.
pub(crate) fn no_brace_behind_parentheses(entry: Entry, input: &str) -> Diag {
    let message = S020::Bracket {
        missing: "{",
        place: NoteId::Here,
    };
    diag(message, behind(input, "()", 0), "").with_its_edit(entry, input)
}

/// The error over the attributes `written` before a parameter. The quick fix takes them out, with the blank
/// behind them.
pub(crate) fn no_attribute(input: &str, written: &str) -> Diag {
    let at = at(input, written, 0);
    let with_blank = at.start..at.end + 1;
    diag(S020::AttributeOnAParameter {}, at, written).not_safe_over(with_blank, "")
}

/// A file of the library says with `@plain` that an argument takes no personal data (Language specification → Types →
/// Labels). In a project it would do nothing, so it's the same mistake there as any other attribute on a parameter.
#[test]
fn a_parameter_has_a_mark_only_in_a_file_of_the_library() {
    let input = "function T orBug<T>(T? value, @plain string reason) {}\n";
    let in_a_project = assert_errors(Entry::File, input, &[no_attribute(input, "@plain")]);
    let path = FilePath::new(".laros/std/nullable.lr").expect("a path of the library");
    let in_the_library = parse_file(&path, input);
    assert_eq!(in_the_library.errors(), []);
    assert_eq!(in_the_library.syntax().text().to_string(), input);
    let trees = [in_the_library.syntax(), in_a_project.root()];
    let [here, there] = trees.map(|root| format!("{root:#?}"));
    assert_eq!(here, there, "the attribute is in the tree of both");
    assert_eq!(in_a_project.count(SyntaxKind::ATTRIBUTE), 1);
}

/// A `FunctionDecl` ends in a `Block` (Declarations → Functions), so one that ends after its header
/// is one error at its name, and the declaration below it starts afresh. A component, a page and a layout
/// end in a `Body`.
#[test]
fn a_declaration_with_no_body_is_one_error_at_its_name() {
    let input = concat!(
        "function void a()\n",
        "function string b(string s)\n",
        "expose function void c() requires Viewer\n",
        "@public\n",
        "expose function void d()\n",
        "component Card(string title)\n",
        "page Home()\n",
        "layout Main(Markup children)\n",
        "function void below()\n",
        "{\n",
        "}\n",
        "function void e()\n",
    );
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            no_body(input, "function void a()"),
            no_body(input, "function string b(string s)"),
            no_body(input, "function void c() requires Viewer"),
            no_body(input, "function void d()"),
            no_body(input, "component Card(string title)"),
            no_body(input, "page Home()"),
            no_body(input, "layout Main(Markup children)"),
            no_body(input, "function void e()"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 6);
}

/// The example shows no more than the start of a header that goes over several lines.
#[test]
fn a_header_over_several_lines_with_no_body_has_a_short_example() {
    let input = "function void many(\n  number a,\n  number b,\n)\nnumber n = 1\n";
    let end = at(input, "\n)", 0).end;
    let example = "function void many(…) { … }";
    let expected = diag(
        S100 {
            name: "many",
            example,
        },
        at(input, "many", 0),
        "many",
    );
    assert_errors(Entry::File, input, &[expected.safe_over(end..end, " { }")]);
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
            .map(|name| no_body(input, &format!("function void {name}()"))),
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 9);
}

/// The `{` was left out, so the `}` is the end of the body that isn't there: "one mistake gives
/// one message". With lines of code above the `}`, only the `{` is missing.
#[test]
fn a_lone_brace_after_a_function_with_no_body_is_part_of_the_one_error() {
    let nothing_inside = [
        "function void f()\n}\nfunction void g() { }\n",
        "store S {\n  function void f()\n  }\n  function void g() { }\n}\nnumber n = 1\n",
    ];
    for input in nothing_inside {
        let checked = assert_errors(Entry::File, input, &[no_body(input, "function void f()")]);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2, "{input}");
    }
    let input = "function void f()\n  log.info(\"a\")\n}\nfunction void g() { }\n";
    let expected = [no_brace_behind_parentheses(Entry::File, input)];
    let checked = assert_errors(Entry::File, input, &expected);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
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
fn a_field_with_a_part_it_cant_have_is_one_error() {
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
    let no_default = |kind: &str, default: &str| {
        let text = at(input, default, 0);
        let with_blank = text.start - 1..text.end;
        diag(S109::Default { kind }, text, default).safe_over(with_blank, "")
    };
    let no_params = |written: &str| diag(S109::Parameters {}, at(input, written, 0), written);
    assert_parse(
        "fields_with_parts_they_cant_have",
        Entry::File,
        input,
        &[
            no_default("field of a case", "= 1"),
            no_default("parameter of a `tag`", "= \"a\""),
            no_params("void changed(number v)"),
            no_params("void named(number v)"),
            no_params("void done(number v)"),
            no_params("void saved(number v)"),
        ],
    );
}

/// Where attributes stand is Language specification → Attributes: before a declaration, a field
/// and a tag's parameter, and not before a function's, a component's, a page's or a layout's
/// parameter (`Param = Type identifier …`). The quick fix may take a check out, so it isn't safe.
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
    let attributes = ["@email", "@one @two(1)", "@slug", "@main", "@item"];
    let expected = attributes.map(|written| no_attribute(input, written));
    assert_errors(Entry::File, input, &expected);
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
        "expose function void f() requires Viewer<string>\n",
        "  uses Theme<A, B> { }\n",
        "page P() uses Mode<A> { <p>a</p> }\n",
        "session Ok\n",
        "expose function void g() requires Viewer uses Theme { }\n",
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
    let none = |error: Message, name: &str| {
        let start = at(input, &format!("{name}<T>"), 0).start + name.len();
        diag(error, start..start + 3, "<T>")
    };
    let kind = |kind: &str, name: &str| none(S114::Kind { kind }.into(), name);
    assert_parse(
        "type_parameters_where_none_go",
        Entry::File,
        input,
        &[
            kind("A page", "P"),
            kind("A layout", "L"),
            kind("A store", "S"),
            kind("A newtype", "Id"),
            kind("A tag", "Row"),
            none(S114::Impl {}.into(), "Paged"),
        ],
    );
}

/// The error at `written`, which no store holds.
fn not_in_a_store(input: &str, written: &str, message: impl Into<Message>) -> Diag {
    diag(message, at(input, written, 0), written)
}

/// `StoreDecl = "store" identifier "{" Lines( { Attribute } ( ValueDecl | FunctionDecl ) ) "}"`
/// (Declarations → Stores).
#[test]
fn what_a_store_cant_hold_is_one_error_a_line() {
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
            not_in_a_store(input, "record", S157::Declaration { word: "record" }),
            not_in_a_store(input, "union", S157::Declaration { word: "union" }),
            not_in_a_store(input, "if (n == 1) { n = 2 }", S118::ToDo {}),
            not_in_a_store(input, "</p>", S118::Tag {}),
            not_in_a_store(input, "ref", S118::Effect { word: "ref" }),
            not_in_a_store(input, "mount", S118::Effect { word: "mount" }),
            not_in_a_store(input, "effect", S118::Effect { word: "effect" }),
            // `n = 3` has the same error from name lookup, which knows that there's an `n`.
            not_in_a_store(input, "log.info(\"a\")", S118::ToDo {}),
            not_in_a_store(input, "<p>a</p>", S118::Tag {}),
            not_in_a_store(input, "return 1", S118::ToDo {}),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// Whether `count = 0` lacks its type or gives a variable a new value is for name lookup to say, so the
/// parser keeps it as the statement it is (`values_directly_in_a_store`, in the name errors of `laros-db`).
#[test]
fn a_value_given_directly_in_a_store_has_no_error_from_the_parser() {
    assert_parse(
        "a_value_given_directly_in_a_store",
        Entry::File,
        "store Cart {\n  count = 0\n  mut number total = 0\n  total = 5\n  function void f() { total = 1 }\n}\n",
        &[],
    );
}

/// "A file is its imports, then its declarations and setup statements", so an import goes to the
/// top of the file, and no function can hold one.
#[test]
fn an_import_in_a_store_is_one_error_at_its_word() {
    let input = "store S {\n  import { b } from \"y\"\n  number n = 1\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[not_in_a_store(input, "import", S157::Import {})],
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
            not_in_a_store(input, "record", S157::Declaration { word: "record" }),
            not_in_a_store(input, "if (n == 1) { }", S118::ToDo {}),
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
