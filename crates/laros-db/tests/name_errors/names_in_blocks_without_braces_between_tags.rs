//! An element behind an `@if`, a `@for` or an `else` that lacks its braces is still the block (Language
//! specification → Statements → Statements of other languages), so what the `@for` declares is known in it,
//! and a name that's declared nowhere is an error.

use laros_diagnostics::messages::S194;

use crate::{Expected, assert_errors, error, unknown};

/// The error of the braces that lack behind `word`.
fn no_braces(word: &str, example: &str) -> Expected {
    error(S194::BracesAroundABlock { word, example })
}

#[test]
fn a_block_between_tags_that_lacks_its_braces_knows_the_names_its_header_declares_and_no_others() {
    let text = "component NameList(boolean open, List<string> names) {
  <ul>
    @for (string name of names; key name)«»
      <li>@{name}</li>
      <li>@{«nobody»}</li>
    @if (open)«»
      <li>@{«missing»}</li>
    @if (open) {
      <li>Open</li>
    } else«»
      <li>@{«absent»}</li>
  </ul>
}
";
    assert_errors(
        &[("components/list.component.lr", text)],
        &[
            no_braces(
                "@for",
                "@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }",
            ),
            unknown("nobody", None),
            no_braces("@if", "@if (count > 1) { <p>many</p> }"),
            unknown("missing", None),
            no_braces("else", "else { <p>one</p> }"),
            unknown("absent", None),
        ],
    );
}
