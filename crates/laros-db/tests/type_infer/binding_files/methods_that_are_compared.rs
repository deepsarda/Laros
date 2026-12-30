//! "A class fits its base class and its interfaces by what it has, every field and every function that the other type
//! declares, as TypeScript compares them" (Compiler → 11. Type checking → At a package's and a binding file's boundary).
//! So two types whose methods have the same names fit only if each method can stand for the other one.

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

/// Two of each kind, which differ in one thing.
const STORES: &str = r#"
export interface User { id: string; name: string }
export interface Post { id: string; title: string }
export interface Boss extends User { reports: number }

export class Cache<T> {
  get(key: string): T | undefined { return undefined; }
  set(key: string, value: T): void {}
}
export interface Store<T> { get(): T; set(value: T): void }

export interface UserRepo { find(id: string): User; remove(id: string): void }
export interface PostRepo { find(id: string): Post; remove(id: string): void }
export interface BossRepo { find(id: string): Boss; remove(id: string): void }
export interface UserDrafts { remove(id: string): void; find(id: string): User }
export interface PostDrafts { remove(id: string): void; find(id: string): Post }

export interface TakesUsers { add(one: User): void }
export interface TakesBosses { add(one: Boss): void }
export interface TakesPosts { add(one: Post): void }

export interface OfOne { count(from: string): number }
export interface OfTwo { count(from: string, to: string): number }
export interface OfMaybeTwo { count(from: string, to?: string): number }
export interface OfNone { count(): number }

export interface Gives { run(): string }
export interface GivesNothing { run(): void }

export interface Chain { add(at: number): this }
export interface Links { add(at: number): Links }
export interface Texts { add(at: string): this }

export interface Tree { root: string; parent(): Tree; leaf(): Leaf }
export interface Leaf { tree(): Tree }
export interface Bush { root: string; parent(): Bush; leaf(): Bud }
export interface Bud { tree(): Bush }
export interface Rock { root: number; parent(): Rock; leaf(): Chip }
export interface Chip { tree(): Rock }

export interface Maps { map<T>(change: (it: string) => T): T[] }
export interface AlsoMaps { map<Other>(change: (it: string) => Other): Other[] }
export interface Opens { open(kind: "2d"): number; open(kind: string): string }
export interface OpensAny { open(kind: string): string }
export interface OpensDates { open(kind: Date): string }
export interface WritesMany { write(...lines: string[]): void }
export interface WritesOne { write(line: string): void }
export interface Closes { close(): void; closeLater?(ms: number): void }
export interface OnlyCloses { close(): void }

export class Sock { onOpen(): void {} onClose(code: number): void {} }
export class Arrow { onOpen = (): void => {}; onClose = (code: number): void => {}; }
export interface OpensByField { onOpen: () => void }
export interface OpensByMethod { onOpen(): void }
export interface MayClose { onClose?(code: number): void }
export interface MayCloseWithText { onClose?(code: string): void }
export interface ClosesWithText { onClose(code: string): void }
export interface HoldsUsers { add: (one: User) => void }
export interface HoldsBosses { add: (one: Boss) => void }

export interface Writer<T> { write(chunk: T): void }
export interface Pipe<T> { writer(): Writer<T> }
export interface Grows<T> { item: T; next(): Grows<T[]> }
export interface Swells<T> { item: T; next(): Swells<T[]> }

export function store(): Store<number> { throw 1; }
export function cached(): Cache<User> { throw 1; }
"#;

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "\
import { User, Post, Boss, Cache, Store, UserRepo, PostRepo, BossRepo, UserDrafts, PostDrafts, store, cached } from \"~/bindings/stores.ts\"
import { TakesUsers, TakesBosses, TakesPosts, OfOne, OfTwo, OfMaybeTwo, OfNone, Gives, GivesNothing } from \"~/bindings/stores.ts\"
import { Maps, AlsoMaps, Opens, OpensAny, OpensDates, WritesMany, WritesOne, Closes, OnlyCloses } from \"~/bindings/stores.ts\"
import { Sock, Arrow, OpensByField, OpensByMethod, MayClose, MayCloseWithText, ClosesWithText } from \"~/bindings/stores.ts\"
import { HoldsUsers, HoldsBosses, Pipe, Grows, Swells } from \"~/bindings/stores.ts\"
import { Chain, Links, Texts, Tree, Leaf, Bush, Bud, Rock, Chip } from \"~/bindings/stores.ts\"",
    after: "",
    beside: &[("bindings/stores.ts", STORES)],
    without_a_type: &[],
};

/// Checks which of the pairs of types fit, where the second one is expected.
#[track_caller]
fn assert_pairs(fit: &[(&str, &str)], do_not_fit: &[(&str, &str)]) {
    let right =
        |given: &str, wanted: &str| format!("function {wanted} work({given} it) {{ return it }}");
    let rows: Vec<_> = fit
        .iter()
        .map(|(given, wanted)| right(given, wanted))
        .collect();
    WORK.assert_right(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    let rows: Vec<_> = do_not_fit
        .iter()
        .map(|(given, wanted)| {
            let wrong = right(given, wanted).replace("return it", "return «it»");
            (wrong, does_not_fit(given, wanted), right(wanted, wanted))
        })
        .collect();
    let rows = rows
        .iter()
        .map(|(wrong, says, right)| (wrong.as_str(), says.clone().into(), right.as_str()));
    WORK.assert_mistakes(rows.collect());
}

#[test]
fn a_type_argument_that_only_the_methods_use_has_to_fit() {
    assert_pairs(
        &[
            ("Cache<User>", "Cache<User>"),
            ("Store<number>", "Store<number>"),
            // A `Boss` has all of a `User`.
            ("Cache<Boss>", "Cache<User>"),
        ],
        &[
            ("Cache<User>", "Cache<Post>"),
            ("Cache<User>", "Cache<Boss>"),
            ("Store<number>", "Store<string>"),
        ],
    );
    WORK.assert_mistakes(vec![
        (
            "function Result<void, JsError> work() {\n  Store<string> it = «store()?»\n  return it.set(\"a\")\n}",
            does_not_fit("Store<number>", "Store<string>").into(),
            "function Result<void, JsError> work() {\n  Store<number> it = store()?\n  return it.set(1)\n}",
        ),
        (
            "function Result<Post?, JsError> work() {\n  Cache<Post> it = «cached()?»\n  return it.get(\"a\")\n}",
            does_not_fit("Cache<User>", "Cache<Post>").into(),
            "function Result<User?, JsError> work() {\n  Cache<User> it = cached()?\n  return it.get(\"a\")\n}",
        ),
    ]);
}

#[test]
fn a_method_has_to_give_what_the_other_one_gives() {
    assert_pairs(
        &[
            ("BossRepo", "UserRepo"),
            // Nobody reads what a `void` gives.
            ("Gives", "GivesNothing"),
        ],
        &[
            ("UserRepo", "PostRepo"),
            ("PostRepo", "UserRepo"),
            ("UserRepo", "BossRepo"),
            // Only the second method differs.
            ("UserDrafts", "PostDrafts"),
            ("GivesNothing", "Gives"),
        ],
    );
}

/// As TypeScript does for methods, though not for a field that holds a function: `Array<Boss>` goes where an
/// `Array<User>` is expected, and its `push` takes only a `Boss`.
#[test]
fn a_parameter_of_a_method_may_be_narrower_or_wider() {
    assert_pairs(
        &[("TakesUsers", "TakesBosses"), ("TakesBosses", "TakesUsers")],
        &[("TakesUsers", "TakesPosts"), ("TakesPosts", "TakesUsers")],
    );
}

#[test]
fn a_method_may_take_fewer_arguments_and_not_need_more() {
    assert_pairs(
        &[
            ("OfOne", "OfTwo"),
            ("OfNone", "OfOne"),
            ("OfMaybeTwo", "OfOne"),
            ("OfMaybeTwo", "OfTwo"),
        ],
        &[("OfTwo", "OfOne"), ("OfOne", "OfNone")],
    );
}

/// Comparing them comes to an end: what's being compared already counts as fitting.
#[test]
fn methods_that_give_their_own_type_or_each_others_are_compared_once() {
    assert_pairs(
        &[
            ("Chain", "Links"),
            ("Tree", "Bush"),
            ("Bush", "Tree"),
            ("Leaf", "Bud"),
        ],
        &[
            ("Chain", "Texts"),
            ("Texts", "Links"),
            ("Tree", "Rock"),
            // Only the `root` of what they give is different.
            ("Leaf", "Chip"),
        ],
    );
}

/// Of several ways to call a method, one that fits is enough.
#[test]
fn a_method_with_type_parameters_many_arguments_or_several_ways_to_call_it_can_stand_for_another() {
    assert_pairs(
        &[
            ("Maps", "AlsoMaps"),
            ("Opens", "OpensAny"),
            ("WritesMany", "WritesOne"),
            ("WritesOne", "WritesMany"),
            ("Closes", "OnlyCloses"),
            ("OnlyCloses", "Closes"),
        ],
        &[("Opens", "OpensDates")],
    );
}

/// JavaScript sees no difference. A field is stricter about a parameter, as in TypeScript: whoever calls it may give any
/// `User`.
#[test]
fn a_method_and_a_field_that_holds_a_function_stand_for_each_other() {
    assert_pairs(
        &[
            ("Sock", "OpensByField"),
            ("Arrow", "OpensByMethod"),
            ("Sock", "MayClose"),
            ("Arrow", "MayClose"),
            ("TakesUsers", "HoldsBosses"),
            ("HoldsBosses", "TakesUsers"),
        ],
        &[
            ("Sock", "MayCloseWithText"),
            ("Arrow", "MayCloseWithText"),
            ("Arrow", "ClosesWithText"),
            ("TakesBosses", "HoldsUsers"),
            ("OpensByField", "Sock"),
        ],
    );
}

/// What a method gives is compared by what it can do too, and not only by its type arguments: a `Writer<User>` can write
/// a `Boss`, and so can one for a `Boss` stand for it.
#[test]
fn a_type_argument_that_is_only_taken_may_be_narrower_or_wider() {
    assert_pairs(
        &[("Pipe<User>", "Pipe<Boss>"), ("Pipe<Boss>", "Pipe<User>")],
        &[("Pipe<User>", "Pipe<Post>")],
    );
}

/// Each `next()` gives a type that hasn't been compared yet. Where the comparison stops, nothing says that the rest
/// doesn't fit.
#[test]
fn comparing_types_that_grow_with_each_method_ends() {
    assert_pairs(
        &[
            ("Grows<string>", "Swells<string>"),
            ("Grows<Boss>", "Grows<User>"),
        ],
        &[("Grows<string>", "Swells<number>")],
    );
}

/// In a library that builds queries, each type has methods that give all the others, with other type arguments. There are
/// far too many to compare them all, and the rest counts as fitting too.
#[test]
fn comparing_many_types_whose_methods_give_each_other_ends() {
    let family = |name: &str| -> String {
        let method = |to: usize| format!("to{to}(): {name}{to}<{{ at{to}: T }}>;");
        let methods: String = (0..8).map(method).collect();
        (0..8)
            .map(|at| format!("export interface {name}{at}<T> {{ item: T; {methods} }}\n"))
            .collect()
    };
    let queries = family("Query")
        + &family("Select")
        + "\
export interface Page { query: Query0<string>; owner: { name: string; age: number } }
export interface List { query: Select0<string>; owner: { name: string } }
export interface Board { query: Select0<string>; owner: { title: string } }
";
    let work = InProject {
        before: "import { Query0, Select0, Page, List, Board } from \"~/bindings/queries.ts\"",
        beside: &[("bindings/queries.ts", &queries)],
        ..WORK
    };
    work.assert_mistakes(vec![
        (
            "function Select0<number> work(Query0<string> it) { return «it» }",
            does_not_fit("Query0<string>", "Select0<number>").into(),
            "function Select0<string> work(Query0<string> it) { return it }",
        ),
        // A field behind them is still compared.
        (
            "function Board work(Page it) { return «it» }",
            does_not_fit("Page", "Board").into(),
            "function List work(Page it) { return it }",
        ),
    ]);
}
