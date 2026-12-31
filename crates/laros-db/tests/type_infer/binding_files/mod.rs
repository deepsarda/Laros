//! Values that come out of a binding file, and those that go into one (Compiler → 11. Type checking → At a package's and
//! a binding file's boundary): "a binding file's written type is read from the tree that Oxc parses from the file", and
//! "one translator reads a saved file's types, a binding file's written types and `dom`'s". So what holds for a
//! package's types is in `packages`, and here's what a binding file has of its own.
//!
//! `store.ts` has the queries of a shop, and `people.ts` types that it uses. `drawing.ts` has the types of a library that
//! somebody wrapped: texts, parents, callbacks and objects that hold many. `plans.ts` has texts that are cases of a union,
//! and `refusals.ts` classes, of which some extend those of `base.ts`.

mod a_union_of_yours_for_a_package;
mod an_object_for_a_generic_function;
mod calls_into_a_binding_file;
mod cases_with_the_name_of_a_type_of_yours;
mod checks_that_give_nothing;
mod classes_of_a_binding_file;
mod classes_that_extend_others;
mod constants_after_a_test;
mod exports_from_another_file;
mod fields_typed_as_this;
mod functions_handed_on_by_their_name;
mod functions_marked_nothrow;
mod functions_of_a_binding_file;
pub(crate) mod functions_that_a_package_hands_out;
mod functions_that_give_a_promise;
mod literals_of_a_binding_file;
mod methods_built_with_braces;
mod methods_that_are_compared;
mod names_that_are_only_a_type;
mod names_that_have_an_error_already;
mod objects_that_hold_many;
mod objects_without_a_name;
mod parents_of_a_type;
mod rows_of_a_binding_file;
mod texts_as_a_union_of_yours;
mod texts_of_a_binding_file;
mod tuples_of_a_binding_file;
mod types_of_a_binding_file;
mod types_with_the_fields_of_two_others;
mod unions_inside_another_union;
mod unions_that_print_alike;
mod what_is_not_read_yet;
mod which_class_a_value_is;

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

/// A row is a whole function `sketch` of an ordinary file.
const DRAWING: InProject<'static> = InProject {
    path: "lib/sketch.lr",
    item: "sketch",
    before: "\
import { lastSize, draw, drawAll, frame, named, counted, round, near, plot, whole } from \"~/bindings/drawing.ts\"
import { on, listen, each, sized, asked, later, beep, pen, open, circles, names, pack, tagged } from \"~/bindings/drawing.ts\"
import { roman, letters, spoken, either, itself, wind, Clock, points, totals, colours, send, make } from \"~/bindings/drawing.ts\"
import { Size, Step, Width, Named, Shape, Circle, Label, Pair, Turned, Dot, Half } from \"~/bindings/drawing.ts\"
import Chart from \"chart-kit\"
import { Shop, Ground, Stage, Words, Loop, Egg, Listener, Writer, Circles, Names, Bag, Points, Style } from \"~/bindings/drawing.ts\"
record Note { string id; string value }
record Sum { string id; number value }",
    beside: &[
        ("bindings/drawing.ts", include_str!("drawing.ts")),
        PEOPLE,
        STORE,
        CHART_KIT,
    ],
    ..DB
};

/// A row is a whole function `show` of an ordinary file, which has the classes of a shop.
const REFUSALS: InProject<'static> = InProject {
    path: "lib/refusals.lr",
    before: "\
import Cart from \"~/bindings/refusals.ts\"
import { PayError, SlugTaken, OldSlug, OutOfStock, Returned, Lost, Retried, Figure, Square, Ticket, Span, Timer } from \"~/bindings/refusals.ts\"
import { Shelf, Rows, Sales, Printed, Luggage, Right, Mixed, find, report, log, area } from \"~/bindings/refusals.ts\"
import { Figure as Drawn } from \"~/bindings/refusals.ts\"
import { ShopError, Pages } from \"~/bindings/base.ts\"
import Chart from \"chart-kit\"
record Taken { string slug; string message; string? note }",
    beside: &[
        ("bindings/refusals.ts", include_str!("refusals.ts")),
        ("bindings/base.ts", include_str!("base.ts")),
        CHART_KIT,
    ],
    ..LIB
};
