# The graph: how it's built

The graph is the stage between type checking and code generation. It works out what each function reads, writes and needs, where each piece of code may run, what the parts of a page are, who may see each of them, and the plan of every page. [The design](./design.md) says what it has to answer. This says in which order it's built, and when it's done. It's phase 3 of the [implementation plan](./implementation-plan.md).

**How the design is cited.** Four chapters come up all the time, so they have a short name here. Behind it stands the heading, as in *Facts, **Summaries***.

| Here | In the design |
|---|---|
| **Graph** | The tab *The graph* |
| **Facts** | Compiler → **The fact engine** |
| **Keys** | Compiler → **Keys and the route graph** |
| **Plan** | Compiler → **The page plan, the schedule, and markers and ids in the HTML** |

*API*, *Language* and *Guide* are its tabs *API reference*, *Language specification* and *Guide*.

**The numbers.** `S0` to `S15` are the steps, `P1` to `P38` the printed answers, `E`, `W` and `N` the errors, warnings and lints. Line counts are guesses, and count code without tests.

- [When it's done](#1-when-its-done)
- [The steps](#2-the-steps)
- [The shape of the data](#3-the-shape-of-the-data)
- [Every error and warning](#4-every-error-and-warning)
- [What isn't part of it](#5-what-isnt-part-of-it)
- [What could be simpler](#6-what-could-be-simpler)
- [The risks](#7-the-risks)

---

## 1. When it's done

Nine points. They were written before the work began, and they don't move. Nothing is added later, and nothing outside of them holds the phase open.

| # | Done means | How to check it |
|---|---|---|
| 1 | **The 38 printed answers come out of the compiler** as the design prints them. The list is below | One test, `printed_answers`. The tester writes the expected rows from the design, before the code |
| 2 | **The 17 marked lines of the design that wait for the graph have their error**, and no line around them has one | `NOT_YET` in `crates/laros-db/tests/doc_examples/main.rs` goes from 18 to 1. The last one, under **Generic unions**, is the type checker's |
| 3 | **Each of the 77 rows of [part 4](#4-every-error-and-warning) has two programs**: a wrong one with exactly that error on that line, and the correct Laros that looks most like it, with none | A test for each row, in `crates/laros-db/tests/wrong_programs` |
| 4 | **Correct Laros has no error from the graph**: every example of the design without a mark, and the 16 sample apps | `crates/laros-db/tests/correct_programs/errors_left.txt` says 0. It starts at 3. All are about `Owned<UserId>`, two in `apps/desk` and one in `apps/shop`, and go with S4 |
| 5 | **An edit rebuilds what the design's three tables say, and the answer is right afterwards.** The tables stand in Facts, Keys and Plan, each under **Queries, and what an edit rebuilds**, with 9, 10 and 13 rows | 32 firewall tests. Each names the exact queries that ran again, **and compares the errors and plans with those of a fresh database**, as `random_projects/edits.rs` does for the earlier stages. What a row says about build tables is tested with code generation |
| 6 | **The answer doesn't depend on who asks first.** Every sample app gives the same errors and plans when asked by file, by route and backwards, with 1 thread and with 8. Rings of calls end. A chain of 100,000 calls ends without a crash | One test over the sample apps, one over seven programs with rings, one generated chain |
| 7 | **`laros inspect` prints the plan of every route of all 16 apps**, `laros check` shows the graph's errors, and an error that comes through calls prints its chain | Snapshots. **The plans of two routes are written by hand before S11 begins**, and the snapshot has to equal them: `/docs/[id]` of `apps/docs`, where the component `Thread` shows itself, and `/orders` of `apps/shop`, which has a gate, a store and a `<Boundary>` |
| 8 | **The time is known.** A release build plans 3 open routes in 4 ms or less after a save (Graph, **The cost**). If it doesn't, the fallback that the design names there gets built. If that isn't enough either, the number goes on the design's Roadmap, and the phase is done all the same | A benchmark with three numbers: a save in a page, a save in the root layout above 150 routes, a cold start |
| 9 | **Nothing of one visitor sits in an answer for others.** Over every plan of every app, a small separate check finds no part and no value of the cut in an answer that doesn't cover its whole key | A test that the tester writes, [described below](#the-separate-check). The sample app `shop` gets the Guide's guest cart for it: `shop/cart.server.lr` with `myCart()`, from Guide → **Data**. It comes before the plans of point 7 are written, and the layout keeps a store |

**What doesn't hold it open:** a better sentence for code that nobody writes, more speed than point 8, a second way to print something, and all of [part 5](#5-what-isnt-part-of-it).

**The measure on the way** is one file, `crates/laros-db/tests/graph/left.txt`, with a line for each printed answer and each row of part 4 that isn't right yet. It starts at 38 + 77 = **115 lines**. A line may only go. Points 2 and 4 have counters of their own already.

### The separate check

It's written apart from the code that makes the plans, and shares no function with `route_keys` and `route_plan`: a mistake in both would hide itself.

- It takes from the compiler only the typed code, the body graphs with their facts, what each prop is bound to, and the finished plan.
- From these it works out for itself what each part and each value of the cut depends on: also through a read's argument, and through the props of a component that isn't placed, like `<Image src=@{…} />`.
- **What a lambda takes from around it, it reads off the typed code, name by name, and not off the links.** With `body=@{(Row v) => <td>@{p.name}: @{v.count}</td>}`, the `<td>` depends on the page's `p`. If the graph forgot that link, the plan could put the `<td>` into an answer for everybody, and a check that trusts the links would forget it too. The check's own test has this program, with a `p` that belongs to the visitor.
- It looks each input up in Graph, **What each fill covers**, for the answer that the plan puts the part in.
- In a signed-out copy it takes as `null` only the `@identity` value and values whose provider `requires` it. `Cart` in the shop isn't one: its provider only uses `Viewer?`, so a guest can have a cart. A copy that says "your cart is empty" to every guest is the mistake that this check is there for.

### The 38 printed answers

| Where | What |
|---|---|
| **Facts** (10) | At its start: P1 `summary(getMyCart)`. **The body graph, as data**: P2 the body graph of `CartBadge`. **Summaries**: P3 `summary(getProduct)`. **The carry rule: a summary across a call**: P4 `listTodos`. **Function values, callbacks and calls through an interface**: P5 `pick`. **Recursion: bodies that call each other, solved in rounds**: P6 `archiveUp` and `archiveAll`. **Worked example: the graph's example page, fact by fact**: P7 its five summaries, P8 its keys in 8 rows, P9 what each body does in 4 rows. **Worked example: one mistake, from its fact to its message**: P10 the mistake and three neighbours |
| **Keys** (8) | At its start: P11 the badge's key. **Worked: two that pass, one that fails**: P12 the signed-out view of `recentlyViewed`, of `myCart`, of a read that falls back to a guest's cart in the database, and of `getPost`. **Worked example: the graph's example page**: P13 its reads signed out, P14 its 6 read sites, P15 its part keys in 8 rows, P16 its route graph with ids, P17 a record built from two reads, P18 `EmailPreview`, the error with its chain, and three neighbours |
| **Plan** (7) | At its start: P19 the badge's row. **The schedule**: P20 `getSummary`. **A part's id, as text**: P21 the ids. **Worked example: the product page, from its plan to the HTML bytes**, under **Its rows**: P22 9 parts in 2 copies, P23 5 reads, P24 cut, templates, frontiers, runtime pieces and the cache header. **Worked example: one server function, from its schedule to what runs**: P25 the schedule of `summaryOf`, 6 lines |
| **Graph** (12) | P26 **The two answers, part by part**. P27 **Keys in the example**. P28 trips by host, in **Copy rule 3. Who answers the page**. P29 **Example: one change moves code to the browser**. P30 **The feed, worked through**. P31 who starts each read, 5 rows, in **Reads**. P32 the two tag lines, in **The tag graph**. P33 what counts as a trip, a program for each row, in **Every action's trips, shown**. P34 the chat, in **Streams, Stop and built-in components**. P35 a note's page and its editor, in **What each page pays for**. P36 the plan on `Node`, and what changes on `Vercel`, in **What laros inspect prints**. P37 the 11 schedules, in **Worked functions** |
| **Guide** (1) | P38 the todo app part by part, in **Rendering and hydration** |

- **Two tables aren't counted**, because what they show is built later: Graph, **What starts offline, in one table**, and what `laros fix` merges, in Graph, **The move rule: which lines may run on the server in one trip**.
- **The bytes for Asha**, at the end of the product page's example, belong to code generation.
- **P36 is prose.** P22 and P23 give the same answers in a form that can be compared, so they decide. P36 is checked against them once, by hand.
- **The product page needs a fixed program of its own.** The design's product page follows an earlier shop, with `getMyCart` and no guest carts, and doesn't compile against the Guide's shop (Roadmap and open questions → **Settle while building**). S0 writes it to `crates/laros-db/tests/graph/apps/product_page`, and it doesn't change afterwards.

---

## 2. The steps

**The layout.** `laros-graph` holds plain functions: they take trees and facts and give values back, as `laros-types` does. `laros-db/src/queries/graph/` holds a thin salsa query for each. So two people meet only in the list of queries.

**Three lanes.** They open after S0 and the first piece of S1:

| Lane | Steps | Waits for |
|---|---|---|
| **Facts** | S1 → S2 → S3 → S4, then S5 and S6 | Nothing |
| **Routes** | S7 → S8 → S9 → S10 → S11 | S7 needs no facts at all. S8 needs S3, S9 needs S6 |
| **Checks and printing** | The tester's programs, S15's printer, later S12, S13 and S14 | S12 to S14 need S11 |

**How a step lands:** in pieces of 250 lines or less. The first piece shows something that can be tested, mostly for `CartBadge` or the product page.

**How every step ends:** its lines leave `left.txt`, its rows of the edit tables are firewall tests, and `laros inspect` prints what it adds.

### S0. Data and the gate · ~600 lines
- **Does:** where each library function runs, whether it waits, reads the clock or needs the browser, as data beside the library's names. The source is the column "Runs" in API, **The names table**. A test compares the two, and the mark `@leaves` with it: a library function that sends data away needs that mark, and nothing else notices when it's missing.
- **Also:** the 9 contexts as one table (Facts, **The contexts table, and the context check**), the 13 inputs as one table (Plan, **The inputs, as data**), and the properties of the three hosts.
- **Also:** `left.txt` with its 115 lines, and the fixed product page.
- **Also:** the facts that the design lists and type checking doesn't keep yet: a body's own `obligations`, a `Crossing` as `Decode` or `Encode`, a tag's props and events in `members`. Each comes only with the first step that reads it.
- **Queries:** none. These are constants, not inputs of salsa.
- **Owns:** `laros-hir/src/std_lib/runs.rs`, `laros-graph/src/{contexts,inputs,places}.rs`.
- **First piece:** the column "Runs" with its test. Beside it: everything.

### S1. The body graph · ~1,900 lines
- **Computes** the nodes, links, regions and own context of one body, by the walk table in Facts, **The body graph, as data**. It reads `body`, `body_resolution`, `body_kinds` and `infer`.
- **Queries:** `body_graph(item)`, `catch_graph(item, block)`. A comment, static text and a literal that no call is given leave it equal.
- **Watch:** `callees` needs the `impl` that `<` uses, and computed defaults. A timer inside a task has no entry in `body_kinds` yet. A body with an error still gets a graph: what's `Unknown` makes a node without facts.
- **Owns:** `laros-graph/src/body_graph/`. **First piece:** the graph of `CartBadge` as text (P2).
- **Beside it:** S7, the rest of S0.

### S2. The facts of one body, and what a context allows · ~1,300 lines
- **Computes** Key, Runs on, Does, Needs and Knows of every node, for bodies that call no other body of the project, and tests each op against the context of its region.
- **Queries:** `package_places(package)`, `body_facts(item)`, `catch_facts(item, block)`, `graph_errors(scope)`, `graph_diagnostics_for(file)`.
- **Watch:** `Async.all`, `Async.settled` and `Link.here` have no signature that says what they read. The bodies of `@catch` count too, and so does `@clock`.
- **Errors:** E1 to E10 and E57, in one body.
- **Owns:** `laros-graph/src/facts/`. **First piece:** an `effect` that assigns a `mut` (E1), all the way to `laros check`. So `graph_errors` and its place in `shown_diagnostics` are there from the first day. The same piece puts `T046` into the errors of one file, where it's missing today.
- **Beside it:** S7, the tester's programs for S3 and S4.

### S3. Summaries, calls and rings · ~1,500 lines
- **Computes** each body as its caller sees it: the 6 steps of Facts, **The carry rule: a summary across a call**, callbacks (also those of a package, which may start a call), methods through an interface, markup that's passed on. Rings of calls in rounds. And **the chain** of an error, from the refused node back to where the op began.
- **Queries:** `callees(item)`, `call_groups()`, `group_of(item)`, `summary(item)`, `error_chain(error)`. `summary` is the wall: a caller runs again only when it changes.
- **Errors:** E1 to E10 and E57 through calls, E11 to E13.
- **Owns:** `laros-graph/src/{summary,calls,chain}/`. **First piece:** `summary(getMyCart)` (P1).
- The chain comes here and not at the end. Otherwise every test of an error would have to be written twice.

### S4. The other checks of one body · ~1,800 lines
- **Computes** nothing new. It asks the facts about places, labels, `?`, needs, who a provider knows, and owners. `raises` and `fails` go to type checking's `catch_report`, which then finishes its checks of a `<Boundary>`.
- **Queries:** the finished `catch_report(item)`. `graph_errors` gets longer.
- **Errors:** E14 to E35, E50, E56, N1 to N9.
- **Owns:** `laros-graph/src/checks/`, a file for each group. **First piece:** `pg` in a `mount` (E14).
- **It splits best**: labels, needs and `?` are three people's work once S3 is in.

### S5. The schedule of server code · ~600 lines
- **Computes** which call starts early, what waits where, and which steps queue (Plan, **The schedule**).
- **Query:** `schedule(item, body)`, from the graph, the facts and the callees' summaries. A new `log.debug` line runs only this one again.
- **No errors.** **Owns:** `laros-graph/src/schedule/`. **First piece:** `getSummary` (P20). It needs S3, nothing in this phase reads it, and it can wait if hands are short.

### S6. The signed-out view · ~500 lines
- **Computes** what an endpoint does with no session, by Keys, **The signed-out view**. It reads `narrowings`, `arm_narrowings` and `blocks_that_leave`, which `infer` keeps.
- **`null` is only the `@identity` value**, and each value whose provider `requires` it, through any chain. A provider that only uses it runs for a guest, and its value counts as Provided.
- **Query:** `signed_out(item)`. It reads the callees' `signed_out`, so rings run in rounds.
- **Errors:** E36. **Owns:** `laros-graph/src/signed_out/`. **First piece:** `recentlyViewed` and `myCart` (P12). Beside it: S5, S8.

### S7. Routes, links and layouts · ~1,100 lines
- **Computes** the list of routes from the file names, each route's page and layouts, the links that a body writes and where each leads, whether a layout places `children` once, and whether a page's first element fits where the layout puts it.
- **Queries:** `route_table()`, `route_entry(route)`, `link_sites(item)`, `link_checks(item)`, `layout_fit(route)`. A new page runs `route_table` and its own entry again, and no other route's.
- **Each link site says where it stands:** in an `href`, a `redirect` or a `navigate`, or in none of them. S11 loads ahead by the `href`s alone, and S13 counts trips by the `redirect`s.
- **Errors:** E37 to E43. **Owns:** `laros-graph/src/routes/`, `laros-graph/src/links/`.
- **First piece:** two pages for one address (E38). It needs no facts, so it starts on the first day.

### S8. Part skeletons · ~1,300 lines
- **Computes** for each body with markup its parts, their steps (the names in an id), each part's key as a formula over the body's parameters, read sites with their awaited regions, gates, stores, first-byte sinks, and `.optimistic` targets.
- **It says what a part is, never whether it ships.** A `match` or an awaited region on a read, or a stream, is a read part (`read_part`). Whether it stays a server's or ships is the plan's to say, per route.
- **Queries:** `skeleton_shape(item)` (parts and steps), `part_skeleton(item)` (formulas and reasons), `skeleton_anchors(item)` (nodes, only for errors and hover). A handler on an element that's a part already changes only the second.
- **Watch:** each text and each attribute of an element keeps a formula of its own (`takers`), since only the route knows which of them the browser has to fill.
- **No errors.** **Owns:** `laros-graph/src/skeleton/`. **First piece:** the skeleton of `CartBadge` with its key (P11).

### S9. Route graphs and keys · ~1,500 lines
- **Computes** the skeletons placed on a route by the 8 steps of Keys, **The placement walk**, ids, what each prop is bound to, `.optimistic` over a layout, and each part's key, signed in and signed out.
- **Queries:** `route_graph(route)`, `optimistic_targets(route)`, `optimistic_under(layout)`, `route_keys(route)`, `key_sources(route, part)`.
- **Watch:** the props' arguments of a component count for the part of its use, unless it's placed as an instance. Forgotten for a built-in like `<Image>`, one visitor's picture goes to everybody.
- **A text of an element becomes a part here** where an answer may leave it to the browser: `Size` with a `width` of the window (Keys, **Route keys**). `part_skeleton` has its formula in the element's `takers`.
- **For the tester:** an awaited value that's passed on as a prop makes the whole component wait, and a personal one makes the whole component personal. That's meant so. `Pii<string>` from an address, and an awaited value in `head` and in a `<Boundary>`, get programs here.
- **Owns:** `laros-graph/src/placed/`. **First piece:** the product page's route graph with ids (P16).
- The first piece is measured: 3 open routes are placed again in 0.15 ms, and 150 in 7 ms. The keys are measured with their piece (Graph, **The cost**).

### S10. What a route refuses · ~900 lines
- **Reads** `route_graph` and `route_keys`. **Queries:** `route_checks(route)`, `covered_everywhere(item)`, `read_gates(function)`.
- **Errors:** the second half of E18, E44 to E49, W1, W2, W4, N10. An error found on several routes is one message with a count.
- **Owns:** `laros-graph/src/route_checks/`. **First piece:** `EmailPreview` (P18). Each case is a file of its own, so two people can share it.

### S11. The page plan · ~1,600 lines
- **Before it begins**, the two plans of point 7 are written by hand.
- **Computes** the copies and who answers, each part's two answers, templates, what must be known before the first byte, who starts each read and how it travels, and cache headers.
- **Query:** `route_plan(route, host)`.
- **Owns:** `laros-graph/src/plan/`. **First piece:** the badge's row (P19), then the 9 parts (P22).
- **An element's row says what the copy leaves to the browser**, its attributes in `left_off` and each such text by a row of its own. The server form reads nothing else (Lowering, **4. server form**, "What a copy leaves to the browser").
- **Still missing in the skeletons:** `@client` above a value in a body. Every part that reads the value ships then too (Plan, **Pins**, "`@client` spreads"), and `part_skeleton` doesn't say it yet. A `@client` above a whole declaration is in its `signature`.
- **For the tester,** the server part, which is a read part that nothing in the browser changes:
  - The badge's `match (cart)` is one on a page without Add to cart, and ships on the product page.
  - `<p>@{p.details}</p>` behind a button in a `Done` arm isn't one, though a read reaches it: it opens without asking a server.
  - An `<article on:click=…>` around an awaited value stays one inside a pane that the browser opens, and its handler ships alone.
  - In the chat, `<Markdown text=@{p.partial} />` stays HTML inside a `match` that ships.

### S12. The cut · ~700 lines
- **Computes** which values, and which of their fields, travel to the browser.
- **Queries:** `field_uses(item)` (in rounds for rings), `browser_fields(function)`, `browser_fields_by_type(type)`. `browser_fields` reads every plan, so no plan may read it.
- **Errors:** E51, N11. **Owns:** `laros-graph/src/cut/`. **First piece:** `field_uses`, which needs only S1 and S3, so it can come early. Then `product.id` (P24).

### S13. Tags, trips and loading ahead · ~800 lines
- **Computes** which save refreshes which read, the trips of actions and of pages, and what a link loads ahead.
- **Queries:** `tag_graph()`, `action_plan(item, body, host)`, `link_plan(route, host)`. `leading_reads` and the marks of the three trip savers aren't in it ([part 5](#5-what-isnt-part-of-it)).
- **Owns:** `laros-graph/src/{tags,trips}/`. **First piece:** the two tag lines (P32), which need only S3.

### S14. Pins, the host and the last warnings · ~1,000 lines
- **Queries:** `pin_checks(item)`, `plan_checks(route, host)`, `app_plan(host)`.
- **Errors:** E52 to E55, W3, W5 to W8, N12. **Owns:** `laros-graph/src/plan_checks/`. **First piece:** `@client` on an awaited value (E53).

### S15. Inspect · ~900 lines
- **Does:** `laros inspect [route] [--trips] [--json]` and `laros check --target`. There's one format for all plans, fixed with the first plan row in S11: the columns of P22 and P23.
- **Owns:** `laros-cli/src/inspect/`, `laros-graph/src/print/`. **First piece:** `laros inspect --graph <item>`, which S1 needs for its tests. It grows with each step.

**Together ~18,000 lines.** For comparison: `laros-types` has about 29,000. If a step passes one and a half times its guess, stop and look at the design (`AGENTS.md`, section 6).

**A rule for all steps:** a check may ask for a fact, an input's property or a host's property, and never for the name of a component or a function. S0's tables are the one place for names. Where a step needs `if name == "Markdown"`, it stops and asks.

---

## 3. The shape of the data

**Fixed by the design already.** It prints the Rust types, so nobody has to invent them:

| What | Where |
|---|---|
| 5 kinds of node: Value, Call, Part, Step, Sink | Graph, **The five kinds of node**. Facts, **The body graph, as data** |
| 7 kinds of link in a body: Uses (with fields), Argument, Control, Inside, Calls, Raises, Writes. The eighth, Refreshes, is built over the app | Graph, **The eight kinds**. Facts, **The body graph, as data** |
| 8 facts: Key (direct, and through an argument), Runs on, Context, Does, Needs, Knows, Awaited, Labels | Graph, **The eight at a glance**. Facts, **Fact values, as data** |
| 13 inputs with their properties, and what each kind of answer covers | Graph, **The inputs** and **What each fill covers**. Plan, **The inputs, as data** |
| `Summary`, with a bottom and a direction for each of its parts | Facts, **Summaries** |
| Skeleton, key formula, route graph | Keys, **What a skeleton holds**, **A part's key formula** and **What it holds** |
| Plan and schedule | Plan, **What one route's plan holds** and **The three instructions, as data** |
| The text of ids, and the 7 letters of markers | Plan, **A part's id, as text** and **Markers** |

**Still open**, each to settle in the first piece of its step:
- How a slot in a summary is written when a callback is passed on twice (S3).
- The printed form of a plan (S15).
- What the formula of a store's field looks like when several reads fill it (S9). A union of the reads is what Plan, **The cut** suggests.

**Recursion.** `body_facts`, `summary`, `signed_out` and `field_uses` need each other's answers round a ring of calls. One query solves a whole ring, with `of_ring` in `queries/graph/calls.rs`, and salsa meets no cycle. `catch_facts`, `catch_graph` and `route_keys` (a component that shows itself) can meet themselves too, and see whether a ring's query covers them. If not, they get salsa's `cycle_fn` and `cycle_initial`, as `unfit_in` and `inhabited` have today.
- **Why it ends:** each part of a summary moves one way only (Facts, **Summaries**), and the sets are finite, because a term inside a ring that would grow becomes `Any` (Facts, **Why the rounds always end: widening**).
- **What must be tested:** a generated ring of 300 functions, in which each passes the next one's callback on, ends in well under a second. Salsa's own rounds panic after 200.
- **A union, never a difference:** no fact may remove an element that a round before had put in. Where the design takes something away, as in the signed-out view, it's a query of its own over finished summaries.

**No positions** in the graph, the facts, summaries, skeletons, route graphs, keys, plans and schedules. A node knows where it comes from as an id of the tree (`ExprId`, `PatId` and so on), never as a span. Positions come in only in `graph_diagnostics_for(file)` and in what inspect prints.

**The same order every time:**
- Nodes stand in written order, links by cause, sets as sorted slices without doubles.
- Interned ids are never compared by their number, only by what they stand for, because the number depends on who asked first.
- A hash map may be used to look something up, and never to go through. Clippy has a lint for that, `iter_over_hash_type`. Whoever builds S1 checks that it sees `FxHashMap` too.
- The chain that's printed is the one with the fewest steps, then the first in written order. "The first one found" isn't an answer.

---

## 4. Every error and warning

**Before you build a row, read its rule in the design.** The column "Rule" says where it stands: a **case** is one of Graph, **The ten cases**, a name with a number is a rule under that heading in *Language*, and *API* has its own numbers.

**"Marked"** names the example that has the error in the design, by its heading in `crates/laros-db/tests/doc_examples/marked_lines.txt`. **"Tried"** says how many wrong programs, out of 412 that the finished type checker was asked about, it rightly left to this row: 20 in all. They're among the likeliest mistakes, so their messages deserve the most care.

A code goes by its area (API, 20.3, "Codes"): `A` for access, `E` for effects (what code may do where it runs), `L` for labels, `P` for the plan, `F` for routes, `R` for `?` and `match`, `G` for the configuration. Never by "the graph".

| # | Error | Rule | Marked, tried | Step |
|---|---|---|---|---|
| E1 | An `effect` or a task changes state, also through a function | Case 4 | *Contexts*, *Worked example: one mistake, from its fact to its message*, tried 2 | S2, S3 |
| E2 | Markup starts a call or a read, like `match (getReviews(id))` | Case 4. Contexts, 8 | *Contexts 2*, tried 1 | S2 |
| E3 | A lambda for `filter` and the like changes state | Case 4 | Tried 1 | S2 |
| E4 | An argument of `log` does something | Contexts | *Logging* | S2 |
| E5 | A function that's kept isn't pure | Contexts | *Functions as values*, *Functions as values 2* | S2, S3 |
| E6 | An `.optimistic` change reads state | API, 10.6 | *`run.optimistic(value, change)` and `form.optimistic(value, change)`* | S2 |
| E7 | A handler calls a write directly: `on:click=@{() => addTodo(input)}` | Reads and writes, 1 | Tried 1 | S2 |
| E8 | A handler waits: `sleep`, `upload.text()`, a promise | Calls, 7 to 9 | Tried 1 | S2, S3 |
| E9 | `dom` in a component's body, on a server, in a worker | Case 4 | | S2 |
| E10 | An initializer starts a run | Case 4 | | S2 |
| E57 | A `db/` function reads what it has to take as a parameter: the visitor's time zone, or a provided value through a helper. One marked `@reads` reads the clock or a random value, also through a helper | What a module shares, 6 | | S2 |
| E11 | A constant needs itself, also over files and functions | Constants, 6 | *Constants* | S3 |
| E12 | A call alone on a line does nothing | Statements, 3 | *A value nothing uses*, tried 4 | S3 |
| E13 | A plain value reads changing state through a function | Constants, 2 | | S3 |
| E14 | Code must run where it can't: `pg` in `mount`, `http.get` or `env` in a component or a worker, also through helpers and methods | Case 3 | *Where a package can run*, *7.4 Where a package can run* | S4 |
| E15 | A `?` is missing, also where only the platform can fail: `db.products.byId(id)?.price`. The text says that it goes behind the whole chain | Facts, **What the engine checks, and what it leaves to the route steps** | Tried 2 | S4 |
| E16 | A `?` has nothing to pass on | The same | Tried 1 | S4 |
| E17 | A `@catch` names a case that nothing in it raises | Errors | *A `@catch`, in two queries of its own*, tried 1 | S4 |
| E18 | A `match` on a status doesn't name `Limited`, or a refusal that the page doesn't cover | Graph, below **The ten cases** | | S4, S10 |
| E19 | A `Password` in state, or as a component's `T` | API, 4.2 | Tried 2 | S4 |
| E20 | A `Pii` or a masked key goes into a URL, a metric's label, a cookie, a tag, a push or a package. A `Pii` may go into a `local` field only when every read it came from is `@device` | Case 5 | | S4 |
| E21 | A method of an own `impl` on a labeled value, like `Pii<Basket>`, logs, saves or sends | Labels, 1 | | S4 |
| E22 | `@reads` that writes. An `after response` in a read, also one that only logs. `Idempotency.key` outside of a write | Facts, **Does** | | S4 |
| E23 | A `@get` function writes | Case 4 | *What a GET may do* | S4 |
| E24 | A provider that knows who's signed in through a call. An `@identity` function that calls one naming a provided value | Graph, **Knows** | *Rules* | S4 |
| E25 | Providers need each other in a circle | requires, 6 | | S4 |
| E26 | A provider reaches a `@rateLimit` | API, 5.3 | | S4 |
| E27 | Server code or a `@schedule` function needs a provider that nothing covers, or a limit `by: Ip` | Case 7 | | S4 |
| E28 | `asOwner` where there's a visitor | API, 5.3 | | S4 |
| E29 | An `expose` function takes an `Owned`, and the owner checks | API, 5.3 | | S4 |
| E30 | `time.zone()` where no browser sent the request | Case 2. API, 3.3 | | S4 |
| E31 | `push.subscribe()` after a wait, `prompt.show()` outside of a click | Facts, **The contexts table, and the context check** | | S4 |
| E32 | A function that returns a `Stream` sets a cookie | Case 2 | | S4 |
| E33 | `provide` of a type that no provider returns | Provided values | Tried 1 | S4 |
| E34 | `notFound`, `raise` or `redirect` where nothing can carry it out: a handler, an `effect`, a `lib/` function | raise and notFound | | S4 |
| E35 | `@get` outside of `route.server.lr`. A tag named like a destination | API, 13.3 | | S4 |
| E36 | A `@public` endpoint, whether a read, a write or a raw route, can hand a `Pii` to a visitor who isn't signed in | Case 5. Keys, **What reads it** | *Personal data and public reads*, *4.1 `Pii<T>`*, tried 1 | S6 |
| E37 | A page's parameter that no folder names | Parameters, 5 | Tried 1 | S7 |
| E38 | Two pages for one address, like `pricing/page.lr` in two route groups | API, 13.3 | | S7 |
| E39 | A folder inside a catch-all | Parameters, 5 | | S7 |
| E40 | A link that leads nowhere | API, 1.15 | Tried 1 | S7 |
| E41 | A layout doesn't place `children` exactly once outside of branches, also through a component or as an attribute | Slots, 6 | | S7 |
| E42 | A page's element doesn't fit where its layout puts it | Compiler, **A page inside its layouts: `layout_fit`** | *A page inside its layouts: `layout_fit`* | S7 |
| E43 | A parameter of `not-found.lr` that's no `string` | Parameters | | S7 |
| E44 | A status, a `head` or a redirect is decided by something that a server doesn't know | Case 2 | | S10 |
| E45 | An `await` that a server can't finish | Case 2 | | S10 |
| E46 | An awaited part in a row that `.optimistic` creates | Case 6 | | S10 |
| E47 | A page doesn't require what it renders, or doesn't repeat its layout's `requires` | Case 7 | | S10 |
| E48 | A store without its element above it, like `uses Toasts` without `<Toasts>` | Case 8 | | S10 |
| E49 | Two `url` fields of one name that differ | url and local, 3 | | S10 |
| E50 | A provider changes something: it saves, starts or clears a session, or sets a second cookie or one from another file. (Its own cookie always comes before the first byte, so that can't go wrong) | API, 6.3, rule 4. Graph, **No provider starts or clears a session** | | S4 |
| E51 | A value that code in the browser reads can't travel | Case 1 | | S12 |
| E52 | A client file's function in a part that a server fills | Case 3 | | S14 |
| E53 | `@shared` or `@client` can't hold (5 conditions) | Case 9. Plan, **Pins: when, against which facts, and the error when one can't hold** | | S14 |
| E54 | The host or the build can't do it | Case 10 | | S14 |
| E55 | A metric's labels have more combinations than `budgets { labelCombinations }` allows | API, 16.2 | | S14 |
| E56 | A package's write in a service call without its idempotency key | API, 20.3 | | S4 |

The warnings are those of Graph, **The warnings**, with the same numbers. The lints stand in API, 20.3, under **Lints**.

| # | Warning or lint | Step |
|---|---|---|
| W1, W2, W4 | A read for each row. An `await` for each row. An `await` in a layout | S10 |
| W3 | A part opens only once its data is there | S14 |
| W5, W6, W7, W8 | The outbox (`sources.outbox()`) is never shown. Too many tags for the host. A validator that never runs. A deadline longer than the host's limit | S14 |
| N1, N2, N3 | `failedArmDoesNothing`, `failedArmRaisesGaveUp`, `runInFailedArm` | S4 |
| N4 to N9 | `missingAuthorizationCheck`, `claimIntoSession`, `missingOwner`, `callKeyedByTurn`, `keyInSource`, `groupReferenceInText`. The last two need no graph: a first task for anybody | S4 |
| N10, N11, N12 | `gateWiderThanRead`, `piiByTypeFallback`, `noUpdateNotice` | S10, S12, S14 |

**The count:** 57 errors, 8 warnings and 12 lints are 77 rows.

**Programs that a row has to have**, because the rule is easy to get half right:

E1, a task that changes state. It runs after its handler has finished, so it may not:
```
mut number sent = 0
Action<File, void, UploadError> up = action((File f) => { sent += 1  return save(f) })
```

E36, a write, a raw route, and a `Pii` behind a provider that only uses the visitor, which runs for a guest too:
```
@public expose function User open(string token) {
  db.invites.markOpened(token)?
  return db.users.byInvite(token)?
}

@public function Response all(Request req) {
  return Response(200, body: text.csv(db.users.all()?), type: "text/csv")
}

@provides function Shop? shop(Request req) uses Viewer? { … }
@public expose function Contact? contact() uses Shop? {
  return match (Shop) { null => null  Shop s => db.shops.contact(s.id)? }
}
```
The correct neighbours of E36 are a read that `requires` a session, one that `requires ApiClient`, and a value sent with `reveal`: none of them has an error.

---

## 5. What isn't part of it

| Not now | Comes with |
|---|---|
| Style rules, collections, the accessibility rules, an `@allow` that silences nothing | Phase 4 |
| JavaScript, HTML bytes, markers in the page, data blocks, encoders, stubs, the server's sequence of a body, `plan_tables`, `lowerable` | Phase 5. The graph gives ids, letters and the schedule **as data** |
| The three trip savers with their marks in the plan and `leading_reads`, frames, the morph, the outbox, offline shells, streams, the download size, the host's files, hot reload | Phase 6 |
| `laros.manifest.json` and what it compares, the build report | Phase 6 |
| Hover, `call_index`, `callers_of`, `laros fix`, the one-trip function and the move rule | Phase 7 |
| Everything in Graph, **The items marked later**: the edge, translations, lists that are only reordered, the automatic merge | Not in version 1 |

**Decided later: `<Markdown>` in a list that `.optimistic` can change**, like the comments of `apps/docs`. By the ships rules those rows are code, so the parser ships, and the plan says that it does. The design makes an exception for this one component (API, 14.3 **Built-in components**, its row for a list that `.optimistic` can change). Nobody builds it now: it's decided when `<Markdown>` is built and its size is known.

---

## 6. What could be simpler

A codebase grows by its special cases. These parts of the design need much code for something that few apps would notice. That few would is a judgement, not a measurement.

| What | Saves | What it costs |
|---|---|---|
| **The three trip savers** (Graph, **The three trip savers**) come with the runtime that carries them out. **Planned that way here** | ~400 lines now | Nothing now, because nobody would read their marks. They stay in version 1 |
| **The move rule** comes with `laros fix`. **Planned that way here** | ~300 lines now | Nothing now: only `laros fix` and hover read it |
| **The zone's third answer**, "the server when the request carried it, the browser otherwise" (Plan, **Who fills it first**): take "the browser" wherever the fill isn't surely for one request that carried it | ~150 lines, and one case in every table | A time in the visitor's zone comes a moment later on some pages. Better as in the design. Name it only if S11 gets too big |
| **`piiByTypeFallback` and counting per type** (Plan, **The cut**): count the whole type and leave the lint out | ~150 lines | A few fields too many travel, unseen. Better kept: it's about personal data |
| **W6 and W7** last of all | ~250 lines, if the phase has to end | Rare in small apps. They're in the count, so leaving them out is the owner's word, not a builder's |
| **`key_sources` without the lifetime's source** | ~100 lines | One line less in inspect |

---

## 7. The risks

Nothing is measured yet.

| Risk | What shows it early | What to do |
|---|---|---|
| **Placing skeletons is too slow.** A part added in the root layout places all 150 routes again. The design itself calls the step unproven | S9's first piece, with 150 generated routes | Only open routes in the editor. Then the design's fallback for components that get nothing personal and no state (Graph, **The cost**) |
| **One edit reaches far.** An error check of one item reads `covered_everywhere`, and with it every route that places the item | A firewall test in S10: an edit on another page leaves `match_report` alone | The answer is a small set that mostly comes out equal, so the wall holds |
| **A ring doesn't end** | The ring of 300 functions in S3 | Done: one query of our own solves a whole ring, since salsa panics after 200 rounds |
| **An answer that depends on who asks first** | Point 6 of part 1, from S3 on and not at the end | A ring is always solved in the same order. Bottoms and joins from the table in Facts, **Summaries**, and nothing read from a round that isn't finished |
| **A deep chain of calls** fills the stack, one query inside the next | The chain of 100,000 in S3 | `maybe_grow` in the queries that follow calls (Facts, **Queries, and what an edit rebuilds**, "Stack depth") |
| **One mistake, 150 messages** | The two errors in a root layout, E47 and E48, in S10 | Merge by the refused end and the start, and print the count (Keys, **Case 7, on every route**) |
| **False errors.** The graph refuses code that got through type checking, so one wrong rule hits every app at once | `errors_left.txt` after each piece | A check that gives an error on a sample app doesn't land |
| **One visitor's data in a shared copy.** No error shows it, and the page looks right to whoever built it | Point 9 of part 1, with the first plans of S11 | An input that nobody thought of counts as not covered. A part too personal costs a request, a part too shared is a leak |
| **The facts of `infer` that nobody has read yet** are wrong or missing | S1's walk is their first reader | Keep hours for type checking until S4 ends |
| **The plan grows special cases** | Any `if` on a name, any step at one and a half times its guess | Stop, and ask `laros-design-reviewer` |
| **The rules were never checked on a whole set of pages** (Roadmap and open questions → **Known risks**) | The plans written by hand before S11, then the 16 apps through inspect, read by a person | The design gets mended first, within the day, and then the code |

**The order that lowers the risk most:** S1 to S3 for the product page alone, then straight on to S8, S9 and the first piece of S11 for that one page, and only then the width of S4 and S10. So the whole way from code to plan stands early, and the unproven step gets measured in the first third.
