//! Exact diagnostic assertions for `T010`–`T024`, `L001`, Milestone 2.2a triaged mistakes,
//! and zero-cascade suppression on broken syntax / `Unknown`.

use laros_db::file_diagnostics;
use laros_diagnostics::messages::{
    L001, T010, T011, T012, T013, T014, T015, T016, T017, T018, T019, T020, T021, T022, T023, T024,
};

use crate::{RenderedDiag, fp, infer_diags_rendered, infer_named, make_db, render_diags};

#[test]
fn t010_and_l001_cover_mismatches_labels_and_unreadable_literals() {
    let src = concat!(
        "function void f(Pii<string> secret) {\n",
        "  string plain = secret\n",
        "  string? a = \"ok\"\n",
        "  number n = \"text\"\n",
        "  log.info(\"v\", plain: plain, a: a, n: n)\n",
        "}\n",
        "function void badPii(Pii<string?> x) {}\n",
        "function void goodPii(Pii<string>? x) {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "f"),
        vec![
            RenderedDiag::expected(
                T010::LabelNeedsReveal { inner: "string" },
                "lib/a.lr",
                src,
                "secret",
                1,
            ),
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "number",
                    found: "string",
                },
                "lib/a.lr",
                src,
                "\"text\"",
                0,
            ),
        ]
    );

    // `Pii<string?>` emits `L001` in `file_diagnostics` (`decl_checks`); `Pii<string>?` is clean.
    let lf = db.laros_file(&fp("lib/a.lr")).unwrap();
    assert_eq!(
        render_diags(&db, &file_diagnostics(&db, lf)),
        vec![RenderedDiag::expected(
            L001 { inner: "string" },
            "lib/a.lr",
            src,
            "Pii<string?>",
            0,
        )]
    );
}

#[test]
fn t011_covers_string_plus_non_boolean_conditions_and_logic_operators() {
    let src = concat!(
        "function string f(string name) {\n",
        "  string s = \"Hi, \" + name\n",
        "  if (name) {\n",
        "    return s\n",
        "  }\n",
        "  boolean b = name || \"x\"\n",
        "  log.info(\"b\", b: b)\n",
        "  return s\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "f"),
        vec![
            RenderedDiag::expected(T011::StringPlus {}, "lib/a.lr", src, "\"Hi, \" + name", 0),
            RenderedDiag::expected(
                T011::ConditionNotBool { found: "string" },
                "lib/a.lr",
                src,
                "name",
                2,
            ),
            RenderedDiag::expected(
                T011::LogicNotBool {
                    op: "||",
                    found: "string",
                },
                "lib/a.lr",
                src,
                "name",
                3,
            ),
            RenderedDiag::expected(
                T011::LogicNotBool {
                    op: "||",
                    found: "string",
                },
                "lib/a.lr",
                src,
                "\"x\"",
                0,
            ),
        ]
    );
}

#[test]
fn t012_and_t013_cover_is_on_values_and_generic_constraints() {
    let src = concat!(
        "record User { string id }\n",
        "function boolean cmpNum(number a, number b) { return a is b }\n",
        "function T sortOne<T>(T x) where T is Comparable { return x }\n",
        "function User failConstraint(User u) { return sortOne(u) }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "cmpNum"),
        vec![RenderedDiag::expected(
            T012::NotTestable { found: "number" },
            "lib/a.lr",
            src,
            "a is b",
            0,
        )]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "failConstraint"),
        vec![RenderedDiag::expected(
            T013::ConstraintNotMet {
                ty: "User",
                interface: "Comparable",
            },
            "lib/a.lr",
            src,
            "sortOne(u)",
            0,
        )]
    );
}

#[test]
fn t014_covers_nullable_receiver_foreign_aliases_and_shadowed_std_modules() {
    let src = concat!(
        "record User { string name }\n",
        "function void f(\n",
        "  User? u,\n",
        "  List<number> xs,\n",
        "  string s,\n",
        "  Result<number, string> r,\n",
        "  number math,\n",
        ") {\n",
        "  string a = u.name\n",
        "  xs.push(1)\n",
        "  List<number> b = xs.slice(1)\n",
        "  number c = xs.len\n",
        "  number d = r.unwrap()\n",
        "  List<number> e = xs.clone()\n",
        "  string g = s.toString()\n",
        "  number h = math.floor(1.5)\n",
        "  log.info(\"v\", a: a, b: b, c: c, d: d, e: e, g: g, h: h)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "f"),
        vec![
            RenderedDiag::expected(
                T014::NullableReceiver {
                    inner: "User",
                    name: "name",
                },
                "lib/a.lr",
                src,
                "u.name",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignMember {
                    owner: "List",
                    foreign: "push",
                    member: "append",
                },
                "lib/a.lr",
                src,
                "xs.push",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignMember {
                    owner: "List",
                    foreign: "slice",
                    member: "take",
                },
                "lib/a.lr",
                src,
                "xs.slice",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignMember {
                    owner: "List",
                    foreign: "len",
                    member: "length",
                },
                "lib/a.lr",
                src,
                "xs.len",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignMember {
                    owner: "Result",
                    foreign: "unwrap",
                    member: "orBug",
                },
                "lib/a.lr",
                src,
                "r.unwrap",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignGuidance {
                    owner: "List",
                    foreign: "clone",
                    guidance: "values are immutable in Laros",
                },
                "lib/a.lr",
                src,
                "xs.clone",
                0,
            ),
            RenderedDiag::expected(
                T014::ForeignGuidance {
                    owner: "string",
                    foreign: "toString",
                    guidance: "string interpolation `\"@{value}\"`",
                },
                "lib/a.lr",
                src,
                "s.toString",
                0,
            ),
            RenderedDiag::expected(
                T014::ShadowedStdModule { name: "math" },
                "lib/a.lr",
                src,
                "math.floor",
                0,
            ),
        ]
    );
}

#[test]
fn t015_covers_record_call_fieldless_case_map_call_log_unnamed_mut_receiver_and_action_rules() {
    let src = concat!(
        "record Point { number x; number y }\n",
        "union Plan = Free | Pro\n",
        "function void f(List<number> xs) {\n",
        "  Point pt = Point(1, 2)\n",
        "  Plan pl = Free()\n",
        "  Map<string, number> m = Map()\n",
        "  log.info(\"saved\", pt)\n",
        "  xs.append(1)\n",
        "  log.info(\"done\", pl: pl, m: m)\n",
        "}\n",
    );
    let comp_src = concat!(
        "component Panel(number cb()) {\n",
        "  function number save() { return 1 }\n",
        "  Action<void, number> a1 = action(save)\n",
        "  Action<void, number> a2 = action(save)\n",
        "  Action<void, number> a3 = action(() => 1)\n",
        "  Action<void, number> a4 = action(cb)\n",
        "  <p>ok</p>\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", src),
        ("components/panel.component.lr", comp_src),
    ]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "f"),
        vec![
            RenderedDiag::expected(T015::RecordCall {}, "lib/a.lr", src, "Point(1, 2)", 0),
            RenderedDiag::expected(
                T015::FieldlessCaseCall { case: "Free" },
                "lib/a.lr",
                src,
                "Free()",
                0,
            ),
            RenderedDiag::expected(T015::MapCall {}, "lib/a.lr", src, "Map()", 0),
            RenderedDiag::expected(T015::LogUnnamedArg {}, "lib/a.lr", src, "pt", 1),
            RenderedDiag::expected(
                T015::NeedsMutReceiver {
                    name: "append",
                    twin: "appended",
                },
                "lib/a.lr",
                src,
                "xs.append(1)",
                0,
            ),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "components/panel.component.lr", "Panel"),
        vec![
            RenderedDiag::expected(
                T015::LocalTaskExclusivity { name: "save" },
                "components/panel.component.lr",
                comp_src,
                "action(save)",
                1,
            ),
            RenderedDiag::expected(
                T015::InvalidTaskArg { name: "action" },
                "components/panel.component.lr",
                comp_src,
                "cb",
                1,
            ),
        ]
    );
}

#[test]
fn t016_t017_t018_t019_t020_t021_t022_t023_t024_cover_statements_control_flow_and_markup() {
    let stmt_src = concat!(
        "record User { string name }\n",
        "function number assignAndUnused(User u, Result<number, string> r) {\n",
        "  mut User mu = u\n",
        "  mu.name = \"x\"\n",
        "  r\n",
        "  1 + 2\n",
        "  break\n",
        "  continue\n",
        "  raise\n",
        "  return 0\n",
        "}\n",
        "function number tryErrors(User u, Result<number, string> r) {\n",
        "  string a = u.name?\n",
        "  number b = r?\n",
        "  log.info(\"v\", a: a)\n",
        "  return b\n",
        "}\n",
        "function void loopsAndIndex(Map<string, number> mp, List<number> xs) {\n",
        "  for (string k of mp) { log.info(k) }\n",
        "  for (string s of xs) { log.info(s) }\n",
        "  number? v = mp[\"a\"]\n",
        "  log.info(\"v\", v: v)\n",
        "}\n",
        "union Maybe = Some(number n) | None\n",
        "function boolean casesCheck(string? s, Maybe m) {\n",
        "  boolean a = s == None\n",
        "  boolean b = True\n",
        "  boolean c = m == None\n",
        "  return a && b && c\n",
        "}\n",
    );
    let server_src = concat!(
        "function void awaitInServer(Async<number> a) {\n",
        "  number n = await a\n",
        "  log.info(\"n\", n: n)\n",
        "}\n",
        "function number init() { return 1 }\n",
        "init()\n",
    );
    let comp_src = concat!(
        "component Badge(string label) { <span>@{label}</span> }\n",
        "component Host() {\n",
        "  <Badge extra=\"x\" />\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", stmt_src),
        ("lib/s.server.lr", server_src),
        ("components/c.component.lr", comp_src),
    ]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "assignAndUnused"),
        vec![
            RenderedDiag::expected(
                T016::RecordFieldAssign { field: "name" },
                "lib/a.lr",
                stmt_src,
                "mu.name",
                0,
            ),
            RenderedDiag::expected(T017::DroppedResult {}, "lib/a.lr", stmt_src, "r", 10),
            RenderedDiag::expected(
                T017::UnusedValue { found: "number" },
                "lib/a.lr",
                stmt_src,
                "1 + 2",
                0,
            ),
            RenderedDiag::expected(T018::BreakOutsideLoop {}, "lib/a.lr", stmt_src, "break", 0),
            RenderedDiag::expected(
                T018::ContinueOutsideLoop {},
                "lib/a.lr",
                stmt_src,
                "continue",
                0,
            ),
            RenderedDiag::expected(
                T018::RaiseOutsideComponent {},
                "lib/a.lr",
                stmt_src,
                "raise",
                0,
            ),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "tryErrors"),
        vec![
            RenderedDiag::expected(T019::OnField {}, "lib/a.lr", stmt_src, "u.name?", 0),
            RenderedDiag::expected(T019::OutsideResultFn {}, "lib/a.lr", stmt_src, "r?", 0),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "loopsAndIndex"),
        vec![
            RenderedDiag::expected(T020::ForOnMap {}, "lib/a.lr", stmt_src, "mp", 1),
            RenderedDiag::expected(
                T020::ElementMismatch {
                    declared: "string",
                    actual: "number",
                },
                "lib/a.lr",
                stmt_src,
                "xs",
                1,
            ),
            RenderedDiag::expected(T024::MapIndex {}, "lib/a.lr", stmt_src, "mp[\"a\"]", 0),
        ]
    );

    // `s == None` emits `T022.none-on-nullable`, `True` emits `T022.true-capitalized`,
    // while `m == None` (union `Maybe` with its own `None` case!) emits ZERO errors.
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "casesCheck"),
        vec![
            RenderedDiag::expected(T022::NoneOnNullable {}, "lib/a.lr", stmt_src, "None", 1),
            RenderedDiag::expected(T022::TrueCapitalized {}, "lib/a.lr", stmt_src, "True", 0),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/s.server.lr", "awaitInServer"),
        vec![RenderedDiag::expected(
            T018::AwaitNotInDerived {},
            "lib/s.server.lr",
            server_src,
            "await a",
            0,
        )]
    );

    // Setup statement returning `number` emits `T021`.
    let lf_s = db.laros_file(&fp("lib/s.server.lr")).unwrap();
    let setup_item = laros_db::file_items(&db, lf_s)
        .items
        .iter()
        .find(|i| i.kind() == laros_base::ItemKind::Setup)
        .expect("setup item")
        .key
        .clone();
    let setup_res = laros_db::infer(&db, laros_db::ItemId::new(&db, setup_item));
    crate::assert_no_leaked_vars(&setup_res);
    assert_eq!(
        render_diags(&db, &setup_res.diagnostics),
        vec![RenderedDiag::expected(
            T021::SetupReturnType { found: "number" },
            "lib/s.server.lr",
            server_src,
            "init()",
            1,
        )]
    );

    // Component props: unknown prop `extra` + missing required prop `label`.
    assert_eq!(
        infer_diags_rendered(&db, "components/c.component.lr", "Host"),
        vec![
            RenderedDiag::expected(
                T023::UnknownProp {
                    component: "Badge",
                    prop: "extra",
                },
                "components/c.component.lr",
                comp_src,
                "extra",
                0,
            ),
            RenderedDiag::expected(
                T023::MissingProp {
                    component: "Badge",
                    prop: "label",
                },
                "components/c.component.lr",
                comp_src,
                "Badge",
                1,
            ),
        ]
    );
}

#[test]
fn broken_syntax_and_unknown_names_suppress_cascading_infer_diagnostics() {
    let src = concat!(
        "function number broken(MissingType x) {\n",
        "  number a = unknownName + 1\n",
        "  return a === x\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let res = infer_named(&db, "lib/a.lr", "broken");
    assert_eq!(
        res.diagnostics,
        vec![],
        "broken syntax and unknown names must emit zero cascading infer diagnostics"
    );

    // Also verify `T015.missing-arg` cleanly without cascading.
    let arity_src = concat!(
        "function number add(number a, number b) { return a + b }\n",
        "function number callBad() { return add(1) }\n",
    );
    let db2 = make_db(&[("lib/b.lr", arity_src)]);
    assert_eq!(
        infer_diags_rendered(&db2, "lib/b.lr", "callBad"),
        vec![RenderedDiag::expected(
            T015::MissingArg {
                callee: "add",
                name: "b",
            },
            "lib/b.lr",
            arity_src,
            "add(1)",
            0,
        )]
    );
}
