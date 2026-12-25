# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43188 lines). Use exact line numbers with `read_file`.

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
- **L563**: The language
- **L1542**: Pages
- **L2627**: Data
- **L5480**: Delivery
- **L5988**: More features
- **L6575**: Shipping

## L7131: Language specification
- **L7139**: Sections
- **L7157**: Related topics in other tabs
- **L7172**: How to read this specification
- **L7266**: Lexical structure
- **L7862**: Types
- **L8991**: Declarations
- **L9659**: Expressions
- **L10270**: Statements
- **L10637**: Patterns
- **L10848**: Errors
- **L11041**: Markup
- **L11680**: Styles
- **L11905**: Effects and contexts
- **L12347**: Modules
- **L12835**: Attributes

## L12982: API reference
- **L12990**: Sections
- **L13020**: Related topics in other tabs
- **L13032**: How to read an entry
- **L13055**: The rules every API follows
- **L13085**: One name for one concept
- **L13119**: The example app
- **L13245**: 1. Values: the built-in types and their members
- **L13847**: 2. Failures: results, errors, statuses and deadlines
- **L14119**: 3. The common modules
- **L14425**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14688**: 5. Server functions, endpoints and raw routes
- **L15324**: 6. Sign-in, providers and cookies
- **L16294**: 7. Other services: `http` and npm packages
- **L16811**: 8. Data: the database, tags and freshness
- **L16876**: 9. Live values: reads, streams and their states
- **L16962**: 10. Actions, saves and streams
- **L17639**: 11. Forms, drafts and uploads
- **L18046**: 12. Components, state and the browser
- **L18277**: 13. Pages, navigation, the head, and files
- **L18742**: 14. Markup, built-in components, bindings and styling
- **L18954**: 15. The platform: new builds, offline, workers, web push and installing
- **L19484**: 16. Observability: logs, metrics, traces and browser logs
- **L19616**: 17. Configuration, setting by setting
- **L19916**: 18. Hosts, browsers, downloads and the wire
- **L20308**: 19. Tests
- **L20484**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20934**: The names table

## L22516: The graph
- **L22533**: Sections
- **L22571**: Related topics in other tabs
- **L22586**: 1. The idea on one page
- **L22806**: 2. Words
- **L22886**: 3. Inputs and keys
- **L23039**: 4. Pages: copies and the two answers
- **L23702**: 5. Copies over time: validity and freshness
- **L23859**: 6. Where code may run: places, client files and packages
- **L24021**: 7. Reaction speed: the one measure
- **L24099**: 8. Loading ahead
- **L24193**: 9. Trips
- **L24345**: 10. Privacy: nothing of one visitor reaches another
- **L24435**: 11. Failures: where they show
- **L24571**: 12. Streams, Stop and built-in components
- **L24667**: 13. Forms, passwords and drafts
- **L24784**: 14. Offline, the service worker, push, install and workers
- **L24915**: 15. Download size, browsers and dates
- **L25035**: 16. Errors: one rule
- **L25202**: 17. Lifecycles
- **L25344**: 18. Hover, laros inspect and the build report
- **L25504**: 19. Where the graph sits in the pipeline
- **L25528**: 20. Nodes and bodies
- **L25591**: 21. Links
- **L25627**: 22. Facts
- **L25932**: 23. What links become: the mechanism table
- **L26085**: 24. Server code: the schedule
- **L26183**: 25. Building it, and keeping it current
- **L26240**: 26. The items marked later

## L26434: Compiler
- **L26440**: Sections
- **L26465**: Related topics in other tabs
- **L26477**: 1. What this tab is
- **L26510**: 2. The pipeline
- **L26566**: 3. Five details
- **L26642**: 4. Error nodes
- **L26667**: 5. The graph, as a stage
- **L26688**: 6. What the compiler reads from outside
- **L26716**: 7. Lowering and the emitters: the two output forms
- **L27758**: 8. The language server
- **L27819**: 9. Incremental builds and the 50 ms target
- **L28593**: 10. The front end
- **L29559**: 11. Type checking
- **L30351**: 12. Diagnostics
- **L30835**: 13. The fact engine
- **L31832**: 14. Keys and the route graph
- **L32746**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33800**: 16. Styles and content
- **L34690**: 17. The server runtime: how a server builds and sends a page
- **L36037**: 18. The browser runtime, and the other modules
- **L37315**: 19. The tools built on the compiler
- **L38313**: 20. The parse-back check

## L39123: Runtime
- **L39141**: Sections
- **L39158**: Related topics in other tabs
- **L39174**: Tasks, lifetimes and modules
- **L39254**: Calls and the envelope
- **L39424**: The wire format
- **L39620**: Frames
- **L39786**: The browser runtime: attaching and updating
- **L39949**: Failures and retries
- **L40169**: Writes and idempotency
- **L40354**: The outbox
- **L40402**: Jobs
- **L40500**: Identity in the runtime
- **L40625**: The service worker and the device store
- **L40751**: The server process

## L40832: Security
- **L40838**: Sections
- **L40854**: Related topics in other tabs
- **L40867**: What it protects against
- **L40922**: Trust boundaries
- **L40976**: Providers
- **L41121**: Endpoints and authority
- **L41202**: Page gates
- **L41307**: Owners
- **L41394**: Sensitive data
- **L41480**: Requests from other sites
- **L41583**: Output and the Content Security Policy
- **L41681**: Outside services and webhooks
- **L41774**: What isn't covered yet

## L41828: Deployment
- **L41834**: Sections
- **L41848**: Related topics in other tabs
- **L41861**: What outlives a build
- **L41885**: Hosts and their places
- **L41958**: Place properties
- **L42003**: The manifest
- **L42207**: The compatibility window
- **L42435**: The update flow
- **L42442**: Stored data and time
- **L42461**: Build output
- **L42503**: The build report

## L42615: Technology we reuse
- **L42621**: What Laros builds
- **L42636**: Compiler and editor tools
- **L42666**: Build and server
- **L42682**: Browser runtime
- **L42700**: Data, jobs and storage
- **L42711**: Assets, content and translations
- **L42727**: Quality, testing and observability
- **L42740**: Browser features
- **L42759**: Standards
- **L42773**: Where each tool runs
- **L42795**: Hosts
- **L42801**: Rules for reused tools

## L42876: Roadmap and open questions
- **L42880**: Sections
- **L42891**: What ships when
- **L42987**: Known gaps
- **L43056**: Awaiting confirmation
- **L43076**: Open questions, in blocking order
- **L43098**: Known risks
- **L43171**: Settle while building
