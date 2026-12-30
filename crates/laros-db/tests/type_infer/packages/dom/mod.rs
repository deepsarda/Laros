//! What's behind `dom`: the browser's own types and objects, "typed exactly as TypeScript's `lib.dom.d.ts` types it" (API
//! reference → 12.6 The `dom` module). What it leaves out is in `names_of_other_languages`.

mod calls_that_can_fail;
mod elements_of_a_ref;
mod events_of_a_handler;
mod members;

use crate::rows_in_a_project::InProject;

use super::mismatch;

/// A row is a line of a function that an action runs in the browser, where calls are waited for.
const FUNCTION: InProject<'static> = InProject {
    path: "lib/page.client.lr",
    item: "change",
    before: "\
function Result<void, JsError> change(dom.HTMLElement box, dom.HTMLCanvasElement canvas, dom.Event event) {",
    after: "  return Ok()\n}\n",
    beside: &[],
    // Each is a module, and no value.
    without_a_type: &["dom", "log"],
};

/// A row is a part of a component.
const COMPONENT: InProject<'static> = InProject {
    path: "ui/box.component.lr",
    item: "Box",
    before: "component Box() {",
    after: "}\n",
    ..FUNCTION
};

/// A row is a line of a component's handler.
const HANDLER: InProject<'static> = InProject {
    before: "component Box() {\n  <button on:click=@{(dom.MouseEvent e) => {",
    after: "  }}>a</button>\n}\n",
    ..COMPONENT
};
