//! Texts that are nested very deep, types that get twice as large with each alias, and a large file. Each ends within
//! a second. Without the guards, the deep code would overflow the stack, and each doubled type would have a few hundred
//! thousand in it: too many for the test, and too few to fill the memory.

use std::fmt::Write;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use laros_oxc::js::{JsExport, JsObject, JsType};
use laros_oxc::{Broken, TsFile, read_typescript};

use super::shown::{exports_of, shown};

/// How often a text is timed until it's slow for sure: other programs can keep the processor for a while.
const TRIES: usize = 5;

/// What `text` exports, which has to be there within a second. A text that's far from done after ten isn't waited for.
fn read_in_time(text: &str) -> Result<TsFile, Broken> {
    let start: String = text.chars().take(60).collect();
    for _ in 0..TRIES {
        let (done, answer) = mpsc::channel();
        let text = text.to_owned();
        thread::spawn(move || {
            let start = Instant::now();
            let answer = read_typescript(&text);
            // Nobody waits any more after ten seconds.
            let _ = done.send((answer, start.elapsed()));
        });
        let answer = answer.recv_timeout(Duration::from_secs(10));
        let (answer, time) = answer.unwrap_or_else(|_| panic!("no answer for {start}…"));
        if time < Duration::from_secs(1) {
            return answer;
        }
    }
    panic!("{start}… took more than a second each time");
}

/// `open` so many times, `inside`, and `close` as often.
fn nested(open: &str, inside: &str, close: &str, times: usize) -> String {
    [&open.repeat(times), inside, &close.repeat(times)].concat()
}

/// How deep the texts are nested. A thread's own stack has no room for a parser that's in so many calls.
const DEEP: usize = 5_000;

#[test]
fn code_nested_thousands_deep() {
    let no_type = "export it value worked-out()\n";
    let shapes = [
        ("(", "1", ")", no_type),
        ("[", "1", "]", no_type),
        ("{ a: ", "1", " }", no_type),
        ("b(", "1", ")", no_type),
        ("b<string>(", "1", ")", no_type),
        ("`${", "1", "}`", no_type),
        ("!", "1", "", no_type),
        ("b = ", "1", "", no_type),
        ("b ? ", "1", " : 1", no_type),
        // The parser has to look ahead for whether `(c)` is a value or a function's parameters.
        ("b ? (c) : d => ", "1", " : 1", no_type),
        ("class { a = ", "1", " }", no_type),
        (
            "(b = ",
            "1",
            ") => 1",
            "export it value it\nit\n  (b?: worked-out()): worked-out()\n",
        ),
        (
            "() => ",
            "1",
            "",
            "export it value it\nit\n  (): worked-out()\n",
        ),
        (
            "function () { return ",
            "1",
            " }",
            "export it value it\nit\n  (): worked-out()\n",
        ),
    ];
    for (open, inside, close, expected) in shapes {
        let value = nested(open, inside, close, DEEP);
        let answer = read_in_time(&format!("export const it = {value};"));
        let answer = answer.map(|file| shown(&file));
        assert_eq!(answer.as_deref(), Ok(expected), "{open}");
    }
    let blocks = format!("export function it(): void {}", nested("{", "", "}", DEEP));
    let answer = read_in_time(&blocks).map(|file| shown(&file));
    let expected = "export it value it\nit\n  (): void\n";
    assert_eq!(answer.as_deref(), Ok(expected));
}

#[test]
fn code_that_breaks_off_thousands_deep() {
    for open in [
        "(",
        "[",
        "{ a: ",
        "b(",
        "b<string>(",
        "`${",
        "!",
        "b ? ",
        "(b = ",
        "() => ",
        "function () { return ",
        "class { a = ",
    ] {
        let answer = read_in_time(&format!("export const it = {}", open.repeat(DEEP)));
        assert_eq!(answer, Err(Broken { line: 1 }), "{open}");
    }
}

/// Whoever goes through the answer calls itself for each level, so it isn't that deep.
#[test]
fn a_type_nested_thousands_deep_is_not_handed_on_as_deep() {
    let mut texts: Vec<String> = [
        ("Promise<", "string", ">"),
        ("[", "string", "]"),
        ("(", "string", ")"),
        ("(string | ", "null", ")[]"),
        ("{ a: ", "string", " }"),
        ("(a: ", "string", ") => void"),
        ("", "string", "[]"),
        ("{ a: string } & (", "{ b: string }", ")"),
    ]
    .iter()
    .map(|(open, inside, close)| format!("export type it = {};", nested(open, inside, close, DEEP)))
    .collect();
    texts.push(aliases("string", "Promise<$>", DEEP));
    for text in texts {
        let file = read_in_time(&text).expect("correct TypeScript");
        let (_, depth) = size_and_depth(&file);
        assert!(depth <= 500, "{depth} levels of {}", &text[..60]);
    }
}

/// `T0` is `first`, and each alias behind it is `next` with the one before in place of `$`. The last one is exported.
fn aliases(first: &str, next: &str, count: usize) -> String {
    let mut text = format!("type T0 = {first};\n");
    for at in 1..=count {
        let before = format!("T{}", at - 1);
        writeln!(text, "type T{at} = {};", next.replace('$', &before)).unwrap();
    }
    writeln!(text, "export type it = T{count};").unwrap();
    text
}

/// Types as deep as people nest them, and far deeper, are read whole.
#[test]
fn a_type_nested_dozens_deep_is_read_whole() {
    let text = format!(
        "export type it = {};",
        nested("Promise<", "string", ">", 40)
    );
    let expected = nested("Promise<", "string", ">", 40);
    assert_eq!(exports_of(&text), format!("export it type {expected}\n"));
    let expected = nested("Array<", "string", ">", 40);
    let text = aliases("string", "$[]", 40);
    assert_eq!(exports_of(&text), format!("export it type {expected}\n"));
}

/// This many types in one, and there would be more than twice as many in each here.
const TOO_MANY: usize = 100_000;

#[test]
fn a_type_that_doubles_with_each_alias_ends_before_it_is_huge() {
    let twice = nested("Twice<", "string", ">", 18);
    let mut defaults = String::from("type T0<A = string> = Map<A, A>;\n");
    for at in 1..=18 {
        let before = at - 1;
        writeln!(defaults, "type T{at}<A = T{before}> = Map<A, A>;").unwrap();
    }
    let texts = [
        aliases("string", "Map<$, $>", 18),
        aliases("string", "$ | $", 18),
        aliases("{ a: string }", "$ & $", 18),
        aliases("{ a: string }", "{ a: $ } & { b: $ }", 18),
        format!("type Twice<T> = Map<T, T>;\nexport type it = {twice};"),
        format!("{defaults}export type it = T18;"),
    ];
    let sizes = texts.map(|text| {
        let file = read_in_time(&text).expect("correct TypeScript");
        size_and_depth(&file).0
    });
    let all_small = sizes.iter().all(|&size| size < TOO_MANY);
    assert!(all_small, "how many types there are: {sizes:?}");
}

#[test]
fn a_type_that_doubles_a_few_times_is_read_whole() {
    let mut expected = "string".to_owned();
    for _ in 0..8 {
        expected = format!("Map<{expected}, {expected}>");
    }
    let expected = format!("export it type {expected}\n");
    assert_eq!(exports_of(&aliases("string", "Map<$, $>", 8)), expected);
    let twice = nested("Twice<", "string", ">", 8);
    let text = format!("type Twice<T> = Map<T, T>;\nexport type it = {twice};");
    assert_eq!(exports_of(&text), expected);
}

/// One that a tool writes from a database can have a thousand tables.
#[test]
fn a_large_file_is_read_whole() {
    let mut text = String::new();
    let mut expected = Vec::new();
    for at in 1_000..2_000 {
        write!(
            text,
            "/** @nothrow */
export const all{at} = async (db: Database, id: string): Promise<Row{at}[]> => db.all(id); // {at}
export type Row{at} = {{ id: string; title: string; left: number | null; sent?: Date }};
"
        )
        .unwrap();
        expected.push(format!("export all{at} value all{at}\n"));
        expected.push(format!("export Row{at} type Row{at}\n"));
        expected.push(format!(
            "all{at}\n  (db: \"./db\".Database, id: string): Promise<Array<Row{at}>> @nothrow\n"
        ));
        expected.push(format!(
            "Row{at}\n  id: string\n  title: string\n  left: (number | null)\n  sent?: Date\n"
        ));
    }
    text.push_str("import type { Database } from \"./db\";\n");
    // The exports come first, and capitals before small letters.
    expected.sort_by_key(|lines| !lines.starts_with("export"));
    let (exports, types) = expected.split_at_mut(2_000);
    exports.sort();
    types.sort();
    let answer = read_in_time(&text).map(|file| shown(&file));
    assert_eq!(answer.as_deref(), Ok(&*expected.concat()));
}

/// How many types `file` is made of, and how deep they are in each other at most.
fn size_and_depth(file: &TsFile) -> (usize, usize) {
    let TsFile { exports, types, .. } = file;
    let mut roots: Vec<&JsType> = Vec::new();
    for JsExport { ty, value, .. } in exports.values() {
        roots.extend(ty);
        roots.extend(value);
    }
    for JsObject {
        parents,
        fields,
        functions,
        calls,
        news,
        ..
    } in types.values()
    {
        roots.extend(parents);
        roots.extend(fields.iter().map(|field| &field.ty));
        let methods = functions.iter().map(|function| &function.signature);
        for signature in methods.chain(calls).chain(news) {
            roots.extend(signature.params.iter().map(|param| &param.ty));
            roots.push(&signature.returns);
        }
    }
    let mut left: Vec<(&JsType, usize)> = roots.into_iter().map(|ty| (ty, 1)).collect();
    let (mut size, mut deepest) = (0, 0);
    while let Some((ty, depth)) = left.pop() {
        size += 1;
        deepest = deepest.max(depth);
        if let JsType::Named { args: parts, .. }
        | JsType::Imported { args: parts, .. }
        | JsType::Union(parts) = ty
        {
            left.extend(parts.iter().map(|part| (part, depth + 1)));
        }
    }
    (size, deepest)
}
