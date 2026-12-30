//! Tuples. "A tuple of mixed types fits a record of yours by position", so it's an object with a field for each item,
//! called `0`, `1` and so on, as in JavaScript. "A tuple whose items share a type is a list" (API reference → 7.3 →
//! Receiving).

use super::check;

#[test]
fn a_tuple_of_mixed_types_has_a_field_for_each_item() {
    check(&[
        (
            "export type Pair = [string, number];
             export type Fixed = readonly [string, number];
             export type Named = [title: string, count: number, note?: string];
             export type Short = [string, number?, boolean?];",
            "\
export Fixed type `[string, number]`
export Named type `[title: string, count: number, note?: string]`
export Pair type `[string, number]`
export Short type `[string, number?, boolean?]`
`[string, number?, boolean?]`
  0: string
  1?: number
  2?: boolean
`[string, number]`
  0: string
  1: number
`[title: string, count: number, note?: string]`
  0: string
  1: number
  2?: string
",
        ),
        (
            "export function swap(it: [string, number]): Promise<[number, string] | null> { throw 1 }
             export const all: { size: [number, boolean] }[] = [];",
            "\
export all value Array<`{ size: [number, boolean] }`>
export swap value swap
`[number, boolean]`
  0: number
  1: boolean
`[number, string]`
  0: number
  1: string
`[string, number]`
  0: string
  1: number
swap
  (it: `[string, number]`): Promise<(`[number, string]` | null)>
`{ size: [number, boolean] }`
  size: `[number, boolean]`
",
        ),
        (
            "export function tree(): [[string, number], boolean] { throw 1 }",
            "\
export tree value tree
`[[string, number], boolean]`
  0: `[string, number]`
  1: boolean
`[string, number]`
  0: string
  1: number
tree
  (): `[[string, number], boolean]`
",
        ),
    ]);
}

#[test]
fn a_generic_tuple_with_what_it_is_given() {
    check(&[
        (
            "type Entry<K, V> = [key: K, value: V];
             export function entry(): Entry<string, number> { throw 1 }",
            "\
export entry value entry
`[key: K, value: V]`<K, V>
  0: 'K
  1: 'V
entry
  (): `[key: K, value: V]`<string, number>
",
        ),
        (
            "export function made<T>(it: T): [T, boolean] { throw 1 }",
            "\
export made value made
`[T, boolean]`<T>
  0: 'T
  1: boolean
made
  <T>(it: 'T): `[T, boolean]`<'T>
",
        ),
    ]);
}

#[test]
fn a_tuple_whose_items_share_a_type_is_a_list() {
    check(&[(
        "export type Three = [string, string, string];
         export type One = [number];
         export type Named = readonly [first: Date, last?: Date];",
        "\
export Named type Array<Date>
export One type Array<number>
export Three type Array<string>
",
    )]);
}

/// Of one with any number of items or with none, or whose items may all be of one type, nobody knows which it is. One
/// with two types that are read is a tuple, whatever its third is.
#[test]
fn a_tuple_that_may_be_a_list() {
    check(&[(
        "enum Kind { Book }
         export type Rest = [string, ...number[]];
         export type None = [];
         export type Kinds = [Kind, Kind];
         export type Mixed = [string, Kind];
         export type Three = [number, boolean, Kind];",
        "\
export Kinds type unread
export Mixed type unread
export None type unread
export Rest type unread
export Three type `[number, boolean, Kind]`
`[number, boolean, Kind]`
  0: number
  1: boolean
  2: unread
",
    )]);
}

#[test]
fn an_item_that_only_typescript_knows() {
    check(&[(
        "type Row = { id: string };
         export type Pair = [Partial<Row>, number];
         export type Rows = [Partial<Row>, Partial<Row>];",
        "\
export Pair type `[Partial<Row>, number]`
export Rows type Array<worked-out(Partial<Row>)>
Row
  id: string
`[Partial<Row>, number]`
  0: worked-out(Partial<Row>)
  1: number
",
    )]);
}
