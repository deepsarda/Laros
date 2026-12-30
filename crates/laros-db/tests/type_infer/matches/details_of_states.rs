//! What each state of a live value holds, and what each failure does (API reference → 9.1 The types).

use laros_diagnostics::messages::T014;

use crate::programs::{Says, assert_no_row_is_wrong, types_of_all_expressions};

use super::{In, assert_errors};

/// Checks right `derived` values, and the types of all their expressions but `p`, `d` and `f` alone. The details of a
/// state have no type that anybody could write (API reference → 9.1 The types).
fn assert_types_but_for_details(rows: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (body, types) in rows {
        match types_of_all_expressions(In::Component.program(&In::Component.source(body))) {
            Ok(mut found) => {
                found.retain(|line| !["p: ", "d: ", "f: "].iter().any(|d| line.starts_with(d)));
                if found != *types {
                    wrong.push(format!("{body}\n  has the types {found:#?}"));
                }
            }
            Err(errors) => wrong.push(format!("{body}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn a_name_has_the_type_of_what_its_state_holds() {
    assert_types_but_for_details(&[
        // How the wait goes.
        (
            "derived boolean x = match (post) {
              Pending(p)    => p.slow
              Done | Failed => false
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "p.slow: boolean",
                "false: boolean",
                "match (post) { Pending(p) => p.slow Done | Failed => false }: boolean",
            ],
        ),
        (
            "derived WaitReason? x = match (post) {
              Pending(p)    => p.why
              Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "p.why: WaitReason",
                "null: WaitReason?",
                "match (post) { Pending(p) => p.why Done | Failed => null }: WaitReason?",
            ],
        ),
        (
            "derived Progress? x = match (report) {
              Pending(p)    => p.partial
              Done | Failed => null
            }
            <p>Post</p>",
            &[
                "report: Async<Report, never, Progress>",
                "p.partial: Progress",
                "null: Progress?",
                "match (report) { Pending(p) => p.partial Done | Failed => null }: Progress?",
            ],
        ),
        (
            "derived number x = match (waiting) {
              Retrying(n) => n
              _           => 0
            }
            <p>Post</p>",
            &[
                "waiting: WaitReason",
                "n: number",
                "0: number",
                "match (waiting) { Retrying(n) => n _ => 0 }: number",
            ],
        ),
        // What has arrived, and when.
        (
            "derived Post? x = match (post) {
              Done(value)      => value
              Pending | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "value: Post",
                "null: Post?",
                "match (post) { Done(value) => value Pending | Failed => null }: Post?",
            ],
        ),
        (
            "derived Instant? x = match (post) {
              Done(_, d)       => d.fetchedAt
              Pending | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "d.fetchedAt: Instant",
                "null: Instant?",
                "match (post) { Done(_, d) => d.fetchedAt Pending | Failed => null }: Instant?",
            ],
        ),
        (
            "derived Freshness? x = match (post) {
              Done(_, d)       => d.freshness
              Pending | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "d.freshness: Freshness",
                "null: Freshness?",
                "match (post) { Done(_, d) => d.freshness Pending | Failed => null }: Freshness?",
            ],
        ),
        (
            "derived Instant? x = match (status) {
              null | Pending | Failed => null
              Done(_, d)              => d.fetchedAt
            }
            <p>Post</p>",
            &[
                "status: Async<void>?",
                "null: Instant?",
                "d.fetchedAt: Instant",
                "match (status) { null | Pending | Failed => null Done(_, d) => d.fetchedAt }: Instant?",
            ],
        ),
        // What failed, how often, and what was there before.
        (
            "derived RequestError<GetError>? x = match (post) {
              Pending | Done => null
              Failed(e)      => e
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "null: RequestError<GetError>?",
                "e: RequestError<GetError>",
                "match (post) { Pending | Done => null Failed(e) => e }: RequestError<GetError>?",
            ],
        ),
        (
            "derived number x = match (post) {
              Pending | Done => 0
              Failed(_, f)   => f.attempt
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "0: number",
                "f.attempt: number",
                "match (post) { Pending | Done => 0 Failed(_, f) => f.attempt }: number",
            ],
        ),
        (
            "derived Post? x = match (post) {
              Pending | Done => null
              Failed(_, f)   => f.previous
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "null: Post?",
                "f.previous: Post?",
                "match (post) { Pending | Done => null Failed(_, f) => f.previous }: Post?",
            ],
        ),
        (
            "derived GetError? x = match (post) {
              Failed(App(own))        => own
              Pending | Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "own: GetError",
                "null: GetError?",
                "match (post) { Failed(App(own)) => own Pending | Done | Failed => null }: GetError?",
            ],
        ),
        (
            "derived List<FieldError>? x = match (post) {
              Failed(Invalid(errs))   => errs
              Pending | Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "errs: List<FieldError>",
                "null: List<FieldError>?",
                "match (post) { Failed(Invalid(errs)) => errs Pending | Done | Failed => null }: List<FieldError>?",
            ],
        ),
        (
            "derived Denial? x = match (post) {
              Failed(Denied(why))     => why
              Pending | Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "why: Denial",
                "null: Denial?",
                "match (post) { Failed(Denied(why)) => why Pending | Done | Failed => null }: Denial?",
            ],
        ),
        (
            "derived Link? x = match (post) {
              Failed(Denied(Redirect(to))) => to
              Pending | Done | Failed      => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "to: Link",
                "null: Link?",
                "match (post) { Failed(Denied(Redirect(to))) => to Pending | Done | Failed => null }: Link?",
            ],
        ),
        (
            "derived Duration? x = match (post) {
              Failed(Denied(Limited(wait))) => wait
              Pending | Done | Failed       => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "wait: Duration",
                "null: Duration?",
                "match (post) { Failed(Denied(Limited(wait))) => wait Pending | Done | Failed => null }: Duration?",
            ],
        ),
        (
            "derived GiveUp? x = match (post) {
              Failed(GaveUp(why))     => why
              Pending | Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "why: GiveUp",
                "null: GiveUp?",
                "match (post) { Failed(GaveUp(why)) => why Pending | Done | Failed => null }: GiveUp?",
            ],
        ),
        (
            "derived ErrorRef? x = match (post) {
              Failed(Bug(ref))        => ref
              Pending | Done | Failed => null
            }
            <p>Post</p>",
            &[
                "post: Async<Post, GetError>",
                "ref: ErrorRef",
                "null: ErrorRef?",
                "match (post) { Failed(Bug(ref)) => ref Pending | Done | Failed => null }: ErrorRef?",
            ],
        ),
        // A stream holds its chunks in each state.
        (
            "derived List<string> x = match (answer) {
              Pending(p)   => p.partial
              Done(chunks) => chunks
              Failed(_, f) => f.partial
            }
            <p>Post</p>",
            &[
                "answer: Stream<string>",
                "p.partial: List<string>",
                "chunks: List<string>",
                "f.partial: List<string>",
                "match (answer) { Pending(p) => p.partial Done(chunks) => chunks Failed(_, f) => f.partial }: List<string>",
            ],
        ),
    ]);
}

/// "`f.partial` exists only on a stream", and `p.partial` where the function `reports` too. The details have no type to
/// name, so the error says what the code calls them.
#[test]
fn what_has_arrived_so_far_is_there_only_for_a_stream_and_a_function_that_reports() {
    let missing = |owner, guidance| -> Vec<Says> {
        let foreign = "partial";
        vec![
            T014::ForeignGuidance {
                owner,
                foreign,
                guidance,
            }
            .into(),
        ]
    };
    let of_a_failure = "Only a stream keeps what arrived before it failed. The last value that loaded is in `previous`";
    let of_a_wait =
        "It's there for a stream, and for a function that says how far it is with `reports`";
    assert_errors(
        In::Component,
        vec![
            (
                "derived string x = match (post) {
                  Pending(p)    => «p.partial»
                  Done | Failed => \"\"
                }
                <p>@{x}</p>",
                missing("p", of_a_wait),
            ),
            (
                "derived string x = match (post) {
                  Failed(_, f)   => «f.partial»
                  Pending | Done => \"\"
                }
                <p>@{x}</p>",
                missing("f", of_a_failure),
            ),
            // Its progress is gone once it has failed.
            (
                "derived number x = match (report) {
                  Pending(p)     => p.partial.done
                  Failed(_, f)   => «f.partial».done
                  Done           => 100
                }
                <p>@{x}</p>",
                missing("f", of_a_failure),
            ),
        ],
    );
}
