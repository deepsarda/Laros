# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43653 lines). Use exact line numbers with `read_file`.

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
- **L9880**: Expressions
- **L10523**: Statements
- **L10892**: Patterns
- **L11114**: Errors
- **L11308**: Markup
- **L11987**: Styles
- **L12212**: Effects and contexts
- **L12658**: Modules
- **L13126**: Attributes

## L13273: API reference
- **L13281**: Sections
- **L13311**: Related topics in other tabs
- **L13323**: How to read an entry
- **L13346**: The rules every API follows
- **L13376**: One name for one concept
- **L13410**: The example app
- **L13536**: 1. Values: the built-in types and their members
- **L14159**: 2. Failures: results, errors, statuses and deadlines
- **L14432**: 3. The common modules
- **L14742**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15011**: 5. Server functions, endpoints and raw routes
- **L15650**: 6. Sign-in, providers and cookies
- **L16620**: 7. Other services: `http` and npm packages
- **L17177**: 8. Data: the database, tags and freshness
- **L17242**: 9. Live values: reads, streams and their states
- **L17328**: 10. Actions, saves and streams
- **L18036**: 11. Forms, drafts and uploads
- **L18444**: 12. Components, state and the browser
- **L18675**: 13. Pages, navigation, the head, and files
- **L19151**: 14. Markup, built-in components, bindings and styling
- **L19365**: 15. The platform: new builds, offline, workers, web push and installing
- **L19905**: 16. Observability: logs, metrics, traces and browser logs
- **L20037**: 17. Configuration, setting by setting
- **L20355**: 18. Hosts, browsers, downloads and the wire
- **L20747**: 19. Tests
- **L20936**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21401**: The names table

## L23007: The graph
- **L23024**: Sections
- **L23062**: Related topics in other tabs
- **L23077**: 1. The idea on one page
- **L23297**: 2. Words
- **L23377**: 3. Inputs and keys
- **L23530**: 4. Pages: copies and the two answers
- **L24193**: 5. Copies over time: validity and freshness
- **L24350**: 6. Where code may run: places, client files and packages
- **L24512**: 7. Reaction speed: the one measure
- **L24590**: 8. Loading ahead
- **L24684**: 9. Trips
- **L24836**: 10. Privacy: nothing of one visitor reaches another
- **L24926**: 11. Failures: where they show
- **L25062**: 12. Streams, Stop and built-in components
- **L25158**: 13. Forms, passwords and drafts
- **L25275**: 14. Offline, the service worker, push, install and workers
- **L25406**: 15. Download size, browsers and dates
- **L25526**: 16. Errors: one rule
- **L25693**: 17. Lifecycles
- **L25835**: 18. Hover, laros inspect and the build report
- **L25995**: 19. Where the graph sits in the pipeline
- **L26019**: 20. Nodes and bodies
- **L26082**: 21. Links
- **L26118**: 22. Facts
- **L26424**: 23. What links become: the mechanism table
- **L26577**: 24. Server code: the schedule
- **L26675**: 25. Building it, and keeping it current
- **L26731**: 26. The items marked later

## L26925: Compiler
- **L26931**: Sections
- **L26956**: Related topics in other tabs
- **L26968**: 1. What this tab is
- **L27001**: 2. The pipeline
- **L27057**: 3. Five details
- **L27134**: 4. Error nodes
- **L27159**: 5. The graph, as a stage
- **L27180**: 6. What the compiler reads from outside
- **L27210**: 7. Lowering and the emitters: the two output forms
- **L28253**: 8. The language server
- **L28314**: 9. Incremental builds and the 50 ms target
- **L29087**: 10. The front end
- **L30069**: 11. Type checking
- **L30856**: 12. Diagnostics
- **L31357**: 13. The fact engine
- **L32353**: 14. Keys and the route graph
- **L33260**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34309**: 16. Styles and content
- **L35199**: 17. The server runtime: how a server builds and sends a page
- **L36546**: 18. The browser runtime, and the other modules
- **L37825**: 19. The tools built on the compiler
- **L38823**: 20. The parse-back check

## L39590: Runtime
- **L39608**: Sections
- **L39625**: Related topics in other tabs
- **L39641**: Tasks, lifetimes and modules
- **L39721**: Calls and the envelope
- **L39891**: The wire format
- **L40087**: Frames
- **L40253**: The browser runtime: attaching and updating
- **L40416**: Failures and retries
- **L40636**: Writes and idempotency
- **L40821**: The outbox
- **L40869**: Jobs
- **L40967**: Identity in the runtime
- **L41092**: The service worker and the device store
- **L41218**: The server process

## L41299: Security
- **L41305**: Sections
- **L41321**: Related topics in other tabs
- **L41334**: What it protects against
- **L41389**: Trust boundaries
- **L41443**: Providers
- **L41588**: Endpoints and authority
- **L41669**: Page gates
- **L41774**: Owners
- **L41861**: Sensitive data
- **L41947**: Requests from other sites
- **L42050**: Output and the Content Security Policy
- **L42148**: Outside services and webhooks
- **L42241**: What isn't covered yet

## L42295: Deployment
- **L42301**: Sections
- **L42315**: Related topics in other tabs
- **L42328**: What outlives a build
- **L42352**: Hosts and their places
- **L42425**: Place properties
- **L42470**: The manifest
- **L42674**: The compatibility window
- **L42902**: The update flow
- **L42909**: Stored data and time
- **L42928**: Build output
- **L42970**: The build report

## L43082: Technology we reuse
- **L43088**: What Laros builds
- **L43103**: Compiler and editor tools
- **L43132**: Build and server
- **L43148**: Browser runtime
- **L43166**: Data, jobs and storage
- **L43177**: Assets, content and translations
- **L43193**: Quality, testing and observability
- **L43206**: Browser features
- **L43225**: Standards
- **L43239**: Where each tool runs
- **L43261**: Hosts
- **L43267**: Rules for reused tools

## L43341: Roadmap and open questions
- **L43345**: Sections
- **L43356**: What ships when
- **L43452**: Known gaps
- **L43521**: Awaiting confirmation
- **L43541**: Open questions, in blocking order
- **L43563**: Known risks
- **L43636**: Settle while building
