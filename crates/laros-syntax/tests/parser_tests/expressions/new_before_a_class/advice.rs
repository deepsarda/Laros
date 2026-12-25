//! What the error at a `new` says to write, for every class that Laros has something else for, and
//! for the ones that are called (API reference → 3.10 JavaScript globals and what replaces them).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::{
    Advice, Call, DATE, ERROR, PATTERN, Use, Without, Write, assert_the_first_new_on_one_line,
    no_new,
};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Asserts that each of `rows`, a value with one `new` in it and what to write, is one error at that
/// `new`, each on a line of its own, and that every line is read whole.
#[track_caller]
fn assert_one_error_each(name: &str, rows: &[(&str, Advice<'_>)]) {
    let input: String = rows
        .iter()
        .map(|(value, _)| format!("a = {value}\n"))
        .collect();
    let expected: Vec<Diag> = rows
        .iter()
        .enumerate()
        .map(|(nth, &(_, advice))| no_new(&input, nth, advice))
        .collect();
    let checked = assert_parse(name, Entry::Body, &input, &expected);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), rows.len());
    assert_eq!(checked.root().children().count(), rows.len());
}

/// `S006` over `written`, a string in the quotes that `kind` names.
fn quotes(input: &str, written: &str, kind: &str, right: &str) -> Diag {
    diag(
        Code::S006,
        at(input, written, 0),
        written,
        &format!("strings use double quotes, and {written} uses {kind}"),
        &format!("Write {right}. laros fix writes it."),
    )
    .safe(right)
}

/// `S068` over `written`, a `...` with the list `list` behind it, in a list.
fn spread(input: &str, written: &str, list: &str) -> Diag {
    diag(
        Code::S068,
        at(input, written, 0),
        written,
        "`...` isn't valid Laros code",
        &format!(
            "To join lists, write {list}.appendedAll(more). To add one item, write \
             {list}.appended(item)."
        ),
    )
}

/// "`new Set()`, `new Set([a, b])`, `new Set(list)` | `Set()`, `Set(a, b)`, `Set.from(list)`".
/// `Set(xs)` would be a set with one list in it.
#[test]
fn a_new_set_is_a_call_of_set_with_its_items_or_set_from_a_list() {
    assert_one_error_each(
        "new_sets",
        &[
            ("new Set(xs)", Write("Set.from(xs)")),
            ("new Set<string>(xs)", Write("Set.from(xs)")),
            ("new Set(user.tags)", Write("Set.from(user.tags)")),
            ("new Set(xs.map(f))", Write("Set.from(xs.map(f))")),
            (
                "new Set(users.map((User u) => u.id))",
                Write("Set.from(users.map((User u) => u.id))"),
            ),
            ("new Set()", Write("Set()")),
            ("new Set", Write("Set()")),
            ("new Set([])", Write("Set()")),
            ("new Set<string>()", Write("Set<string>()")),
            ("new Set<string>([])", Write("Set<string>()")),
            ("new Set([a, b])", Write("Set(a, b)")),
            ("new Set<string>([a, b])", Write("Set(a, b)")),
            ("new Set([1,])", Write("Set(1)")),
            ("new Set([[1, 2], [3]])", Write("Set([1, 2], [3])")),
            ("new Set([f(a, b), c])", Write("Set(f(a, b), c)")),
        ],
    );
}

/// "`new Map()`, `new Map(entries)` | `{}`, `Map.from(entries)`". `Map.from` takes a list of entries
/// and no pairs, so pairs written out are the entries of a map.
#[test]
fn a_new_map_is_a_map_written_out_or_map_from_a_list_of_entries() {
    assert_one_error_each(
        "new_maps",
        &[
            ("new Map()", Write("{}")),
            ("new Map", Write("{}")),
            ("new Map([])", Write("{}")),
            ("new Map<string, number>()", Write("{}")),
            ("new Map<string, List<number>>()", Write("{}")),
            ("new Map([[\"a\", 1]])", Write("{ \"a\": 1 }")),
            (
                "new Map([[\"a\", f(x, y)], [\"b\", [1, 2]]])",
                Write("{ \"a\": f(x, y), \"b\": [1, 2] }"),
            ),
            (
                "new Map<number, string>([[1, x], [2, y]])",
                Write("{ 1: x, 2: y }"),
            ),
            ("new Map(pairs)", Write("Map.from(pairs)")),
            ("new Map<string, number>(pairs)", Write("Map.from(pairs)")),
            ("new Map([[k, 1]])", Write("Map.from(…)")),
            ("new Map([[\"a\", 1], [k, 2]])", Write("Map.from(…)")),
            ("new Map([pair])", Write("Map.from(…)")),
        ],
    );
}

/// "`Map<K, T> indexedBy(by)` | One entry per key; a later item wins" (API reference → 1.4 `List<T>`)
/// is what a map of each item by its key is, as in JavaScript. A pair of anything else has no
/// form of its own, and `Map.from` takes no pairs, so its list is left out.
#[test]
fn a_new_map_of_each_item_by_its_key_is_indexed_by() {
    let by_id = Write("users.indexedBy((User u) => u.id)");
    assert_one_error_each(
        "new_maps_of_items_by_their_key",
        &[
            ("new Map(users.map((User u) => [u.id, u]))", by_id),
            (
                "new Map<string, User>(users.map((User u) => [u.id, u]))",
                by_id,
            ),
            (
                "new Map(all.filter(f).map((User u) => [g(u.id, 1), u]))",
                Write("all.filter(f).indexedBy((User u) => g(u.id, 1))"),
            ),
            (
                "new Map(users.map((User u) => [u.id, u.name]))",
                Write("Map.from(…)"),
            ),
            (
                "new Map(users.map((User u) => [u, u.id]))",
                Write("Map.from(…)"),
            ),
            (
                "new Map(users.map((User u) => [u.id, user]))",
                Write("Map.from(…)"),
            ),
            // A `.` behind it would go on with `users` alone.
            (
                "new Map(admins ?? users.map((User u) => [u.id, u]))",
                Write("Map.from(…)"),
            ),
        ],
    );
}

/// A parameter with no type is a mistake of its own, with the error it has in any call: `new_Map` is
/// as long as `new Map`, so it's at the same place there.
#[test]
fn a_lambda_with_no_types_in_a_new_has_the_error_that_it_has_in_a_call() {
    for (name, input, advice) in [
        (
            "new_map_by_a_key_with_no_type",
            "a = new Map(\n  xs.map((x) => [x.id, x]))\n",
            Write("xs.indexedBy((x) => x.id)"),
        ),
        (
            "new_set_of_a_field_with_no_type",
            "a = new Set(\n  xs.map((x) => x.id))\n",
            Write("Set.from(xs.map((x) => x.id))"),
        ),
    ] {
        let call = check(Entry::Body, &input.replacen("new ", "new_", 1));
        let [no_type] = &call.diags[..] else {
            panic!("not one error in the call: {:?}", call.diags)
        };
        assert_eq!((no_type.code, &*no_type.text), (Code::S103, "x"));
        let expected = [no_new(input, 0, advice), no_type.clone()];
        assert_parse(name, Entry::Body, input, &expected);
        assert_the_first_new_on_one_line(input, &[advice]);
    }
}

/// A string in JavaScript's quotes is a mistake of its own, and the advice has Laros's.
#[test]
fn a_string_in_other_quotes_is_an_error_beside_it_and_stands_in_laross_in_the_advice() {
    let input = concat!(
        "a = new Set([\n  'a', \"b\"])\n",
        "a = new Map([[\n  'c', 1]])\n",
        "a = new RegExp(\n  'd',\n  'i')\n",
        "a = new RegExp(\n  `e`)\n",
    );
    let advice = [
        Write("Set(\"a\", \"b\")"),
        Write("{ \"c\": 1 }"),
        Write("regex(\"d\", ignoreCase: true)"),
        Write("regex(\"e\")"),
    ];
    let single = |written: &str, right: &str| quotes(input, written, "single ones", right);
    assert_parse(
        "new_beside_strings_in_other_quotes",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            single("'a'", "\"a\""),
            no_new(input, 1, advice[1]),
            single("'c'", "\"c\""),
            no_new(input, 2, advice[2]),
            single("'d'", "\"d\""),
            single("'i'", "\"i\""),
            no_new(input, 3, advice[3]),
            quotes(input, "`e`", "backticks", "\"e\""),
        ],
    );
    assert_the_first_new_on_one_line(input, &advice);
}

/// A list with nothing but a `...` in it is a copy of the one behind it, so the advice, which has
/// none, is for all of it.
#[test]
fn a_list_with_nothing_but_a_spread_in_it_is_part_of_the_one_error() {
    assert_one_error_each(
        "new_with_a_copy_of_a_list",
        &[
            ("new Set([...a])", Write("Set.from(a)")),
            ("new Set<string>([...a.b(c)])", Write("Set.from(a.b(c))")),
            ("new Map([...a])", Write("Map.from(a)")),
            ("new Map<string, number>([...a])", Write("Map.from(a)")),
        ],
    );
}

/// How two lists are joined is what the error at the `...` says, so the advice at the `new` leaves
/// the list out.
#[test]
fn a_spread_beside_another_item_is_an_error_of_its_own() {
    let input = concat!(
        "a = new Set([\n  ...b, c])\n",
        "a = new Set([d,\n  ...e])\n",
        "a = new Map([\n  ...g, [\"h\", 1]])\n",
    );
    let advice = [
        Write("Set.from(…)"),
        Write("Set.from(…)"),
        Write("Map.from(…)"),
    ];
    assert_parse(
        "new_beside_a_spread",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            spread(input, "...b", "b"),
            no_new(input, 1, advice[1]),
            spread(input, "...e", "e"),
            no_new(input, 2, advice[2]),
            spread(input, "...g", "g"),
        ],
    );
    assert_the_first_new_on_one_line(input, &advice);
}

/// "`RegExp`, `new RegExp("a", "i")` | `regex("a", ignoreCase: true)`": "a flag is a named argument".
/// Laros matches in Unicode mode always, and whether one match or all are found is the method's.
#[test]
fn a_new_reg_exp_is_a_regex_with_a_named_argument_for_each_flag() {
    let all = Write("regex(\"a\", ignoreCase: true, multiline: true, dotAll: true)");
    assert_one_error_each(
        "new_patterns",
        &[
            ("new RegExp(\"a\")", Write("regex(\"a\")")),
            (
                "new RegExp(\"a\", \"i\")",
                Write("regex(\"a\", ignoreCase: true)"),
            ),
            (
                "new RegExp(\"a\", \"m\")",
                Write("regex(\"a\", multiline: true)"),
            ),
            (
                "new RegExp(\"a\", \"s\")",
                Write("regex(\"a\", dotAll: true)"),
            ),
            ("new RegExp(\"a\", \"gimsu\")", all),
            ("new RegExp(\"a\", \"smi\")", all),
            ("new RegExp(\"a\", \"g\")", Write("regex(\"a\")")),
            ("new RegExp(\"a\", \"\")", Write("regex(\"a\")")),
            (
                "new RegExp(\"^\\\\d+$\").test(s)",
                Write("regex(\"^\\\\d+$\")"),
            ),
        ],
    );
}

/// "The argument is a string literal with no `@{}` in it", and "the pattern and every flag are
/// literals", so there's no code to write for any other.
#[test]
fn a_new_reg_exp_of_a_pattern_made_as_it_runs_says_to_write_the_pattern_out() {
    assert_one_error_each(
        "new_patterns_made_as_it_runs",
        &[
            ("new RegExp(p)", PATTERN),
            ("new RegExp(p, \"i\")", PATTERN),
            ("new RegExp(\"a\", flags)", PATTERN),
            ("new RegExp(\"a@{b}\")", PATTERN),
            ("new RegExp(\"a\" + b)", PATTERN),
            ("new RegExp", PATTERN),
        ],
    );
}

#[test]
fn a_new_array_or_object_is_written_out_where_what_it_holds_is_there() {
    let list = Use("`List.range` or `Set.from`, and `is` to test a type");
    let record =
        Use("a map's `keys`, `entries` and `values`, `Map.from`, or a record's `.with(…)`");
    assert_one_error_each(
        "new_arrays_and_objects",
        &[
            ("new Array()", Write("[]")),
            ("new Array", Write("[]")),
            ("new Array<number>()", Write("[]")),
            ("new Array(1, 2)", Write("[1, 2]")),
            // How many items it has room for, and none of them.
            ("new Array(3)", list),
            ("new Array(n).fill(0)", list),
            ("new Object()", Write("{}")),
            ("new Object", Write("{}")),
            ("new Object(x)", record),
        ],
    );
}

/// One table says what replaces a name, with a `new` before it or not, so the words are the same.
#[test]
fn any_other_replaced_class_gets_the_words_of_its_row() {
    let format = Use("`format.…`");
    assert_one_error_each(
        "new_classes_with_a_row_of_their_own",
        &[
            ("new Date()", DATE),
            ("new Date", DATE),
            ("new Date(\"2026-10-03\")", DATE),
            ("new Date(y, m - 1, d)", DATE),
            ("new Date().getTime()", DATE),
            ("new Error(\"a\")", ERROR),
            ("new URL(\"https://a.b\")", Use("`Url`")),
            ("new URL(link, base).host", Use("`Url`")),
            (
                "new URLSearchParams(q).get(\"a\")",
                Use("`url.query` and `url.withQuery(…)`"),
            ),
            ("new TextEncoder().encode(s)", Use("`Bytes.from(text)`")),
            ("new TextDecoder().decode(b)", Use("`string.from(bytes)`")),
            ("new Number(x)", Use("`number.parse(text)` and `math.…`")),
            ("new Intl.NumberFormat(\"en\").format(n)", format),
            ("new Intl.DateTimeFormat(\"en\")", format),
            (
                "new Intl.Collator().compare(a, b)",
                Use("`text.compare(a, b)`"),
            ),
            ("new Intl.Segmenter(\"en\")", Use("`text.graphemes(s)`")),
        ],
    );
}

/// "`BigInt`, `Symbol`, `Proxy`, `Reflect`, `WeakMap`, `WeakRef`, … `Function` | none".
#[test]
fn a_class_that_laros_needs_nothing_for_is_left_out() {
    assert_one_error_each(
        "new_classes_with_nothing_in_their_place",
        &[
            ("new WeakMap()", Without("WeakMap")),
            ("new WeakMap<User, string>()", Without("WeakMap")),
            ("new WeakRef(a)", Without("WeakRef")),
            ("new Proxy(a, {})", Without("Proxy")),
            ("new Function(\"a\")", Without("Function")),
        ],
    );
}

/// "A package's class is made by calling its name." Only the whole name is JavaScript's.
#[test]
fn any_other_class_is_called_and_what_goes_on_after_the_call_stays_as_it_is() {
    assert_one_error_each(
        "new_classes_of_other_names",
        &[
            ("new Stripe(key)", Call("Stripe(key)")),
            ("new Set2(xs)", Call("Set2(xs)")),
            ("new Mapping()", Call("Mapping()")),
            ("new Foo", Call("Foo()")),
            ("new ui.Foo", Call("ui.Foo()")),
            ("new ui.Map()", Call("ui.Map()")),
            ("new Foo(1).name", Call("Foo(1).name")),
            ("new Foo(1).run(2)", Call("Foo(1).run(2)")),
            ("new Foo(1)[0]", Call("Foo(1)[0]")),
            ("new Foo<string>(1).a.b", Call("Foo<string>(1).a.b")),
            (
                "new Foo<string, number>(1).a",
                Call("Foo<string, number>(1).a"),
            ),
            ("new ui.Foo(1).a", Call("ui.Foo(1).a")),
        ],
    );
}

/// JavaScript makes the object with no `( )` too, whatever stands behind the class's name.
#[test]
fn type_arguments_with_no_call_after_them_stay_in_the_advice() {
    assert_one_error_each(
        "new_with_type_arguments_and_no_call",
        &[
            ("new Foo<string>", Call("Foo<string>()")),
            ("new Set<string>", Write("Set<string>()")),
            ("new Map<string, number>", Write("{}")),
        ],
    );
}

/// Code that waits is written line by line in Laros, so the function goes with the promise, and
/// neither its parameters with no types nor its `async` is a mistake to put right.
#[test]
fn a_new_promise_is_one_error_with_the_header_of_its_function() {
    let promise = Use(
        "line order in server code, browser functions and worker functions, and an `Async` in \
         components",
    );
    assert_one_error_each(
        "new_promises",
        &[
            ("new Promise((resolve) => resolve(1))", promise),
            ("new Promise((resolve, reject) => { resolve(1) })", promise),
            ("new Promise(r => setTimeout(r, 5))", promise),
            ("new Promise<void>((resolve) => { g(resolve) })", promise),
            ("await new Promise(async (resolve) => resolve(1))", promise),
            ("new Promise(function (resolve) { resolve(1) })", promise),
            ("new Promise(run)", promise),
        ],
    );
}

/// Each class is a mistake, and one in the other's `( )` keeps its own error.
/// JavaScript's `Date` has no one form in Laros, so the advice around it shows `…` for it.
#[test]
fn a_new_inside_another_is_an_error_of_its_own() {
    let input = concat!(
        "a = new Set(\n  new Set(xs))\n",
        "a = new Set(\n  new Map<string, number>())\n",
        "a = new Map([[\"a\",\n  new Date()]])\n",
        "a = new Foo(\n  new Set([1, 2]))\n",
    );
    assert_parse(
        "new_inside_another",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Set.from(Set.from(xs))")),
            no_new(input, 1, Write("Set.from(xs)")),
            no_new(input, 2, Write("Set.from({})")),
            no_new(input, 3, Write("{}")),
            no_new(input, 4, Write("{ \"a\": … }")),
            no_new(input, 5, DATE),
            no_new(input, 6, Call("Foo( … )")),
            no_new(input, 7, Write("Set(1, 2)")),
        ],
    );
    assert_the_first_new_on_one_line(
        input,
        &[
            Write("Set.from(Set.from(xs))"),
            Write("Set.from({})"),
            Write("{ \"a\": … }"),
            Call("Foo(Set(1, 2))"),
        ],
    );
}
