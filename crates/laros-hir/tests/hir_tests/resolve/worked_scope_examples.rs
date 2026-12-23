//! The worked examples of Compiler → 10. The front end → Name resolution → Scopes inside a body
//! (the Basket scope tree and its "three more failing cases", each one error at one anchor),
//! and the errors Language specification → Declarations → Scope prints for a later name, a
//! redeclaration, an unknown name and a default that reads a later parameter or field.

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    BodyKind, BodyOwner, FileKind, ResolveAnchor, compute_body_kinds, lower_item_tree,
    lower_signature_body, resolve_file_scope, resolve_signature_body,
};
use laros_syntax::parse_file;

use crate::resolve::{Full, full, local, named_resolutions, resolve_first_item, uses};
use crate::{RelatedLocal, RelatedLocalKind, fp};

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|&(a, b)| (String::from(a), String::from(b)))
        .collect()
}

/// The Basket of the worked scope tree: the lambda in `on:click` isn't a function of the body,
/// so it doesn't see `toggle` below it, and that's the one error, at `toggle`, printing the
/// place of its declaration. `open` inside `toggle` is the body's, `lines` the parameter, `l`
/// the loop's; `.length`, `.id` and `.name` are members, which wait for type checking. The
/// component is the spec's, with the `Line` record it reads declared below it.
#[test]
fn the_basket_lambda_calling_a_body_function_declared_below_is_its_one_error() {
    let src = concat!(
        "component Basket(List<Line> lines) {\n",
        "  mut boolean open = false\n",
        "  number count = lines.length\n",
        "  <button on:click=@{() => toggle()}>Basket (@{count})</button>\n",
        "  function void toggle() { open = !open }\n",
        "  if (open) {\n",
        "    for (Line l of lines; key l.id) {\n",
        "      <p>@{l.name}</p>\n",
        "    }\n",
        "  }\n",
        "}\n",
        "record Line { string id; string name }\n",
    );
    let (body, res) = resolve_first_item(
        "components/basket.component.lr",
        FileKind::Component,
        src,
        false,
    );
    let toggle = local(&body, "toggle");
    assert_eq!(
        full(&res),
        vec![(
            Code::F006,
            ResolveAnchor::Expr(uses(&body, "toggle")[0]),
            format!(
                "`toggle` isn't declared yet: it's declared below, at [Basket block local {}]",
                toggle.into_raw()
            ),
            String::from("Move its declaration above this line."),
            Some(RelatedLocal {
                local: toggle,
                kind: RelatedLocalKind::DeclaredBelow,
            }),
        )]
    );
    let lines = local(&body, "lines").into_raw();
    let open = local(&body, "open").into_raw();
    let count = local(&body, "count").into_raw();
    let l = local(&body, "l").into_raw();
    assert_eq!(
        named_resolutions(&body, &res),
        pairs(&[
            ("lines", &format!("local lines#{lines}")),
            ("toggle", &format!("local toggle#{}", toggle.into_raw())),
            ("count", &format!("local count#{count}")),
            ("open", &format!("local open#{open}")),
            ("open", &format!("local open#{open}")),
            ("open", &format!("local open#{open}")),
            ("lines", &format!("local lines#{lines}")),
            ("l", &format!("local l#{l}")),
            ("l", &format!("local l#{l}")),
        ])
    );
}

/// A local named like a module: `format` resolves to the local, and the resolver records that
/// it took a module's name, for type checking's message at `format.date`. Nothing is reported
/// here.
#[test]
fn a_local_named_like_a_module_resolves_to_the_local_and_is_recorded() {
    let src = concat!(
        "function string f(Instant d) {\n",
        "  string format = \"short\"\n",
        "  return format.date(d)\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/notes.lr", FileKind::Ordinary, src, false);
    let format = local(&body, "format");
    assert_eq!(full(&res), Vec::<Full>::new());
    assert_eq!(
        res.shadowed_std_modules.iter().collect::<Vec<_>>(),
        vec![(format, &Name::new("format"))]
    );
}

/// A replaced JavaScript name: `Math` resolves to nothing, and the one error is the replaced
/// built-ins table's message, which names `math.max`.
#[test]
fn a_replaced_javascript_member_call_names_the_laros_member() {
    let src = "function number f(number a, number b) { return Math.max(a, b) }\n";
    let (body, res) = resolve_first_item("lib/max.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        vec![(
            Code::F008,
            ResolveAnchor::Expr(uses(&body, "Math")[0]),
            String::from("Laros has no `Math`"),
            String::from("Use `math.max`."),
            None,
        )]
    );
}

/// A name declared twice: the local's declaration walks out, meets the parameter, and gives
/// the redeclaration error at the local, naming the parameter ("`title` is already declared:
/// it's a parameter of `add`.").
#[test]
fn a_local_named_like_a_parameter_is_a_redeclaration_naming_the_parameter() {
    let src = concat!(
        "function void add(string title) {\n",
        "  string title = \"dup\"\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/add.lr", FileKind::Ordinary, src, false);
    let titles: Vec<_> = body
        .locals
        .iter()
        .filter(|(_, l)| l.name == Name::new("title"))
        .map(|(id, _)| id)
        .collect();
    assert_eq!(titles.len(), 2);
    assert_eq!(
        full(&res),
        vec![(
            Code::F005,
            ResolveAnchor::Local(titles[1]),
            String::from("`title` is already declared: it's a parameter of `add`"),
            String::from("Give this one another name."),
            None,
        )]
    );
}

/// A name declared nowhere is one error at its use; the nearest name in scope is offered.
#[test]
fn an_unknown_name_offers_the_nearest_name_in_scope() {
    let src = "function number f(number title) { return titl }\n";
    let (body, res) = resolve_first_item("lib/near.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        vec![(
            Code::F007,
            ResolveAnchor::Expr(uses(&body, "titl")[0]),
            String::from("`titl` isn't declared"),
            String::from("Check the spelling, or declare or import it. Did you mean `title`?"),
            None,
        )]
    );
}

/// "Each caller hands the rule the name written and the names it could have meant, of the same
/// kind" (Compiler → 12. Diagnostics → A nearest name): a type is offered only types, so the
/// local `sum`, one edit from the unknown type `Sum`, isn't offered.
#[test]
fn an_unknown_type_is_offered_only_type_names() {
    let src = "function void f(number sum) {\n  Sum x = sum\n}\n";
    let (body, res) = resolve_first_item("lib/near.lr", FileKind::Ordinary, src, false);
    let sum_type = body
        .types
        .iter()
        .find(|(_, t)| format!("{t:?}").contains("\"Sum\""))
        .map(|(id, _)| id)
        .expect("the type `Sum`");
    assert_eq!(
        full(&res),
        vec![(
            Code::F034,
            ResolveAnchor::TypeRef(sum_type),
            String::from("no type named Sum is declared or imported"),
            String::from("Check the spelling, or import it: import { Sum } from \"…\"."),
            None,
        )]
    );
}

/// A type one edit from a type the file declares is offered it: `Ordr` against the record
/// `Order`, Scope's error example ("no type named Ordr is declared or imported.") with the
/// nearest-name line its row adds.
#[test]
fn an_unknown_type_one_edit_from_a_declared_type_is_offered_it() {
    let src = concat!(
        "record Order { string id }\n",
        "function string f(Ordr o) { return o.id }\n",
    );
    let (_, shown) = signature_full(src, 1);
    assert_eq!(
        shown,
        vec![(
            Code::F034,
            // The signature body's types: the return type `string`, then the parameter's.
            ResolveAnchor::TypeRef(laros_base::Idx::from_raw(1)),
            String::from("no type named Ordr is declared or imported"),
            String::from(
                "Check the spelling, or import it: import { Ordr } from \"…\". Did you mean Order?"
            ),
            None,
        )]
    );
}

/// `setTimeout` in a task is the replaced built-ins' message, word for word (Modules →
/// Replaced JavaScript built-ins), and the task stays a body where calls are waited for.
#[test]
fn set_timeout_in_an_action_task_is_the_replaced_built_in_error() {
    let src = concat!(
        "component Saver() {\n",
        "  Action<void> act = action(() => setTimeout())\n",
        "  <p>saved</p>\n",
        "}\n",
    );
    let (body, res) = resolve_first_item(
        "components/saver.component.lr",
        FileKind::Component,
        src,
        false,
    );
    assert_eq!(
        full(&res),
        vec![(
            Code::F008,
            ResolveAnchor::Expr(uses(&body, "setTimeout")[0]),
            String::from("Laros has no `setTimeout`"),
            String::from("Use `after(500ms) { ... }` to run code once, or `every(...)` to repeat."),
            None,
        )]
    );
    let kinds = compute_body_kinds(
        laros_hir::ItemKind::Component,
        FileKind::Component,
        &body,
        &res,
    );
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(
        kinds.inner.values().copied().collect::<Vec<_>>(),
        vec![BodyKind::WaitedCalls]
    );
}

/// The signature body of the `nth` item of `src`, resolved.
fn signature_full(src: &str, nth: usize) -> (laros_hir::Body, Vec<Full>) {
    let path = fp("lib/defaults.lr");
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let scope = resolve_file_scope(
        &path,
        FileKind::Ordinary,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    let item = &tree.items[nth];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_signature_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_signature_body(&item.key, FileKind::Ordinary, &body, &scope);
    (body, full(&res))
}

/// Scope, rule 6's error, word for word: "the default of `first` reads `last`, a parameter
/// written after it." / "Move `last` before `first`, or work the value out in the body."
#[test]
fn a_parameter_default_reading_a_later_parameter_names_it() {
    let (body, shown) = signature_full(
        "function string label(string first = last, string last = \"\") { return first }\n",
        0,
    );
    assert_eq!(
        shown,
        vec![(
            Code::F009,
            ResolveAnchor::Expr(uses(&body, "last")[0]),
            String::from("the default of `first` reads `last`, a parameter written after it"),
            String::from("Move `last` before `first`, or work the value out in the body."),
            None,
        )]
    );
}

/// Scope, rule 7's error, word for word: "the default of `start` reads `end`, a field of Slot
/// written after it." / "Move `end` before `start`, or work the value out in a function."; a
/// default reading an earlier field is fine.
#[test]
fn a_field_default_reading_a_later_field_names_it_and_an_earlier_one_is_fine() {
    let src = concat!(
        "record Range { number from; number to = from + 1 }\n",
        "record Slot { Instant start = end - 1h; Instant end }\n",
    );
    assert_eq!(signature_full(src, 0).1, Vec::<Full>::new());
    let (body, shown) = signature_full(src, 1);
    assert_eq!(
        shown,
        vec![(
            Code::F009,
            ResolveAnchor::Expr(uses(&body, "end")[0]),
            String::from("the default of `start` reads `end`, a field of Slot written after it"),
            String::from("Move `end` before `start`, or work the value out in a function."),
            None,
        )]
    );
}
