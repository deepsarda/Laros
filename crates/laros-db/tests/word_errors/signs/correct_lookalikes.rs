//! Correct Laros with the characters of the signs: `width - 1 > 0` beside a `->`, `width - -1` beside a
//! `--`, `!find()` beside a `=!`, and `b: 5` beside a `:=`. None of it has an error.

use super::{COMPONENT, File, LR, assert_all, program};

/// Where a statement stands, with `§` for it.
const STATEMENTS: [File<'_>; 6] = [
    (LR, "function void go() { VARIABLES; § }\n"),
    (
        LR,
        "function void go() {\n  VARIABLES\n  save()\n  §\n  log.info(\"a\", b: count, c: shown, d: label)\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  if (open) { § } else { save() }\n}\n",
    ),
    (
        LR,
        "function void go() {\n  VARIABLES\n  counts.forEach((number each) => {\n    §\n    log.info(\"a\", b: each)\n  })\n}\n",
    ),
    // An `effect` can't change state, only a variable of its own.
    (
        COMPONENT,
        "component C() {\n  effect {\n    VARIABLES\n    §\n  }\n  <p>a</p>\n}\n",
    ),
    (
        COMPONENT,
        "component C() {\n  VARIABLES\n  <button on:click=@{() => { § }}>a</button>\n}\n",
    ),
];

#[track_caller]
fn assert_correct(statements: &[&str]) {
    let variables = "mut number count = 0; mut string? label = null; mut boolean shown = true";
    assert_all(|wrong| {
        for (path, file) in STATEMENTS {
            let file = file.replace("VARIABLES", variables);
            for code in statements {
                let (text, _) = program(&file, code);
                wrong.check_correct(&[(path, &text)]);
            }
        }
    });
}

#[test]
fn a_minus_before_a_comparison_or_another_minus_is_correct() {
    assert_correct(&[
        "boolean a = width - 1 > 0",
        "boolean a = width -1 > 0",
        "boolean a = width-height>1",
        "boolean a = width - height >= 1",
        "boolean a = width - (height) > 1",
        "boolean a = counts.length -1 > 0",
        "if (width - height > 0) { save() }",
        "while (count-height>1) { save() }",
        "number a = width - (height)",
        "number a = width - -height",
        "number a = width - -(height)",
        "number a = -width - -1",
        "number a = counts[0] - -1",
        "count = count - -1",
        "count -= -1",
        "count += -1",
        "count = -count",
        "count += 1",
        "log.info(\"a\", b: counts.map((number n) => n - -1))",
        "log.info(\"a\", b: counts.map((number n) => n - 1 > 0))",
    ]);
}

#[test]
fn a_bang_before_a_value_is_correct() {
    assert_correct(&[
        "boolean a = !find()",
        "boolean a = !open",
        "boolean a =!open",
        "shown =!open",
        "shown =! open",
        "shown = !shown",
        "boolean a = open == !ready",
        "boolean a = open != !ready",
        "boolean a = open ==!ready",
        "boolean a = width!=height",
        "boolean a = width !=height",
        "boolean a = open && !ready || !shown",
        "boolean a = !(width == height)",
        "if (!open) { save() }",
        "if (!(open)) { save() }",
        "if (open == ![ready].has(true)) { save() }",
        "while (!ready) { save() }",
        "log.info(\"a\", b: !open, c: [!open, !ready])",
        "log.info(\"a\", b: !!open)",
        "log.info(\"a\", b: { \"b\": !open })",
        "log.info(\"a\", b: if (!open) !ready else !shown)",
        "match (width) { 1 => !open; _ => !ready }",
        "counts.filter((number n) => !open)",
        "counts.forEach((number n) => shown =!open)",
        "log.info(\"Hi @{user.name}! @{counts.length}!(@{width})\")",
        "log.info(\"@{count}++ @{count}-- @{user.name}->@{user.age}\")",
        "log.info(\"$5, $@{count}, $\")",
    ]);
}

#[test]
fn a_colon_before_a_value_is_correct() {
    assert_correct(&[
        "log.info(\"a\", b: 5)",
        "log.info(\"a\", b:5)",
        "log.info(\"a\", b: -5, c: !open)",
        "Map<string, number> a = { \"b\": 5 }",
        "Map<string, number> a = { \"b\":5, \"c\":-5 }",
        "User a = User { name: \"Bo\", age: 5 }",
        "User a = User { name:\"Bo\", age:5 }",
        "User a = user.with(age: 5)",
        "count = 5",
        "number total = 5\n  log.info(\"a\", b: total)",
    ]);
}

#[test]
fn an_arrow_of_laros_is_correct() {
    assert_correct(&[
        "counts.map((number n) => n)",
        "counts.map((number n)=>n)",
        "counts.map((number n) => -n)",
        "counts.map((number n) => n > 1)",
        "counts.map((number n) => n >= 1)",
        "counts.map((number n) => { return n - 1 })",
        "log.info(\"a\", b: () => width - 1 > 0)",
        "number a = match (width) { 1 => -1; 2=>-2; _ => 3 }",
        "match (width) { 1 | 2 => save(); _ => save() }",
        "(number) => string a = (number n) => \"@{n}\"",
        "(() => void)? a = null",
        "log.info(\"a\", b: width >= height, c: width<=height)",
    ]);
}

#[test]
fn the_operators_that_look_like_those_of_another_language_are_correct() {
    assert_correct(&[
        "boolean a = open && ready",
        "boolean a = open || ready",
        "string a = nick ?? \"none\"",
        "string a = maybe?.name ?? \"none\"",
        "string? a = maybe?.greet()",
        "number? a = maybe?.name.length",
        "number? a = some?.first()",
        "label = label ?? \"none\"",
        "shown = shown || open",
        "shown = shown && open",
        "count = math.pow(count, 2)",
        "count = math.bitAnd(count, 4)",
        "count *= -1",
        "count %= 2",
        "number a = width * -height",
        "boolean a = width == height",
        "boolean a = width < height && height > 1",
        "List<List<number>> a = [[1]]",
        "List<List<List<number>>> a = [[[1]]]",
        "Map<string, List<number>>? a = null",
        "List<number> a = [1, 2]",
    ]);
}

/// A `?` behind a call passes its failure up and ends the chain, so the value goes on behind parentheses.
#[test]
fn what_stands_behind_a_question_mark_is_correct() {
    let file = "function Result<User, string> load() { return Ok(user) }\nfunction Result<List<number>, string> all() { return Ok(counts) }\nfunction Result<string, string> go() {\n  §\n  return Ok(\"a\")\n}\n";
    assert_all(|wrong| {
        for code in [
            "string a = (load()?).name",
            "number a = (load()?).name.length",
            "number? a = (all()?)[0]",
            "boolean a = load()? == user",
            "boolean a = !(all()?).has(1)",
            "log.info(\"a\", b: load()?, c: all()?)",
            "log.info(\"a\", b: [load()?], c: { \"d\": load()? })",
        ] {
            let (text, _) = program(file, code);
            wrong.check_correct(&[(LR, &text)]);
        }
    });
}

/// In a page's text and between an attribute's quotes a sign is a character like any other, straight
/// behind a value or an element too.
#[test]
fn a_sign_in_the_text_of_a_page_is_text() {
    const TEXTS: [&str; 17] = [
        "<p>@{user.name}!</p>",
        "<p>@{user.name}! It's @{open}.</p>",
        "<p>@{user.name}!(new) @{user.name}![0]</p>",
        "<p>@{user.name}?.[0] @{user.name}?.(1)</p>",
        "<p>@{width}++ @{height}--</p>",
        "<p>++@{width} --@{height} ~@{width} &@{user.name}</p>",
        "<p>@{user.name}->@{user.age} @{user.name}?->name</p>",
        "<p>@{width} =! @{height}, @{width} := 5, @{user.name} ??= b</p>",
        "<p>@{width}**2 @{width}^2 @{width}|2 @{width}&2 @{width}>>2 @{width}===2</p>",
        "<p>C++ and C--, println!(\"a\"), vec![1, 2], () -> save(), a ||= b, a &&= b</p>",
        "<p>$5, $@{width}, $\"hi\", format!(\"a\")</p>",
        "<p><b>Hi</b>! <b>Hi</b>!(1) <b>Hi</b>++</p>",
        "<p>@if (open) { <b>Hi</b> }! @if (ready) { <b>Hi</b> }++</p>",
        "<p title=\"@{user.name}! @{width}++ @{user.name}->name\">a</p>",
        "<p title=\"C++ := a ??= b, () -> a =! b\">a</p>",
        "<a href=\"/find?a=1&b=2\">a</a>",
        "<!-- a =! b, a := 5, user!.name, count++ -->\n  <p>a</p>",
    ];
    assert_all(|wrong| {
        for file in [
            "component C() {\n  §\n}\n",
            "component C() {\n  <main>§</main>\n}\n",
            "component C() {\n  <main>@if (open) { § } else { <p>a</p> }</main>\n}\n",
        ] {
            for code in TEXTS {
                let (text, _) = program(file, code);
                wrong.check_correct(&[(COMPONENT, &text)]);
            }
        }
    });
}

/// CSS has some of the signs, too.
#[test]
fn a_sign_in_a_style_is_correct() {
    let code = "  <main class=\"a\"><p class=\"b\">a</p><p>b</p></main>\n\n  style {\n    main > p { color: red !important; }\n    .b ~ p, .b + p { --gap: 1px; margin: calc(1px - -1px); }\n    .b:not(.a)>p { width: calc(2 * var(--gap)); }\n  }";
    let (text, _) = program("component C() {\n§\n}\n", code);
    assert_all(|wrong| wrong.check_correct(&[(COMPONENT, &text)]));
}
