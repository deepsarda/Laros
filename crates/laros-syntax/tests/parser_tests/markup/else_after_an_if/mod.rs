//! What `else` means in markup: "The word `else` after the `}` of an `@if`'s block, with nothing
//! but spaces, line breaks and comments between, is always this `else`, so one without its
//! braces, or with an `if` whose condition has no parentheses, is an error, never text on the
//! page. To show the word there, write `@{"else"}`. Anywhere else in markup, `else` is text.
//! `@else` is an error" (Language specification → Markup → Modes → Back to code with @).

mod after_the_last_else;
mod at_else;
mod broken;
mod continues;
mod stays_text;
