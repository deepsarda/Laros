//! "Nothing is taken apart where it's declared. A `{ title }` or `[a, b]` in a parameter's place,
//! in a function, a component or a lambda, is one error …. The names in it count as declared, so
//! their uses give no error of their own" (Language specification → Declarations → The order of
//! parts). They count where a parameter would: in the function or the lambda, and nowhere after. The
//! parameter keeps its place, and holds them (Compiler → 10. The front end → Bodies).

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_body, lower_item_tree};
use laros_syntax::parse_file;

use super::marked::{Shown, errors, unmarked};
use super::whole_file::{Found, not_declared, resolve_whole_file};
use crate::{fp, shown_codes};

const READ_FIELDS: &str = "Write a type and a name, like `Point point`, and read its fields in \
                           the body, like `point.x`.";
const READ_ITEMS: &str = "Write a type and a name, like `List<string> items`, and read its items \
                          in the body, like `items[0]`.";

/// The errors of `src` are those of `marked`: at each place that opens with a `{` or a `[`, the one
/// about a parameter taken apart, and at each name, that it isn't declared.
#[track_caller]
fn assert_apart_and_unknown(path: &str, marked: &str) {
    let (src, places) = unmarked(marked);
    let (parts, names): (Vec<_>, Vec<_>) = places
        .into_iter()
        .partition(|at| src[at.clone()].starts_with(['{', '[']));
    let apart = parts.into_iter().map(|at| {
        let written = &src[at.clone()];
        let message =
            format!("`{written}` can't stand in for a parameter, which is a type and a name");
        let fix = if written.starts_with('{') {
            READ_FIELDS
        } else {
            READ_ITEMS
        };
        (Code::S108, at, message, String::from(fix))
    });
    let unknown = names.into_iter().map(|at| {
        let message = format!("`{}` isn't declared", &src[at.clone()]);
        let fix = String::from("Check the spelling, or declare or import it.");
        (Code::F007, at, message, fix)
    });
    let expected: Vec<Shown> = apart.chain(unknown).collect();
    assert_eq!(errors(path, &src), expected, "{src}");
}

/// Each function and each lambda has the names of its own parameters, on the parameter that takes
/// them apart.
#[test]
fn a_body_keeps_the_names_that_each_parameter_of_a_function_and_a_lambda_in_it_takes_apart() {
    let src = concat!(
        "function void f() {\n",
        "  function number g({ id, n: size }) { return id }\n",
        "  keep(({ id }) => id, (Row r) => r)\n",
        "}\n",
    );
    let body = r#"root: b3
locals:
  l0: Local { name: Name("g"), origin: Function }
  l1: Local { name: Name(<missing>), origin: LostParam { names: [Name("id"), Name("size")] } }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("id")] } }
  l3: Local { name: Name("r"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
  b1: Block { stmts: [Idx(2)], role: Lambda }
  b2: Block { stmts: [Idx(3)], role: Lambda }
  b3: Block { stmts: [Idx(1), Idx(4)], role: Unused }
stmts:
  s0: Return(Some(Idx(0)))
  s1: Function(Idx(0))
  s2: Expr(Idx(2))
  s3: Expr(Idx(4))
  s4: Expr(Idx(6))
exprs:
  e0: Path(Path { segments: [Name("id")] })
  e1: Path(Path { segments: [Name("keep")] })
  e2: Path(Path { segments: [Name("id")] })
  e3: Lambda(Idx(1))
  e4: Path(Path { segments: [Name("r")] })
  e5: Lambda(Idx(2))
  e6: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(3) }, CallArg { name: None, value: Idx(5) }] }
types:
  t0: Named { path: Path { segments: [Name("number")] }, args: [] }
  t1: Missing
  t2: Missing
  t3: Named { path: Path { segments: [Name("Row")] }, args: [] }
inner:
  in0: InnerBody { name: Some(Name("g")), local: Some(Idx(0)), origin: NestedFunction { is_void: false }, type_params: [], params: [(Idx(1), Idx(1))], return_type: Some(Idx(0)), clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }
  in1: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [(Idx(2), Idx(2))], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(1) }
  in2: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [(Idx(3), Idx(3))], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(2) }
"#;
    let file = fp("lib/a.lr");
    let parsed = parse_file(&file, src);
    let codes = shown_codes(&parsed);
    assert_eq!(codes, [Code::S108, Code::S108]);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    assert_eq!(lower_body(&owner).0.dump(), body);
}

#[test]
fn the_names_of_each_way_to_take_a_parameter_apart_are_declared_in_its_code() {
    for (params, value) in [
        ("«{ id }»", "id"),
        ("«{ id, title }»", "[id, title]"),
        ("«{ id: key }»", "key"),
        ("«{ id = 1 }»", "id"),
        ("«{ id, ...rest }»", "[id, rest]"),
        ("«{ id }: Props»", "id"),
        ("«[a, b]»", "[a, b]"),
        ("number n, «{ id }»", "[n, id]"),
        ("«{ id }»,\n«[a]»", "[id, a]"),
    ] {
        for src in [
            format!("function void f({params}) {{ log.info({value}) }}\n"),
            format!("function void f() {{ function void g({params}) {{ log.info({value}) }} }}\n"),
            format!("function void f() {{ log.info(({params}) => {value}) }}\n"),
            format!("function void f() {{ log.info(({params}) => {{ log.info({value}) }}) }}\n"),
        ] {
            assert_apart_and_unknown("lib/a.lr", &src);
        }
    }
}

/// A component's names are its props, so its advice is a parameter for each.
#[test]
fn the_props_a_component_takes_apart_are_declared_in_its_markup() {
    let (src, places) = unmarked("component C(«{ title }») { <p>@{title}</p> }\n");
    let message = "`{ title }` can't stand in for a parameter, which is a type and a name";
    let fix = "Write a parameter for each prop, like `component C(string title)`.";
    let expected: Vec<Shown> = places
        .into_iter()
        .map(|at| (Code::S108, at, message.to_owned(), fix.to_owned()))
        .collect();
    assert_eq!(expected.len(), 1);
    assert_eq!(errors("lib/c.component.lr", &src), expected);
}

/// A lambda and a function further inside see the names too, and so does the default of a
/// parameter after them.
#[test]
fn all_the_code_in_a_function_sees_the_names_its_parameters_take_apart() {
    assert_apart_and_unknown(
        "lib/a.lr",
        concat!(
            "function void f() {\n",
            "  function void g(«{ id }», number n = id) {\n",
            "    if (id == n) { log.info(id) }\n",
            "    log.info((number k) => id + k)\n",
            "    function void h() { log.info(id, «wrong») }\n",
            "  }\n",
            "}\n",
        ),
    );
}

/// The names of one lambda are no other's. Where two of the same name stand in one another, the
/// outer's go on after the inner ends.
#[test]
fn a_name_taken_apart_is_unknown_after_its_function_or_lambda_ends() {
    assert_apart_and_unknown(
        "lib/a.lr",
        concat!(
            "function void f() {\n",
            "  log.info(«id», («{ id }») => id, «id», (number k) => «id»,\n",
            "    («{ key }») => «id»)\n",
            "  function void g(«{ size }») { log.info(size) }\n",
            "  log.info(«size»)\n",
            "  log.info((«{ row }») => [\n",
            "    («{ row }») => row, row], «row»)\n",
            "}\n",
        ),
    );
}

/// `titel` is near `title`, which will be there once the parameter is written as its error says.
#[test]
fn a_misspelled_use_of_a_name_taken_apart_offers_the_name() {
    let (src, places) =
        unmarked("function void f() { log.info((«{ title }») => «titel», «titel») }\n");
    let [parts, inside, after] = &places[..] else {
        panic!("three places")
    };
    let unknown = |at: &std::ops::Range<usize>, fix: &str| {
        let message = String::from("`titel` isn't declared");
        (Code::F007, at.clone(), message, String::from(fix))
    };
    let apart = "`{ title }` can't stand in for a parameter, which is a type and a name";
    let expected = [
        (
            Code::S108,
            parts.clone(),
            String::from(apart),
            String::from(READ_FIELDS),
        ),
        unknown(
            inside,
            "Check the spelling, or declare or import it. Did you mean `title`?",
        ),
        unknown(after, "Check the spelling, or declare or import it."),
    ];
    assert_eq!(errors("lib/a.lr", &src), expected);
}

/// The one error of the parameter `text`, taken apart at `at`.
fn taken_apart(at: &str, text: &str) -> Found {
    Found {
        code: Code::S108,
        at: String::from(at),
        text: String::from(text),
        message: format!("`{text}` can't stand in for a parameter, which is a type and a name"),
        fix: String::from(READ_FIELDS),
    }
}

/// A declaration's own lost parameter is in both its bodies, so its names are no second error in its
/// attributes and its defaults either, and the parameter after it is still the one its name means.
#[test]
fn the_names_a_declarations_own_parameter_takes_apart_are_declared_in_its_signature_too() {
    let src = concat!(
        "tag Rows(string id)\n",
        "@reads(Rows(id: id))\n",
        "function void f({ id }: Props, number n = id) {\n",
        "  log.info(id, n, wrong)\n",
        "}\n",
    );
    let file = resolve_whole_file("lib/a.lr", src);
    assert_eq!(
        file.errors,
        [
            taken_apart("3:17", "{ id }: Props"),
            not_declared("4:19", "wrong"),
        ]
    );
    assert_eq!(
        file.names,
        [
            "1:10 string = std string",
            "2:8 Rows = tag Rows",
            "2:17 id = unknown",
            "3:10 void = std void",
            "3:32 number = std number",
            "3:43 id = unknown",
            "4:3 log = std log",
            "4:12 id = unknown",
            "4:16 n = local 3:39",
            "4:19 wrong = unknown",
        ]
    );

    let without = src.replace("{ id }: Props, ", "");
    let file = resolve_whole_file("lib/a.lr", &without);
    assert_eq!(
        file.errors,
        [
            not_declared("2:17", "id"),
            not_declared("3:28", "id"),
            not_declared("4:12", "id"),
            not_declared("4:19", "wrong"),
        ]
    );
}

/// The names of a method's parameter are no other method's.
#[test]
fn the_names_a_methods_parameter_takes_apart_are_declared_in_that_method_alone() {
    let src = concat!(
        "record R { string s }\n",
        "impl R {\n",
        "  function number first({ id }, number n = id) { return id + n }\n",
        "  function number last(number n = id) { return id + n }\n",
        "}\n",
    );
    let file = resolve_whole_file("lib/a.lr", src);
    assert_eq!(
        file.errors,
        [
            taken_apart("3:25", "{ id }"),
            not_declared("4:35", "id"),
            not_declared("4:48", "id"),
        ]
    );
}

/// A lost parameter says which names it takes apart, so any other name is as unknown beside it as
/// without it: "one mistake gives one message", and this one is another mistake.
#[test]
fn a_name_that_no_lost_parameter_takes_apart_is_still_an_error() {
    for (params, code) in [
        ("{ id }", Code::S108),
        ("[a]", Code::S108),
        ("{ }", Code::S108),
        ("...rest", Code::S068),
    ] {
        let head = format!("function void f({params}, number n) {{ ");
        let src = format!("{head}log.info(wrong) }}\n");
        let found = errors("lib/a.lr", &src);
        let [lost, unknown] = found.as_slice() else {
            panic!("two errors in {src}, not {found:?}");
        };
        assert_eq!((lost.0, lost.1.start), (code, 16), "{src}");
        let at = head.len() + "log.info(".len();
        let expected: Shown = (
            Code::F007,
            at..at + "wrong".len(),
            String::from("`wrong` isn't declared"),
            String::from("Check the spelling, or declare or import it."),
        );
        assert_eq!(*unknown, expected, "{src}");
    }
}
