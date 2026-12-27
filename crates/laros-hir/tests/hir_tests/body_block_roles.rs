//! "A block's role, by where it sits" (Compiler → 10. The front end → Bodies): one `match` in
//! every place a value or a statement can stand. Its first arm is an `if` with no `else`, which
//! only a `match` used as a value refuses (Language specification → Patterns → Arms, rule 3), so
//! each place shows whether something uses the value of what stands there: by that error, and by
//! the role of every block of the body, the ones around the `match` included.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S065, S094},
};
use laros_hir::{
    BlockId, BlockRole, Body, BodyOwner, BodySourceMap, Expr, MatchArmBody, Stmt, lower_item_tree,
};
use laros_syntax::{SyntaxNode, parse_file};

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::{
    fp, marked_in_its_line, render_diag_fix, render_diag_message, said_at, shown_errors,
    syntax_range,
};
use BlockRole::{Lambda, Markup, Unused, Value};

/// What `MATCH` in a row stands for.
const MATCH: &str = "match (n) { 1 => if (ok) { \"a\" }; _ => \"b\" }";

/// The same with `«»` around the `if` that lacks its `else` where the `match` is a value.
const MARKED: &str = "match (n) { 1 => «if» (ok) { \"a\" }; _ => \"b\" }";

/// A `match`'s own role, and the roles of its body's blocks.
#[derive(Debug, PartialEq, Eq)]
struct Roles {
    of_match: BlockRole,
    /// The first arm, a block of its one statement, the `if`.
    arm: BlockRole,
    /// The `if`'s branch.
    branch: BlockRole,
    /// Every other block of the body, the inner ones first, so the body's own is last.
    others: Vec<BlockRole>,
}

/// An error's code, its line with `«»` around the part it's at, its message and its fix.
type Shown = (Code, String, String, String);

/// The roles around the `match` of `body`, and the errors of the body.
fn read(root: &SyntaxNode, src: &str, (body, map): &(Body, BodySourceMap)) -> (Roles, Vec<Shown>) {
    let mut matches = body.exprs.iter().filter_map(|(_, expr)| {
        let Expr::Match { arms, role, .. } = expr else {
            return None;
        };
        let MatchArmBody::Block(arm) = arms.first()?.body else {
            return None;
        };
        let [only] = body.blocks[arm].stmts.as_slice() else {
            return None;
        };
        let Stmt::If {
            then_block,
            else_branch: None,
            ..
        } = body.stmts[*only]
        else {
            return None;
        };
        Some((*role, arm, then_block))
    });
    let (of_match, arm, branch) = matches.next().expect("the row's `match`");
    assert_eq!(
        matches.next(),
        None,
        "one `match` whose arm is an `if` with no `else`: {src}"
    );

    let role = |block: BlockId| body.blocks[block].role;
    let others = body
        .blocks
        .iter()
        .filter(|&(id, _)| id != arm && id != branch);
    let roles = Roles {
        of_match,
        arm: role(arm),
        branch: role(branch),
        others: others.map(|(_, block)| block.role).collect(),
    };
    let errors = body.diagnostics.iter().map(|d| {
        let range = map.node_range(root, d.node).expect("the node has a range");
        (
            d.message.code(),
            marked_in_its_line(src, range.into()),
            render_diag_message(&d.message),
            render_diag_fix(&d.message),
        )
    });
    (roles, errors.collect())
}

/// Which of a declaration's two bodies holds the `match`.
#[derive(Debug, Clone, Copy)]
enum Part {
    Block,
    Signature,
}

/// The first declaration of the file `path`, with [`MATCH`] at its `MATCH`, has the `match` with
/// the role `role`, and its other blocks have the roles `others`. An `if` with no `else` has no
/// value, so its branch's is used by nothing, whatever uses the `match`'s; one that shows markup
/// shows its branch. The one error is at the `if`, and only where the `match` is a value.
#[track_caller]
fn assert_role(path: &str, row: &str, part: Part, role: BlockRole, others: &[BlockRole]) {
    assert_eq!(row.matches("MATCH").count(), 1, "{row}");
    let src = row.replace("MATCH", MATCH);
    let file = fp(path);
    let parsed = parse_file(&file, src.as_str());
    let root = parsed.syntax();
    assert_eq!(root.text(), src.as_str());
    assert_eq!(parsed.errors(), &[], "{src}");
    let (tree, map) = lower_item_tree(&file, &root);
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&root)).expect("a declaration");
    let lowered = match part {
        Part::Block => lower_body_alone(&owner),
        Part::Signature => lower_signature_alone(&owner),
    };

    let expected = Roles {
        of_match: role,
        arm: role,
        branch: if role == Markup { Markup } else { Unused },
        others: others.to_vec(),
    };
    let line = src.lines().find(|line| line.contains(MATCH));
    let needs_else = said_at(
        line.expect("the `match`").replace(MATCH, MARKED),
        S094::If {},
    );
    let errors = if role == Value {
        vec![needs_else]
    } else {
        vec![]
    };
    assert_eq!(read(&root, &src, &lowered), (expected, errors), "{src}");
}

/// [`assert_role`] for `stmts` in the block of a `void` function, whose role is the last.
#[track_caller]
pub(crate) fn in_code(stmts: &str, role: BlockRole, others: &[BlockRole]) {
    let src = format!("function void f(number n, boolean ok, List<string> xs) {{\n  {stmts}\n}}\n");
    let others = [others, &[Unused]].concat();
    assert_role("lib/a.lr", &src, Part::Block, role, &others);
}

/// [`assert_role`] for `stmts` in the body of a component, whose role is the last.
#[track_caller]
pub(crate) fn in_component(stmts: &str, role: BlockRole, others: &[BlockRole]) {
    let src = format!("component C(number n, boolean ok, List<string> xs) {{\n  {stmts}\n}}\n");
    let others = [others, &[Markup]].concat();
    assert_role("c.component.lr", &src, Part::Block, role, &others);
}

/// Each part of an expression, wherever that stands: here each is a local's first value.
#[test]
fn every_part_of_an_expression_is_a_value() {
    for expr in [
        "MATCH",
        "(MATCH)",
        "g(MATCH)",
        "g(a: MATCH)",
        "(MATCH)(1)",
        "(MATCH).length",
        "(MATCH)[0]",
        "xs[MATCH]",
        "!(MATCH)",
        "-(MATCH)",
        "await (MATCH)",
        "(MATCH) + \"x\"",
        "\"x\" + (MATCH)",
        "(MATCH) ?? \"x\"",
        "(MATCH) is string",
        "(MATCH)?",
        "[\"x\", MATCH]",
        "{ \"x\": MATCH }",
        "{ (MATCH): 1 }",
        "{ x: MATCH }",
        "Row { x: MATCH }",
        "\"x @{MATCH}\"",
        "css\"x @{MATCH}\"",
        "raise (MATCH)",
        "match (MATCH) {\n    _ => 1\n  }",
        "match (n) {\n    _ => MATCH\n  }",
        "if (MATCH) 1 else 2",
        "if (ok) MATCH else \"x\"",
        "if (ok) \"x\" else MATCH",
    ] {
        in_code(&format!("string s = {expr}"), Value, &[]);
    }
}

/// A block whose own value is used gives it its last statement's, and what stands before that
/// one has a value nothing uses.
#[test]
fn the_last_statement_of_a_block_used_as_a_value_is_a_value_and_no_other_is() {
    in_code(
        "string s = if (ok) { MATCH } else { \"x\" }",
        Value,
        &[Value, Value],
    );
    in_code(
        "string s = if (ok) { \"x\" } else { MATCH }",
        Value,
        &[Value, Value],
    );
    in_code(
        "string s = if (ok) {\n    MATCH\n    \"x\"\n  } else { \"x\" }",
        Unused,
        &[Value, Value],
    );
    in_code(
        "string s = match (n) {\n    _ => { MATCH }\n  }",
        Value,
        &[Value],
    );
    in_code(
        "string s = match (n) {\n    _ => {\n    MATCH\n    \"x\"\n  }\n  }",
        Unused,
        &[Value],
    );

    let returns =
        |stmts: &str| format!("function string f(number n, boolean ok) {{\n  {stmts}\n}}\n");
    let returning = |stmts: &str, role, others: &[BlockRole]| {
        assert_role("lib/a.lr", &returns(stmts), Part::Block, role, others);
    };
    returning("MATCH", Value, &[Value]);
    returning("(MATCH)", Value, &[Value]);
    returning("MATCH\n  \"x\"", Unused, &[Value]);
    returning(
        "if (ok) { MATCH } else { \"x\" }",
        Value,
        &[Value, Value, Value],
    );
    // An `if` with no `else` has no value, and neither has a loop.
    returning("if (ok) { MATCH }", Unused, &[Unused, Value]);
    returning("for (string x of xs) { MATCH }", Unused, &[Unused, Value]);

    // A function inside a body that returns a value.
    in_code("function string g() { MATCH }", Value, &[Value]);
    in_code(
        "function string g() {\n    MATCH\n    \"x\"\n  }",
        Unused,
        &[Value],
    );
}

/// Every other place in code that takes a value.
#[test]
fn a_value_each_statement_takes_is_a_value() {
    for stmt in [
        "mut string s = MATCH",
        "s = MATCH",
        "s += MATCH",
        "xs[MATCH] = \"x\"",
        "return MATCH",
        "raise (MATCH)",
        "g(MATCH)",
        "@check(MATCH) string s = \"x\"",
    ] {
        in_code(stmt, Value, &[]);
    }
    for stmt in [
        "if (MATCH) { }",
        "while (MATCH) { }",
        "for (string x of MATCH) { }",
        "after(MATCH) { }",
        "every(MATCH) { }",
        "function void g(string s = MATCH) { }",
        "@check(MATCH) function void g() { }",
    ] {
        in_code(stmt, Value, &[Unused]);
    }
    in_code("if (ok) { } else if (MATCH) { }", Value, &[Unused, Unused]);

    in_component("derived string s = MATCH", Value, &[]);
    in_component("mount string s = MATCH", Value, &[]);
    in_component("mount string s = MATCH cleanup { }", Value, &[Unused]);

    assert_role(
        "a.store.lr",
        "store S { mut string s = MATCH }\n",
        Part::Block,
        Value,
        &[Unused],
    );

    let test = |stmt: &str| format!("test \"t\" {{\n  {stmt}\n}}\n");
    for stmt in ["assert MATCH", "mock g => MATCH", "provide MATCH"] {
        assert_role("a.test.lr", &test(stmt), Part::Block, Value, &[Unused]);
    }
}

/// The value of an attribute, of an insertion, and of what `@if` and `@for` read.
#[test]
fn a_value_markup_takes_is_a_value() {
    for markup in [
        "<p>@{MATCH}</p>",
        "<p title=@{MATCH}></p>",
        "<p title=\"x @{MATCH}\"></p>",
        "<p on:click=@{MATCH}></p>",
        "<p class:on=@{MATCH}></p>",
    ] {
        in_component(markup, Value, &[]);
    }
    in_component("<p>@{ string s = MATCH; s }</p>", Value, &[Value]);
    in_component("<p>@{ string s = \"x\"; MATCH }</p>", Value, &[Value]);
    in_component("<p>@if (MATCH) { }</p>", Value, &[Markup]);
    in_component(
        "<p>@for (string x of MATCH; key x) { }</p>",
        Value,
        &[Markup],
    );
    in_component(
        "<p>@for (string x of xs; key MATCH) { }</p>",
        Value,
        &[Markup],
    );
    in_component("<p>@match (MATCH) {\n    _ => nothing\n  }</p>", Value, &[]);
    // The same in a body, with no `@`.
    in_component("if (MATCH) { }", Value, &[Markup]);
    in_component("for (string x of xs; key MATCH) { }", Value, &[Markup]);

    for entry in ["title: MATCH", "meta(name: MATCH)"] {
        let src = format!("page P(number n, boolean ok) {{\n  head {{ {entry} }}\n}}\n");
        assert_role("routes/page.lr", &src, Part::Block, Value, &[Markup]);
    }
}

/// Code outside a declaration's block. A default and an attribute's argument are its signature
/// body's, whose own block is empty.
#[test]
fn a_value_a_declaration_takes_outside_its_block_is_a_value() {
    for (path, src) in [
        ("lib/a.lr", "function void f(string s = MATCH) { }\n"),
        ("lib/a.lr", "@check(MATCH) function void f() { }\n"),
        ("lib/a.lr", "record R { string s = MATCH }\n"),
        ("lib/a.lr", "record R { @check(MATCH) string s }\n"),
        ("c.component.lr", "component C(string s = MATCH) { }\n"),
    ] {
        assert_role(path, src, Part::Signature, Value, &[Unused]);
    }
    assert_role(
        "lib/a.lr",
        "string s = MATCH\n",
        Part::Block,
        Value,
        &[Value],
    );
    assert_role(
        "app.config.lr",
        "config { name: MATCH }\n",
        Part::Block,
        Value,
        &[Unused],
    );
    assert_role(
        "app.config.lr",
        "config { env { string s = MATCH } }\n",
        Part::Block,
        Value,
        &[Unused],
    );
    assert_role(
        "a.client.lr",
        "Chart.defaults.font = MATCH\n",
        Part::Block,
        Value,
        &[Unused],
    );
}

/// "A `void` function's body, a loop's body, the branch of an `if` statement in code", and each
/// block that runs for what it does.
#[test]
fn a_statement_whose_value_nothing_takes_is_unused() {
    in_code("MATCH", Unused, &[]);
    in_code("(MATCH)", Unused, &[]);
    in_code("MATCH\n  g()", Unused, &[]);
    for stmt in [
        "if (ok) { MATCH }",
        "while (ok) { MATCH }",
        "for (string x of xs) { MATCH }",
        "after(5s) { MATCH }",
        "every(5s) { MATCH }",
        "everyFrame(Duration d) { MATCH }",
        "after response { MATCH }",
        "function void g() { MATCH }",
        "match (n) {\n    _ => { MATCH }\n  }",
    ] {
        in_code(stmt, Unused, &[Unused]);
    }
    in_code("if (ok) { MATCH } else { }", Unused, &[Unused, Unused]);
    in_code("if (ok) { } else { MATCH }", Unused, &[Unused, Unused]);
    in_code(
        "if (ok) { } else if (ok) { MATCH }",
        Unused,
        &[Unused, Unused],
    );
    in_code("match (n) {\n    _ => MATCH\n  }", Unused, &[]);

    // A `while` produces no markup, wherever it stands.
    in_component("while (ok) { MATCH }", Unused, &[Unused]);
    in_component("effect { MATCH }", Unused, &[Unused]);
    in_component("effect { } cleanup { MATCH }", Unused, &[Unused, Unused]);
    in_component(
        "mount string s = \"x\" cleanup { MATCH }",
        Unused,
        &[Unused],
    );
    in_component("function void g() { MATCH }", Unused, &[Unused]);

    assert_role(
        "a.test.lr",
        "test \"t\" { MATCH }\n",
        Part::Block,
        Unused,
        &[Unused],
    );
}

/// "Its value is used only when the lambda's type returns one, and only type checking knows that
/// type", so there's no error here, for any lambda, a handler or not.
#[test]
fn the_value_of_a_lambda_is_a_lambdas() {
    for lambda in ["() => MATCH", "() => (MATCH)", "() => { MATCH }"] {
        in_code(&format!("g({lambda})"), Lambda, &[Lambda]);
        in_component(
            &format!("<p on:click=@{{{lambda}}}></p>"),
            Lambda,
            &[Lambda],
        );
    }
    in_code(
        "g(() => {\n    string x = \"x\"\n    MATCH\n  })",
        Lambda,
        &[Lambda],
    );
    in_code("g(() => {\n    MATCH\n    \"x\"\n  })", Unused, &[Lambda]);
    in_code(
        "g(() => { if (ok) { MATCH } else { \"x\" } })",
        Lambda,
        &[Lambda, Lambda, Lambda],
    );
    in_code("g(() => { if (ok) { MATCH } })", Unused, &[Unused, Lambda]);
    in_code(
        "g(() => { while (ok) { MATCH } })",
        Unused,
        &[Unused, Lambda],
    );
    in_code(
        "g(() => { for (string x of xs) { MATCH } })",
        Unused,
        &[Unused, Lambda],
    );
    in_code(
        "g(() => match (n) {\n    _ => { MATCH }\n  })",
        Lambda,
        &[Lambda, Lambda],
    );
    // What the lambda's code hands on is a value there as anywhere.
    in_code("g(() => s = MATCH)", Value, &[Lambda]);
    in_code("g(() => { return MATCH })", Value, &[Lambda]);
    in_code("g(() => h(MATCH))", Value, &[Lambda]);
}

/// "A component's, page's or layout's body, and a branch, arm or `for` body inside one", written
/// in the body or in a tag's content.
#[test]
fn a_statement_where_markup_is_shown_shows_markup() {
    in_component("MATCH", Markup, &[]);
    in_component("MATCH\n  <p></p>", Markup, &[]);
    for (path, src) in [
        ("routes/page.lr", "page P(number n, boolean ok) { MATCH }\n"),
        (
            "routes/layout.lr",
            "layout L(number n, boolean ok) { MATCH }\n",
        ),
    ] {
        assert_role(path, src, Part::Block, Markup, &[Markup]);
    }
    for stmt in [
        "if (ok) { MATCH }",
        "for (string x of xs; key x) { MATCH }",
        "match (n) {\n    _ => { MATCH }\n  }",
        "<p>@if (ok) { MATCH }</p>",
        "<p>@for (string x of xs; key x) { MATCH }</p>",
        "<p>@match (n) {\n    _ => { MATCH }\n  }</p>",
        "<Boundary>@catch (e, retry) { MATCH }</Boundary>",
    ] {
        in_component(stmt, Markup, &[Markup]);
    }
    in_component("<p>@MATCH</p>", Markup, &[]);
    in_component("if (ok) { } else { MATCH }", Markup, &[Markup, Markup]);
    in_component(
        "<p>@if (ok) { } else { MATCH }</p>",
        Markup,
        &[Markup, Markup],
    );
    in_component(
        "<p>@if (ok) { } else if (ok) { MATCH }</p>",
        Markup,
        &[Markup, Markup],
    );
}

/// The block of what has none: a declaration's, which nothing reads, and that of a lambda still
/// being typed, which waits for the lambda's type as any lambda's does.
#[test]
fn a_block_that_isnt_written_is_empty_and_has_the_role_of_its_place() {
    let blocks = |src: &str| {
        let file = fp("lib/a.lr");
        let parsed = parse_file(&file, src);
        let (tree, map) = lower_item_tree(&file, &parsed.syntax());
        let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
        let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
        let shown = shown_errors(&parsed);
        let errors = shown.iter().map(|d| {
            let range = std::ops::Range::<usize>::from(syntax_range(d));
            (
                d.code(),
                range,
                d.message.text(&parsed),
                d.message.help(&parsed),
            )
        });
        let (body, _) = lower_body_alone(&owner);
        assert_eq!(body.diagnostics, []);
        let blocks = body.blocks.iter().map(|(_, b)| (b.stmts.len(), b.role));
        (errors.collect::<Vec<_>>(), blocks.collect::<Vec<_>>())
    };
    assert_eq!(
        blocks("record R { string s }\n"),
        (vec![], vec![(0, Unused)])
    );
    let src = "function void f() { g(() => ) }\n";
    let missing = said_at(
        27..27,
        S065::Value {
            sign: "=>",
            what: NoteId::MissingValue,
        },
    );
    assert_eq!(blocks(src), (vec![missing], vec![(0, Lambda), (1, Unused)]));
}
