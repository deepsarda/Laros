# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43745 lines). Use exact line numbers with `read_file`.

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
- **L1574**: Pages
- **L2660**: Data
- **L5528**: Delivery
- **L6038**: More features
- **L6631**: Shipping

## L7187: Language specification
- **L7195**: Sections
- **L7213**: Related topics in other tabs
- **L7228**: How to read this specification
- **L7324**: Lexical structure
- **L7996**: Types
- **L9155**: Declarations
- **L9899**: Expressions
- **L10542**: Statements
- **L10911**: Patterns
- **L11133**: Errors
- **L11327**: Markup
- **L12006**: Styles
- **L12231**: Effects and contexts
- **L12677**: Modules
- **L13145**: Attributes

## L13292: API reference
- **L13300**: Sections
- **L13330**: Related topics in other tabs
- **L13342**: How to read an entry
- **L13365**: The rules every API follows
- **L13395**: One name for one concept
- **L13429**: The example app
- **L13555**: 1. Values: the built-in types and their members
- **L14178**: 2. Failures: results, errors, statuses and deadlines
- **L14451**: 3. The common modules
- **L14761**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15030**: 5. Server functions, endpoints and raw routes
- **L15669**: 6. Sign-in, providers and cookies
- **L16639**: 7. Other services: `http` and npm packages
- **L17196**: 8. Data: the database, tags and freshness
- **L17263**: 9. Live values: reads, streams and their states
- **L17349**: 10. Actions, saves and streams
- **L18057**: 11. Forms, drafts and uploads
- **L18465**: 12. Components, state and the browser
- **L18695**: 13. Pages, navigation, the head, and files
- **L19171**: 14. Markup, built-in components, bindings and styling
- **L19385**: 15. The platform: new builds, offline, workers, web push and installing
- **L19925**: 16. Observability: logs, metrics, traces and browser logs
- **L20057**: 17. Configuration, setting by setting
- **L20375**: 18. Hosts, browsers, downloads and the wire
- **L20767**: 19. Tests
- **L20956**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21421**: The names table

## L23028: The graph
- **L23045**: Sections
- **L23083**: Related topics in other tabs
- **L23098**: 1. The idea on one page
- **L23318**: 2. Words
- **L23398**: 3. Inputs and keys
- **L23551**: 4. Pages: copies and the two answers
- **L24217**: 5. Copies over time: validity and freshness
- **L24374**: 6. Where code may run: places, client files and packages
- **L24536**: 7. Reaction speed: the one measure
- **L24614**: 8. Loading ahead
- **L24708**: 9. Trips
- **L24860**: 10. Privacy: nothing of one visitor reaches another
- **L24950**: 11. Failures: where they show
- **L25086**: 12. Streams, Stop and built-in components
- **L25182**: 13. Forms, passwords and drafts
- **L25300**: 14. Offline, the service worker, push, install and workers
- **L25431**: 15. Download size, browsers and dates
- **L25551**: 16. Errors: one rule
- **L25718**: 17. Lifecycles
- **L25860**: 18. Hover, laros inspect and the build report
- **L26020**: 19. Where the graph sits in the pipeline
- **L26044**: 20. Nodes and bodies
- **L26107**: 21. Links
- **L26143**: 22. Facts
- **L26449**: 23. What links become: the mechanism table
- **L26602**: 24. Server code: the schedule
- **L26700**: 25. Building it, and keeping it current
- **L26756**: 26. The items marked later

## L26950: Compiler
- **L26956**: Sections
- **L26981**: Related topics in other tabs
- **L26993**: 1. What this tab is
- **L27026**: 2. The pipeline
- **L27082**: 3. Five details
- **L27159**: 4. Error nodes
- **L27184**: 5. The graph, as a stage
- **L27205**: 6. What the compiler reads from outside
- **L27235**: 7. Lowering and the emitters: the two output forms
- **L28278**: 8. The language server
- **L28339**: 9. Incremental builds and the 50 ms target
- **L29112**: 10. The front end
- **L30094**: 11. Type checking
- **L30881**: 12. Diagnostics
- **L31382**: 13. The fact engine
- **L32439**: 14. Keys and the route graph
- **L33348**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34399**: 16. Styles and content
- **L35289**: 17. The server runtime: how a server builds and sends a page
- **L36636**: 18. The browser runtime, and the other modules
- **L37917**: 19. The tools built on the compiler
- **L38915**: 20. The parse-back check

## L39682: Runtime
- **L39700**: Sections
- **L39717**: Related topics in other tabs
- **L39733**: Tasks, lifetimes and modules
- **L39813**: Calls and the envelope
- **L39983**: The wire format
- **L40179**: Frames
- **L40345**: The browser runtime: attaching and updating
- **L40508**: Failures and retries
- **L40728**: Writes and idempotency
- **L40913**: The outbox
- **L40961**: Jobs
- **L41059**: Identity in the runtime
- **L41184**: The service worker and the device store
- **L41310**: The server process

## L41391: Security
- **L41397**: Sections
- **L41413**: Related topics in other tabs
- **L41426**: What it protects against
- **L41481**: Trust boundaries
- **L41535**: Providers
- **L41680**: Endpoints and authority
- **L41761**: Page gates
- **L41866**: Owners
- **L41953**: Sensitive data
- **L42039**: Requests from other sites
- **L42142**: Output and the Content Security Policy
- **L42240**: Outside services and webhooks
- **L42333**: What isn't covered yet

## L42387: Deployment
- **L42393**: Sections
- **L42407**: Related topics in other tabs
- **L42420**: What outlives a build
- **L42444**: Hosts and their places
- **L42517**: Place properties
- **L42562**: The manifest
- **L42766**: The compatibility window
- **L42994**: The update flow
- **L43001**: Stored data and time
- **L43020**: Build output
- **L43062**: The build report

## L43174: Technology we reuse
- **L43180**: What Laros builds
- **L43195**: Compiler and editor tools
- **L43224**: Build and server
- **L43240**: Browser runtime
- **L43258**: Data, jobs and storage
- **L43269**: Assets, content and translations
- **L43285**: Quality, testing and observability
- **L43298**: Browser features
- **L43317**: Standards
- **L43331**: Where each tool runs
- **L43353**: Hosts
- **L43359**: Rules for reused tools

## L43433: Roadmap and open questions
- **L43437**: Sections
- **L43448**: What ships when
- **L43544**: Known gaps
- **L43613**: Awaiting confirmation
- **L43633**: Open questions, in blocking order
- **L43655**: Known risks
- **L43728**: Settle while building
