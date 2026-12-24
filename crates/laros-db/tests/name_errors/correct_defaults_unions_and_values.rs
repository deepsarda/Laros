//! Correct code beside each mistake with a default or an `enum` of another language: `null` for a type
//! that may be missing, `None` as a case of the program's own, unions between other declarations, and the
//! words of other languages as names. "`null` … Only a nullable type accepts" it (Language specification
//! → Types → Nullable types, rule 1), and "the words aren't keywords" (Declarations).

use crate::assert_no_errors;

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

#[test]
fn a_nullable_parameter_field_or_variable_may_start_as_null() {
    assert_no_errors(&[(
        LR,
        concat!(
            "record User { string name; string? nick = null; List<string>? tags = null; number age = 0 }\n",
            "record Page<T> { T? value = null; List<T> items = [] }\n",
            "string? title = null\n",
            "function string? one(string? a = null) { return a }\n",
            "function User? two(number a, User? b = null, List<User>? c = null) { log.info(a, c); return b }\n",
            "function void three((() => void)? a = null, ((number) => string?)? b = null) { log.info(a, b) }\n",
            "function T? four<T>(T? a = null) { return a }\n",
            "interface Named { function string? named(string? a = null) }\n",
            "impl User {\n",
            "  function string? five(string? a = null) { return a ?? self.nick }\n",
            "  function User make(string? a = null) { return User { name: a ?? \"\" } }\n",
            "}\n",
            "function void six() {\n",
            "  string? a = null\n",
            "  mut User? b = null\n",
            "  b = two(1)\n",
            "  log.info(a, b, title, one(), four(1))\n",
            "}\n",
        ),
    )]);
    assert_no_errors(&[(
        COMPONENT,
        concat!(
            "component Card(string? title = null, Markup? footer = null, (() => void)? onDone = null) {\n",
            "  mut string? a = null\n",
            "  local mut string? theme = null\n",
            "  url mut string? q = null\n",
            "  <p title=@{theme}>@{a ?? title ?? q ?? \"b\"}</p>\n",
            "  if (footer != null) { <div>@{footer}</div> }\n",
            "  <button on:click=@{() => { if (onDone != null) { onDone() } }}>c</button>\n",
            "}\n",
        ),
    )]);
}

/// Python's `None` is a name in Laros, which a union may have for a case.
#[test]
fn none_is_a_case_where_a_union_of_the_program_has_it() {
    let uses = concat!(
        "function void f(Choice a = None, Choice? b = None, Choice? c = null) { log.info(a, b, c) }\n",
        "record R { Choice a = None; Choice? b = None }\n",
        "function number g(Choice a) {\n",
        "  if (a is None) { return 0 }\n",
        "  return match (a) {\n",
        "    None => 0\n",
        "    Some(n) => n\n",
        "  }\n",
        "}\n",
        "component C(Choice a = None) {\n",
        "  mut Choice b = None\n",
        "  <button on:click=@{() => b = Some(1)}>@{a == b}</button>\n",
        "}\n",
    );
    for union in [
        "union Choice = None | Some(number n)",
        "union Choice =\n  | None\n  | Some(number n)",
    ] {
        assert_no_errors(&[(COMPONENT, &format!("{union}\n{uses}"))]);
        assert_no_errors(&[(COMPONENT, &format!("{uses}{union}\n"))]);
        assert_no_errors(&[
            (
                COMPONENT,
                &format!("import {{ Choice }} from \"../lib/b\"\n{uses}"),
            ),
            ("lib/b.lr", &format!("export {union}\n")),
        ]);
    }
}

/// Every order of a union and what may stand right above it or below it.
#[test]
fn a_union_right_beside_another_declaration_keeps_its_own_cases() {
    let others = [
        "record A { string id }",
        "union A = Up | Down",
        "union A =\n  | Up\n  | Down",
        "interface A { function string name() }",
        "newtype A(string)",
        "function void a() { }",
        "number a = 1",
    ];
    let uses = concat!(
        "function string named(Color c) {\n",
        "  return match (c) {\n",
        "    Red => \"r\"\n",
        "    Green(n) => \"${n}\"\n",
        "  }\n",
        "}\n",
        "function Color other(Color c) { return if (c is Red) Green(1) else Red }\n",
    );
    for other in others {
        for union in [
            "union Color = Red | Green(number n)",
            "union Color =\n  | Red\n  | Green(number n)",
        ] {
            assert_no_errors(&[(LR, &format!("{other}\n{union}\n{uses}"))]);
            assert_no_errors(&[(LR, &format!("{union}\n{other}\n{uses}"))]);
        }
    }
}

/// `none`, `nil`, `optional`, `enum` and `case` are names like any other, `option[a]` is an item of a
/// list, and `a < b` a comparison.
#[test]
fn values_called_like_the_words_of_other_languages_are_values() {
    assert_no_errors(&[(
        LR,
        concat!(
            "function number f(List<number> option, number a, number b) {\n",
            "  number none = 1\n",
            "  number nil = none\n",
            "  number optional = nil\n",
            "  number enum = optional\n",
            "  number case = enum\n",
            "  mut number c = option[a] ?? case\n",
            "  c = option[0] ?? 1\n",
            "  boolean less = a < b && b > c\n",
            "  if (a < b && b > a) { return if (less) a else b }\n",
            "  return c\n",
            "}\n",
        ),
    )]);
}

/// Types that hold others, on one line and over several.
#[test]
fn types_that_hold_others_have_no_error() {
    assert_no_errors(&[(
        LR,
        concat!(
            "record Order { string id }\n",
            "function List<List<Order>> f(Map<string, List<Order>> a, Set<Order>? b, List<List<List<number>>> c) {\n",
            "  log.info(a, b, c)\n",
            "  return []\n",
            "}\n",
            "function void g(\n",
            "  List<\n",
            "    List<Order>\n",
            "  > a,\n",
            ") { log.info(a) }\n",
        ),
    )]);
}
