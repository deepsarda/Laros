//! "`A & B` of object types, interfaces or classes has the fields of both, and of two with one name the last counts"
//! (Compiler → 11. Type checking → At a package's and a binding file's boundary). So it extends each of its parts, the last one first.

use super::check;

#[test]
fn a_type_with_the_fields_of_two_others_extends_both() {
    check(&[
        (
            "export interface User { name: string; role?: string }
             export type Member = User & { role: string; joined: Date };
             export function aged(): User & { age: number } { throw 1 }",
            "\
export Member type Member
export User type User
export aged value aged
Member
  extends `{ role: string; joined: Date }`
  extends User
User
  name: string
  role?: string
`User & { age: number }`
  extends `{ age: number }`
  extends User
aged
  (): `User & { age: number }`
`{ age: number }`
  age: number
`{ role: string; joined: Date }`
  role: string
  joined: Date
",
        ),
        // A class, an error, another file's type, and an alias of any of them.
        (
            "import type { Address } from \"./people\";
             import * as people from \"./people\";
             class Shape { side: number = 1 }
             type Place = (Address);
             export type Drawn = Shape & { hue: string };
             export type Failed = Error & { code: string };
             export type Placed = Shape & Place & people.Page;",
            "\
export Drawn type Drawn
export Failed type Failed
export Placed type Placed
Drawn
  extends `{ hue: string }`
  extends Shape
Failed
  extends `{ code: string }`
  extends Error
Placed
  extends \"./people\".Page
  extends \"./people\".Address
  extends Shape
Shape
  side: number
`{ code: string }`
  code: string
`{ hue: string }`
  hue: string
",
        ),
        // One of them in parentheses, and an interface that extends one.
        (
            "type Both = { id: string } & { title: string };
             export type Deep = Both & ({ more: number } & { less: number });
             export interface Boss extends Both { reports: number }",
            "\
export Boss type Boss
export Deep type Deep
Boss
  extends Both
  reports: number
Both
  extends `{ title: string }`
  extends `{ id: string }`
Deep
  extends `{ more: number } & { less: number }`
  extends Both
`{ id: string }`
  id: string
`{ less: number }`
  less: number
`{ more: number }`
  more: number
`{ more: number } & { less: number }`
  extends `{ less: number }`
  extends `{ more: number }`
`{ title: string }`
  title: string
",
        ),
    ]);
}

#[test]
fn a_generic_type_with_the_fields_of_two_others() {
    check(&[
        (
            "type Tagged<T> = { value: T } & { tag: string };
             export function tagged(): Tagged<number> { throw 1 }",
            "\
export tagged value tagged
Tagged<T>
  extends `{ tag: string }`
  extends `{ value: T }`<'T>
tagged
  (): Tagged<number>
`{ tag: string }`
  tag: string
`{ value: T }`<T>
  value: 'T
",
        ),
        // It has itself in it.
        (
            "export type Tree = { name: string } & { children: Tree[] };",
            "\
export Tree type Tree
Tree
  extends `{ children: Tree[] }`
  extends `{ name: string }`
`{ children: Tree[] }`
  children: Array<Tree>
`{ name: string }`
  name: string
",
        ),
    ]);
}

/// Of a part that isn't an object type, nobody knows what the whole has. TypeScript refuses a type that's made of itself,
/// and reading it comes to an end.
#[test]
fn two_types_of_which_one_is_no_object_type() {
    check(&[(
        "export interface User { name: string }
         export type Brand = string & { __brand: \"user\" };
         export type Known = User & { [key: string]: string };
         export type Call = (() => void) & { label: string };
         export type Loose<T> = T & { extra: number };
         export type Loop = Loop & { a: string };",
        "\
export Brand type unread
export Call type unread
export Known type unread
export Loop type unread
export Loose type unread
export User type User
User
  name: string
`{ __brand: \"user\" }`
  __brand: \"user\"
`{ a: string }`
  a: string
`{ extra: number }`
  extra: number
`{ label: string }`
  label: string
",
    )]);
}

#[test]
fn two_types_of_which_only_typescript_knows_one() {
    check(&[(
        "interface User { name: string }
         export type Partly = Partial<User> & { id: string };
         export type Keyed = User & { [Key in \"a\" | \"b\"]: string };",
        "\
export Keyed type worked-out({ [Key in \"a\" | \"b\"]: string })
export Partly type worked-out(Partial<User>)
User
  name: string
",
    )]);
}
