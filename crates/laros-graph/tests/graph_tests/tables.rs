//! The graph's tables against the design's: what each context allows, what each input is like, and what each host can
//! do.

use std::time::Duration;

use laros_graph::contexts::{CONTEXTS, Context, StartRule};
use laros_graph::inputs::{Coverage, FillKind, INPUTS, InputKind, ServerKnows, SharedBy};
use laros_graph::places::{CdnProps, Host, PlaceProps, ScheduleProps, ServerProps, VercelPlan};
use laros_hir::{ContextOp, Place, PlaceSet};

use super::design::{meaning, plain, rows_below};

const ALL_CONTEXTS: [Context; 9] = [
    Context::Pure,
    Context::Initializer,
    Context::Handler,
    Context::Effect,
    Context::Foreign,
    Context::Server,
    Context::Test,
    Context::Task,
    Context::Worker,
];

const ALL_INPUTS: [InputKind; 13] = [
    InputKind::Build,
    InputKind::Url,
    InputKind::Presence,
    InputKind::Admission,
    InputKind::Identity,
    InputKind::Provided,
    InputKind::Zone,
    InputKind::Data,
    InputKind::Environment,
    InputKind::Request,
    InputKind::State,
    InputKind::Saved,
    InputKind::Browser,
];

/// Language specification → Effects and contexts → Contexts.
#[test]
fn each_context_changes_state_starts_calls_and_runs_where_its_row_says() {
    let rows = rows_below("### Contexts");
    assert_eq!((rows.len(), CONTEXTS.len()), (9, 9));
    for context in ALL_CONTEXTS {
        let name = plain(&format!("{context:?}"));
        let mut row = rows.iter().filter(|row| plain(row[0]) == name);
        let [_, state, starts, places, _] = row.next().expect("a row")[..] else {
            panic!("a row has five cells");
        };
        let state = meaning(state, &[("yes", true), ("none", false)]);
        let starts = meaning(
            starts,
            &[
                ("reads, and writes through actions", StartRule::ReadsAndRuns),
                ("reads and writes", StartRule::ReadsAndWrites),
                ("reads", StartRule::Reads),
                (
                    "packages, and reads with http.browser.get",
                    StartRule::WorkerGets,
                ),
                ("none", StartRule::None),
            ],
        );
        let places = meaning(
            places,
            &[
                ("anywhere", PlaceSet::of(&Place::ALL)),
                ("the browser", PlaceSet::of(&[Place::BrowserPage])),
                ("a web worker", PlaceSet::of(&[Place::BrowserWorker])),
                (
                    "wherever its library runs: the browser, or a server",
                    PlaceSet::of(&[Place::BrowserPage, Place::Server, Place::Build]),
                ),
                (
                    "a server, or the build",
                    PlaceSet::of(&[Place::Server, Place::Build]),
                ),
                ("the test runner", PlaceSet::of(&[])),
            ],
        );
        let rule = context.rule();
        assert_eq!(
            (rule.state, rule.starts, rule.places),
            (state, starts, places),
            "{name}"
        );
    }
}

/// Compiler → 13. The fact engine → The contexts table, and the context check, its table of ops. Who may use the
/// browser's objects and who waits are rules 1, 2 and 10 below the table of the contexts.
#[test]
fn each_context_allows_just_the_ops_that_the_design_gives_it() {
    use ContextOp::{CallWrite, Dom, StartRead, StartRun, State, Waits};
    let allowed: [(Context, &[ContextOp]); 9] = [
        (Context::Pure, &[]),
        (Context::Initializer, &[StartRead]),
        (Context::Handler, &[State, StartRead, StartRun, Dom]),
        (Context::Effect, &[Dom]),
        (Context::Foreign, &[Dom]),
        (Context::Server, &[StartRead, StartRun, CallWrite, Waits]),
        (Context::Test, &[StartRead, StartRun, CallWrite, Waits]),
        (Context::Task, &[StartRead, StartRun, CallWrite, Waits, Dom]),
        (Context::Worker, &[StartRead, Waits]),
    ];
    for (context, ops) in allowed {
        let every = [State, StartRead, StartRun, CallWrite, Waits, Dom];
        let found: Vec<_> = every
            .into_iter()
            .filter(|op| context.rule().allows(*op))
            .collect();
        assert_eq!(found, ops, "{context:?}");
    }
}

/// The graph → Inputs and keys → The inputs.
#[test]
fn each_input_has_the_properties_of_its_row() {
    let rows = rows_below("### The inputs");
    assert_eq!((rows.len(), INPUTS.len()), (13, 13));
    for input in ALL_INPUTS {
        let name = plain(&format!("{input:?}"));
        let mut row = rows.iter().filter(|row| plain(row[0]) == name);
        let [_, _, server_knows, changes, shared_by, _] = row.next().expect("a row")[..] else {
            panic!("a row has six cells");
        };
        let server_knows = meaning(
            server_knows,
            &[
                (
                    "yes, in a fill a server makes for a request that carried it",
                    ServerKnows::IfSent,
                ),
                ("yes", ServerKnows::Yes),
                ("a stand-in", ServerKnows::StandIn),
                ("no", ServerKnows::No),
            ],
        );
        let changes = meaning(changes, &[("yes", true), ("no", false)]);
        let shared_by = meaning(
            shared_by,
            &[
                (
                    "everyone with the pair cookie, or everyone without",
                    SharedBy::Presence,
                ),
                ("everyone it admits", SharedBy::Admitted),
                ("everyone with that value", SharedBy::OneValueOfAGroup),
                ("everyone in that zone", SharedBy::OneZone),
                (
                    "everyone passing the same arguments",
                    SharedBy::SameArguments,
                ),
                ("everyone", SharedBy::Everyone),
                ("one url", SharedBy::OneUrl),
                ("one user, or one organization", SharedBy::OneUser),
                ("one tab", SharedBy::OneTab),
                ("one device", SharedBy::OneDevice),
                ("nobody", SharedBy::Nobody),
            ],
        );
        let props = input.props();
        assert_eq!(
            (
                props.server_knows,
                props.changes_in_browser,
                props.shared_by
            ),
            (server_knows, changes, shared_by),
            "{name}"
        );
    }
}

/// The graph → Hover, laros inspect and the build report → Where a key came from, step 2: the later one is finer.
#[test]
fn inputs_that_a_server_knows_are_ranked_from_the_most_visitors_to_the_fewest() {
    let from_most_to_fewest = [
        SharedBy::Everyone,
        SharedBy::OneUrl,
        SharedBy::OneValueOfAGroup,
        SharedBy::OneZone,
        SharedBy::SameArguments,
        SharedBy::Presence,
        SharedBy::Admitted,
        SharedBy::OneUser,
        SharedBy::Nobody,
    ];
    assert!(from_most_to_fewest.is_sorted_by(|more, fewer| more < fewer));
}

/// The graph → Pages: copies and the two answers → What each fill covers. Its first column is about both held copies,
/// which differ only in the row of the data.
#[test]
fn each_fill_covers_the_inputs_that_the_design_says() {
    const COVERS: &[(&str, Coverage)] = &[
        ("yes: its start", Coverage::StartOnly),
        ("yes: the stand-in", Coverage::StartOnly),
        ("yes", Coverage::Yes),
        ("as read at build", Coverage::Yes),
        ("only the values its path passes", Coverage::Listed),
        ("the listed values", Coverage::Listed),
        ("no", Coverage::No),
    ];
    let rows = rows_below("#### What each fill covers");
    for input in ALL_INPUTS {
        let name = plain(&format!("{input:?}"));
        let is_of_input = |row: &&Vec<&str>| plain(row[0]).split(", ").any(|it| it == name);
        let mut found = rows.iter().filter(is_of_input);
        let [_, copy, hole, shell, prebuilt] = found.next().expect("a row")[..] else {
            panic!("a row has five cells");
        };
        assert_eq!(found.next(), None, "{name}");
        let [server_copy, cdn_copy] = match plain(copy).strip_prefix("where a server answers, ") {
            Some(cell) => {
                let (server, cdn) = cell
                    .split_once("where the cdn serves the copy, ")
                    .expect("both copies");
                [meaning(server, COVERS), meaning(cdn, COVERS)]
            }
            None => [meaning(copy, COVERS); 2],
        };
        let covered = [
            (FillKind::ServerCopy, server_copy),
            (FillKind::CdnCopy, cdn_copy),
            (FillKind::HoleGet, meaning(hole, COVERS)),
            (FillKind::Shell, meaning(shell, COVERS)),
            (FillKind::Prebuilt, meaning(prebuilt, COVERS)),
        ];
        for (fill, wanted) in covered {
            assert_eq!(input.props().covered_by(fill), wanted, "{name} in {fill:?}");
        }
    }
}

/// It has no column in that table, since it's made for one visitor: it covers what a server knows.
#[test]
fn an_answer_for_one_request_covers_all_that_a_server_knows() {
    for input in ALL_INPUTS {
        let wanted = if input == InputKind::Browser {
            Coverage::No
        } else if [InputKind::State, InputKind::Saved].contains(&input) {
            Coverage::StartOnly
        } else {
            Coverage::Yes
        };
        let covered = input.props().covered_by(FillKind::OneRequest);
        assert_eq!(covered, wanted, "{input:?}");
    }
}

/// API reference → 18.1 Targets, with Vercel's limits, and Deployment → Hosts and their places → Hosts.
#[test]
fn each_host_can_do_what_the_reference_says() {
    const MINUTE: Duration = Duration::from_secs(60);
    let every_minute = ScheduleProps {
        shortest: MINUTE,
        most: None,
    };
    let node = ServerProps {
        stream: true,
        time_limit: None,
        request_body: None,
        node_apis: true,
        schedules: Some(every_minute),
    };
    let vercel = |seconds, schedules| PlaceProps {
        server: Some(ServerProps {
            time_limit: Some(Duration::from_secs(seconds)),
            request_body: Some(4_500_000),
            schedules: Some(schedules),
            ..node
        }),
        cdn: Some(CdnProps {
            purge_by_tag: true,
            most_tags: Some(128),
            picks_by_presence: true,
        }),
    };
    let on_hobby = ScheduleProps {
        shortest: 15 * MINUTE,
        most: Some(100),
    };
    let nothing = PlaceProps {
        server: None,
        cdn: None,
    };
    let props = [
        (
            Host::Node,
            PlaceProps {
                server: Some(node),
                ..nothing
            },
        ),
        (Host::Static, nothing),
        (Host::Vercel(VercelPlan::Hobby), vercel(300, on_hobby)),
        (Host::Vercel(VercelPlan::Pro), vercel(800, every_minute)),
        (
            Host::Vercel(VercelPlan::Enterprise),
            vercel(800, every_minute),
        ),
        (Host::Custom(vercel(20, on_hobby)), vercel(20, on_hobby)),
    ];
    for (host, wanted) in props {
        assert_eq!(host.props(), wanted, "{host:?}");
    }
}

/// So the numbers above are the design's.
#[test]
fn the_limits_of_vercel_are_those_in_the_reference() {
    let rows = rows_below("| Limit (Vercel's docs");
    let cells = |start: &str| {
        let mut row = rows.iter().filter(|row| plain(row[0]).starts_with(start));
        let row = row.next().unwrap_or_else(|| panic!("no row `{start}`"));
        [plain(row[1]), plain(row[2])]
    };
    for (row, hobby, pro) in [
        ("a function's longest run", "300 s", "800 s"),
        ("cache tags on one response", "128", "the same"),
        ("a request body", "4.5 mb", "4.5 mb"),
        (
            "@schedule (vercel's",
            "at most every 15 minutes",
            "at most every minute",
        ),
        (
            "@schedule: how many",
            "100 static schedules per deployment",
            "10,000 schedules per team",
        ),
    ] {
        let found = cells(row);
        assert!(
            found[0].starts_with(hobby) && found[1].starts_with(pro),
            "{row}: {found:?}"
        );
    }
}
