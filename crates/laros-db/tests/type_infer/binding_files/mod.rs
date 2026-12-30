//! Values that come out of a binding file, and those that go into one (Compiler → 11. Type checking → At a package's and
//! a binding file's boundary): "a binding file's written type is read from the tree that Oxc parses from the file", and
//! "one translator reads a saved file's types, a binding file's written types and `dom`'s". So what holds for a
//! package's types is in `packages`, and here's what a binding file has of its own.
//!
//! `store.ts` has the queries of a shop, and `people.ts` types that it uses.

mod calls_into_a_binding_file;
mod rows_of_a_binding_file;
mod types_of_a_binding_file;
mod what_is_not_read_yet;

use crate::packages::CHART_KIT;
use crate::rows_in_a_project::InProject;

const STORE: (&str, &str) = ("bindings/store.ts", include_str!("store.ts"));
const PEOPLE: (&str, &str) = ("bindings/people.ts", include_str!("people.ts"));

/// A row is a whole function `load` of a database file, with its `@reads`.
const DB: InProject<'static> = InProject {
    path: "db/shop.lr",
    item: "load",
    before: "\
import { connect, customers, customer, orders, addOrder, setCredit, Database, CustomerRow } from \"~/bindings/store.ts\"
tag Shop
newtype CustomerId(string)
newtype Score(number)
union Plan = Free | Paid
union State = Open | Sent(string parcel)
record Line { string product; number count }
record Customer { CustomerId id; string name; string? email; Instant joined; Money<Inr> credit; number visits = 0 }
record Order { string id; Plan plan; State state; List<Line> lines }
Database conn = connect(\"file:shop.db\")",
    after: "",
    beside: &[STORE, PEOPLE, CHART_KIT],
    without_a_type: &[],
};

/// A row is a whole function `show` of an ordinary file, which decides about each throw.
const LIB: InProject<'static> = InProject {
    path: "lib/shop.lr",
    item: "show",
    before: "\
import total from \"~/bindings/store.ts\"
import { slug, shout, limit, addressOf, pageOf, sizeOf, OrderRow, CustomerRow } from \"~/bindings/store.ts\"
import { nameOf, Address, Page as PageOf } from \"../bindings/people.ts\"
import * as store from \"~/bindings/store.ts\"
import Chart from \"chart-kit\"",
    after: "",
    ..DB
};
