# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43348 lines). Use exact line numbers with `read_file`.

## L1: Laros — Design Document

## L11: Overview
- **L15**: A first look
- **L58**: Where each part of a page runs
- **L72**: No hydration
- **L80**: Things you can't forget
- **L95**: Things Laros handles for you
- **L104**: How this document is organized
- **L126**: About this document

## L141: Goals, ideals and philosophy
- **L145**: Goals
- **L172**: Ideals
- **L190**: Philosophy

## L241: Guide
- **L252**: Sections
- **L266**: Related topics in other tabs
- **L280**: Getting started
- **L564**: The language
- **L1543**: Pages
- **L2628**: Data
- **L5481**: Delivery
- **L5989**: More features
- **L6576**: Shipping

## L7132: Language specification
- **L7140**: Sections
- **L7158**: Related topics in other tabs
- **L7173**: How to read this specification
- **L7269**: Lexical structure
- **L7939**: Types
- **L9070**: Declarations
- **L9788**: Expressions
- **L10398**: Statements
- **L10766**: Patterns
- **L10978**: Errors
- **L11171**: Markup
- **L11824**: Styles
- **L12049**: Effects and contexts
- **L12491**: Modules
- **L12987**: Attributes

## L13134: API reference
- **L13142**: Sections
- **L13172**: Related topics in other tabs
- **L13184**: How to read an entry
- **L13207**: The rules every API follows
- **L13237**: One name for one concept
- **L13271**: The example app
- **L13397**: 1. Values: the built-in types and their members
- **L13999**: 2. Failures: results, errors, statuses and deadlines
- **L14271**: 3. The common modules
- **L14579**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14842**: 5. Server functions, endpoints and raw routes
- **L15478**: 6. Sign-in, providers and cookies
- **L16448**: 7. Other services: `http` and npm packages
- **L16965**: 8. Data: the database, tags and freshness
- **L17030**: 9. Live values: reads, streams and their states
- **L17116**: 10. Actions, saves and streams
- **L17793**: 11. Forms, drafts and uploads
- **L18200**: 12. Components, state and the browser
- **L18431**: 13. Pages, navigation, the head, and files
- **L18896**: 14. Markup, built-in components, bindings and styling
- **L19108**: 15. The platform: new builds, offline, workers, web push and installing
- **L19638**: 16. Observability: logs, metrics, traces and browser logs
- **L19770**: 17. Configuration, setting by setting
- **L20070**: 18. Hosts, browsers, downloads and the wire
- **L20462**: 19. Tests
- **L20638**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21089**: The names table

## L22671: The graph
- **L22688**: Sections
- **L22726**: Related topics in other tabs
- **L22741**: 1. The idea on one page
- **L22961**: 2. Words
- **L23041**: 3. Inputs and keys
- **L23194**: 4. Pages: copies and the two answers
- **L23857**: 5. Copies over time: validity and freshness
- **L24014**: 6. Where code may run: places, client files and packages
- **L24176**: 7. Reaction speed: the one measure
- **L24254**: 8. Loading ahead
- **L24348**: 9. Trips
- **L24500**: 10. Privacy: nothing of one visitor reaches another
- **L24590**: 11. Failures: where they show
- **L24726**: 12. Streams, Stop and built-in components
- **L24822**: 13. Forms, passwords and drafts
- **L24939**: 14. Offline, the service worker, push, install and workers
- **L25070**: 15. Download size, browsers and dates
- **L25190**: 16. Errors: one rule
- **L25357**: 17. Lifecycles
- **L25499**: 18. Hover, laros inspect and the build report
- **L25659**: 19. Where the graph sits in the pipeline
- **L25683**: 20. Nodes and bodies
- **L25746**: 21. Links
- **L25782**: 22. Facts
- **L26087**: 23. What links become: the mechanism table
- **L26240**: 24. Server code: the schedule
- **L26338**: 25. Building it, and keeping it current
- **L26395**: 26. The items marked later

## L26589: Compiler
- **L26595**: Sections
- **L26620**: Related topics in other tabs
- **L26632**: 1. What this tab is
- **L26665**: 2. The pipeline
- **L26721**: 3. Five details
- **L26797**: 4. Error nodes
- **L26822**: 5. The graph, as a stage
- **L26843**: 6. What the compiler reads from outside
- **L26871**: 7. Lowering and the emitters: the two output forms
- **L27913**: 8. The language server
- **L27974**: 9. Incremental builds and the 50 ms target
- **L28748**: 10. The front end
- **L29721**: 11. Type checking
- **L30513**: 12. Diagnostics
- **L30998**: 13. The fact engine
- **L31995**: 14. Keys and the route graph
- **L32909**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33963**: 16. Styles and content
- **L34853**: 17. The server runtime: how a server builds and sends a page
- **L36200**: 18. The browser runtime, and the other modules
- **L37478**: 19. The tools built on the compiler
- **L38473**: 20. The parse-back check

## L39283: Runtime
- **L39301**: Sections
- **L39318**: Related topics in other tabs
- **L39334**: Tasks, lifetimes and modules
- **L39414**: Calls and the envelope
- **L39584**: The wire format
- **L39780**: Frames
- **L39946**: The browser runtime: attaching and updating
- **L40109**: Failures and retries
- **L40329**: Writes and idempotency
- **L40514**: The outbox
- **L40562**: Jobs
- **L40660**: Identity in the runtime
- **L40785**: The service worker and the device store
- **L40911**: The server process

## L40992: Security
- **L40998**: Sections
- **L41014**: Related topics in other tabs
- **L41027**: What it protects against
- **L41082**: Trust boundaries
- **L41136**: Providers
- **L41281**: Endpoints and authority
- **L41362**: Page gates
- **L41467**: Owners
- **L41554**: Sensitive data
- **L41640**: Requests from other sites
- **L41743**: Output and the Content Security Policy
- **L41841**: Outside services and webhooks
- **L41934**: What isn't covered yet

## L41988: Deployment
- **L41994**: Sections
- **L42008**: Related topics in other tabs
- **L42021**: What outlives a build
- **L42045**: Hosts and their places
- **L42118**: Place properties
- **L42163**: The manifest
- **L42367**: The compatibility window
- **L42595**: The update flow
- **L42602**: Stored data and time
- **L42621**: Build output
- **L42663**: The build report

## L42775: Technology we reuse
- **L42781**: What Laros builds
- **L42796**: Compiler and editor tools
- **L42826**: Build and server
- **L42842**: Browser runtime
- **L42860**: Data, jobs and storage
- **L42871**: Assets, content and translations
- **L42887**: Quality, testing and observability
- **L42900**: Browser features
- **L42919**: Standards
- **L42933**: Where each tool runs
- **L42955**: Hosts
- **L42961**: Rules for reused tools

## L43036: Roadmap and open questions
- **L43040**: Sections
- **L43051**: What ships when
- **L43147**: Known gaps
- **L43216**: Awaiting confirmation
- **L43236**: Open questions, in blocking order
- **L43258**: Known risks
- **L43331**: Settle while building
