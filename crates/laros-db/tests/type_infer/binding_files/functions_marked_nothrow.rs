//! `/** @nothrow */ close(): void` in an interface or an object type: "A doc comment may mark a function `@nothrow`: its
//! calls give `T`, and a throw becomes a panic" (Language specification → Modules → Binding files, rule 2). One that the
//! file exports by its name is in `calls_into_a_binding_file`, and one of a class in `classes_of_a_binding_file`.

use laros_diagnostics::messages::{T017, T019};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::LIB;

/// Each marked function has one beside it that isn't marked.
const DRAWERS: (&str, &str) = (
    "bindings/drawers.ts",
    "\
export interface Drawer {
  /** @nothrow */
  close(): void;
  open(): void;
  /** @nothrow */
  readonly lift: (by: number) => number;
  push: (by: number) => number;
  /** @nothrow */
  paint?(color: string): number;
  stain?(color: string): number;
  /** @nothrow */
  part(name: string): string;
  part(at: number): number;
  /** @nothrow */
  box: Box;
}
export type Box = {
  /** @nothrow */
  shut(): string;
  tip(): string;
};
export interface Tall extends Drawer { height: number }
export interface Asked { /** @nothrow */ (id: string): string }
export interface Told { (id: string): string }
export interface Form { asked: Asked; told: Told }
export const ask: Asked = (id) => id;
export const tell: Told = (id) => id;
",
);

/// A row is a whole function `show` of an ordinary file.
const WITH_DRAWERS: InProject<'static> = InProject {
    path: "lib/with_drawers.lr",
    before: "\
import { Drawer, Box, Tall, Form, ask, tell } from \"~/bindings/drawers.ts\"",
    beside: &[DRAWERS],
    ..LIB
};

fn still_in_result(value: &'static str) -> Says {
    T019::StillInResult { value }.into()
}

#[test]
fn a_marked_function_of_an_object_type_gives_its_value() {
    WITH_DRAWERS.assert_types(&[
        (
            "function void show(Drawer drawer) { drawer.close() }",
            &["drawer: Drawer", "drawer.close(): void"],
        ),
        (
            "function number show(Drawer drawer) { return drawer.lift(2) }",
            &["drawer: Drawer", "2: number", "drawer.lift(2): number"],
        ),
        (
            "function string show(Drawer drawer) { return drawer.part(\"side\") }",
            &[
                "drawer: Drawer",
                "\"side\": string",
                "drawer.part(\"side\"): string",
            ],
        ),
        (
            "function string show(Drawer drawer) { return drawer.box.shut() }",
            &[
                "drawer: Drawer",
                "drawer.box: Box",
                "drawer.box.shut(): string",
            ],
        ),
        // `Tall extends Drawer`.
        (
            "function number show(Tall tall) { return tall.lift(2) }",
            &["tall: Tall", "2: number", "tall.lift(2): number"],
        ),
        // An interface that's one function.
        (
            "function string show() { return ask(\"a\") }",
            &["\"a\": string", "ask(\"a\"): string"],
        ),
        (
            "function string show(Form form) { return form.asked(\"a\") }",
            &["form: Form", "\"a\": string", "form.asked(\"a\"): string"],
        ),
    ]);
    WITH_DRAWERS.assert_right(&[
        "function number show(Drawer drawer) { if (drawer.paint != null) { return drawer.paint(\"red\") }\n return 0 }",
        // "A function that a binding file marks `@nothrow` gives its value, held as well as called."
        "function number show(Drawer drawer) { (number) => number lift = drawer.lift\n return lift(2) }",
        "function List<string> show(List<string> ids) { return ids.map(ask) }",
    ]);
}

#[test]
fn a_function_beside_a_marked_one_gives_a_result() {
    WITH_DRAWERS.assert_mistakes(vec![
        (
            "function void show(Drawer drawer) { «drawer.open()» }",
            T017::DroppedResult {}.into(),
            "function void show(Drawer drawer) { drawer.close() }",
        ),
        (
            "function number show(Drawer drawer) { return «drawer.push(2)» }",
            still_in_result("number"),
            "function number show(Drawer drawer) { return drawer.lift(2) }",
        ),
        (
            "function number show(Drawer drawer) { if (drawer.stain != null) { return «drawer.stain(\"red\")» }\n return 0 }",
            still_in_result("number"),
            "function number show(Drawer drawer) { if (drawer.paint != null) { return drawer.paint(\"red\") }\n return 0 }",
        ),
        // The other form of `part`.
        (
            "function number show(Drawer drawer) { return «drawer.part(2)» }",
            still_in_result("number"),
            "function string show(Drawer drawer) { return drawer.part(\"2\") }",
        ),
        // The mark of `box` says nothing of what a `Box` does.
        (
            "function string show(Drawer drawer) { return «drawer.box.tip()» }",
            still_in_result("string"),
            "function string show(Drawer drawer) { return drawer.box.shut() }",
        ),
        (
            "function void show(Tall tall) { «tall.open()» }",
            T017::DroppedResult {}.into(),
            "function void show(Tall tall) { tall.close() }",
        ),
        (
            "function string show() { return «tell(\"a\")» }",
            still_in_result("string"),
            "function string show() { return ask(\"a\") }",
        ),
        (
            "function string show(Form form) { return «form.told(\"a\")» }",
            still_in_result("string"),
            "function string show(Form form) { return form.asked(\"a\") }",
        ),
        // Where nothing can fail, there's no `?`.
        (
            "function Result<number, JsError> show(Drawer drawer) { return Ok(«drawer.lift(2)?») }",
            T019::OnPlainValue { found: "number" }.into(),
            "function Result<number, JsError> show(Drawer drawer) { return Ok(drawer.push(2)?) }",
        ),
    ]);
}
