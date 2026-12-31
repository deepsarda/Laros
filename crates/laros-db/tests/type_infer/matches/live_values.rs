//! The states of a live value: which of them need an arm, and where a bare `raise` may stand (Language specification →
//! Patterns → The states of live values).

use laros_diagnostics::messages::T018;

use super::{In, also_catches, assert_errors, assert_right, left_out, never_matches, not_a_case};

#[test]
fn the_matches_on_live_values_that_the_design_shows_are_complete() {
    assert_right(
        In::Component,
        &[
            "match (posts) {
              Pending    => <p>Loading posts…</p>
              Failed(e)  => raise e
              Done(list) => <ul>@for (Post p of list; key p.title) { <li>@{p.title}</li> }</ul>
            }",
            "match (found) {
              Pending               => <p>Loading…</p>
              Failed(App(NotFound)) => notFound
              Failed(e)             => raise e
              Done(p)               => <article><h1>@{p.title}</h1></article>
            }",
            "match (status) {
              null | Pending | Done => nothing
              Failed(GaveUp(_))     => <p>Try again</p>
              Failed                => raise
            }",
            r#"match (status) {
              null | Pending                         => nothing
              Done                                   => redirect("/account")
              Failed(Denied(Limited(Duration wait))) => <p role="alert">Try again in @{format.duration(wait)}.</p>
              Failed(GaveUp(Unknown))                => <p role="alert">We couldn't confirm your account.</p>
              Failed                                 => raise
            }"#,
            r#"match (status) {
              null | Pending | Done                  => nothing
              Failed(Invalid(List<FieldError> errs)) => <p role="alert">@{errs.first?.message ?? "Check the title."}</p>
              Failed(Denied(Unauthenticated))        => <a href="/login">Sign in to comment</a>
              Failed                                 => raise
            }"#,
            r#"match (me) {
              Pending           => <span class="ghost">Account</span>
              Failed(e)         => raise e
              Done(string name) => <p>Hi, @{name}</p>
              Done(null)        => <a href="/login">Sign in</a>
            }"#,
            r#"derived string label = match (posts) {
              Pending    => "Loading…"
              Failed     => "Couldn't load the posts"
              Done(list) => "@{list.length} posts"
            }
            <p>@{label}</p>"#,
            r#"match (check) {
              Invalid(FieldError f) => <p class="error">@{f.message}</p>
              null | Valid          => nothing
            }"#,
            "match (report) {
              Pending(p) => <progress value=@{p.partial.done} max=\"100\"></progress>
              Failed(e)  => raise e
              Done(r)    => <p>@{r.total}</p>
            }",
            "match (answer) {
              Pending(p)   => <p>@{p.partial}</p>
              Failed(e, f) => <p>@{f.partial} (cut off)</p>
              Done(chunks) => <p>@{chunks}</p>
            }",
        ],
    );
}

/// "`is` on a live value is a plain test, and never narrows" (Expressions → is, rule 7).
#[test]
fn a_test_for_a_state_takes_no_arm_away() {
    assert_right(
        In::Component,
        &["if (posts is Pending) { <p>Wait…</p> } else {
          match (posts) {
            Pending    => <p>Wait…</p>
            Failed(e)  => raise e
            Done(list) => <p>@{list.length}</p>
          }
        }"],
    );
    assert_errors(
        In::Component,
        vec![(
            "if (posts is Pending) { <p>Wait…</p> } else {
              «match (posts) {
                Failed(e)  => raise e
                Done(list) => <p>@{list.length}</p>
              }»
            }",
            vec![left_out("`Pending`", "Pending")],
        )],
    );
}

#[test]
fn the_details_of_a_state_and_the_cases_of_the_platform_need_no_arm_of_their_own() {
    assert_right(
        In::Component,
        &[
            // Your own cases named like a state, with the union in front and without.
            "match (paying) {
              Pending | Failed                  => nothing
              Done(Pending | Paid)              => nothing
              Done(PaymentState.Failed(reason)) => <p>@{reason}</p>
            }",
            "match (paying) {
              Pending | Failed     => nothing
              Done(Pending | Paid) => nothing
              Done(Failed(reason)) => <p>@{reason}</p>
            }",
            "match (post) {
              Pending(_)   => nothing
              Done(p, _)   => <p>@{p.title}</p>
              Failed(_, _) => <p>We couldn't load that post.</p>
            }",
            // One reason to wait doesn't ask for the others, and neither does one kind of failure.
            "match (waiting) {
              Offline => <p>You're offline.</p>
              _       => <p>Loading…</p>
            }",
            "match (queued) {
              Waiting(_)       => <p>It's still on its way.</p>
              NotSaved(GaveUp) => <p>There's no connection.</p>
              NotSaved(_)      => <p>It was refused.</p>
            }",
            "match (post) {
              Pending | Done => nothing
              Failed(e)      => match (e) {
                App(NotFound) => notFound
                App(Gone)     => <p>That post is gone.</p>
                Denied(_)     => <a href=\"/login\">Sign in</a>
                _             => raise
              }
            }",
        ],
    );
}

#[test]
fn every_state_and_every_error_of_the_function_needs_an_arm() {
    assert_errors(
        In::Component,
        vec![
            // The design's own three, on the two errors `NotFound` and `Gone`.
            (
                "match (post) {
                  Pending               => <p>Loading…</p>
                  Done(p)               => <p>@{p.title}</p>
                  Failed(App(NotFound)) => notFound
                  «Failed(e)»             => raise e
                }",
                vec![also_catches("`Failed(App(Gone))`", "Failed(App(Gone))")],
            ),
            (
                "match (post) {
                  Pending               => <p>Loading…</p>
                  Done(p)               => <p>@{p.title}</p>
                  «Failed(e)»             => raise e
                  «Failed(App(NotFound))» => notFound
                }",
                vec![
                    also_catches("`Failed(App(Gone))`", "Failed(App(Gone))"),
                    never_matches(),
                ],
            ),
            (
                "«match (post) {
                  Pending               => <p>Loading…</p>
                  Done(p)               => <p>@{p.title}</p>
                  Failed(App(NotFound)) => notFound
                }»",
                vec![left_out(
                    "`Failed(App(Gone))`, `Failed(Invalid)`, `Failed(Denied)`, `Failed(GaveUp)` and `Failed(Bug)`",
                    "Failed(App(Gone))",
                )],
            ),
            // Without a name, `Failed` catches as much.
            (
                "match (post) {
                  Pending | Done    => nothing
                  Failed(App(Gone)) => <p>That post is gone.</p>
                  «Failed»            => raise
                }",
                vec![also_catches(
                    "`Failed(App(NotFound))`",
                    "Failed(App(NotFound))",
                )],
            ),
            // A state without an arm.
            (
                "«match (posts) {
                  Pending    => <p>Loading…</p>
                  Done(list) => <p>@{list.length} posts</p>
                }»",
                vec![left_out("`Failed`", "Failed(e)")],
            ),
            (
                "«match (posts) {
                  Failed(e)  => raise e
                  Done(list) => <p>@{list.length} posts</p>
                }»",
                vec![left_out("`Pending`", "Pending")],
            ),
            (
                "«match (posts) {
                  Pending => nothing
                  Failed  => raise
                }»",
                vec![left_out("`Done`", "Done(value)")],
            ),
            (
                "«match (status) {
                  Pending | Done => nothing
                  Failed         => raise
                }»",
                vec![left_out("`null`", "null")],
            ),
            (
                "«match (me) {
                  Pending | Failed  => nothing
                  Done(string name) => <p>Hi, @{name}</p>
                }»",
                vec![left_out("`Done(null)`", "Done(null)")],
            ),
            (
                "«match (paying) {
                  Pending | Failed     => nothing
                  Done(Pending | Paid) => nothing
                }»",
                vec![left_out("`Done(Failed)`", "Done(Failed(reason))")],
            ),
            // The states are named like the cases of your unions.
            (
                "match (posts) {
                  Pending => <p>Loading…</p>
                  «_»       => nothing
                }",
                vec![also_catches("`Done` and `Failed`", "Done(value)")],
            ),
            // This function has no errors of its own, so `App` holds nothing.
            (
                "match (posts) {
                  Pending | Done => nothing
                  «Failed(App(e))» => nothing
                  Failed         => raise
                }",
                vec![never_matches()],
            ),
            // The words of other libraries for the states.
            (
                "match (posts) {
                  «Loading»    => <p>Loading…</p>
                  «Error(e)»   => nothing
                  Done(list) => <p>@{list.length} posts</p>
                }",
                vec![
                    not_a_case("Loading", "Async<List<Post>>"),
                    not_a_case("Error", "Async<List<Post>>"),
                ],
            ),
        ],
    );
}

#[test]
fn a_bare_raise_stands_in_a_failed_arm() {
    let outside = || vec![T018::RaiseOutsideFailed {}.into()];
    assert_errors(
        In::Component,
        vec![
            (
                "match (status) {
                  null | Pending | Done => «raise»
                  Failed                => <p>It isn't saved.</p>
                }",
                outside(),
            ),
            ("<p>@{«raise»}</p>", outside()),
        ],
    );
}
