# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43534 lines). Use exact line numbers with `read_file`.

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
- **L1545**: Pages
- **L2630**: Data
- **L5492**: Delivery
- **L6002**: More features
- **L6595**: Shipping

## L7151: Language specification
- **L7159**: Sections
- **L7177**: Related topics in other tabs
- **L7192**: How to read this specification
- **L7288**: Lexical structure
- **L7958**: Types
- **L9091**: Declarations
- **L9814**: Expressions
- **L10441**: Statements
- **L10809**: Patterns
- **L11029**: Errors
- **L11222**: Markup
- **L11886**: Styles
- **L12111**: Effects and contexts
- **L12553**: Modules
- **L13049**: Attributes

## L13196: API reference
- **L13204**: Sections
- **L13234**: Related topics in other tabs
- **L13246**: How to read an entry
- **L13269**: The rules every API follows
- **L13299**: One name for one concept
- **L13333**: The example app
- **L13459**: 1. Values: the built-in types and their members
- **L14063**: 2. Failures: results, errors, statuses and deadlines
- **L14335**: 3. The common modules
- **L14644**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14910**: 5. Server functions, endpoints and raw routes
- **L15546**: 6. Sign-in, providers and cookies
- **L16516**: 7. Other services: `http` and npm packages
- **L17055**: 8. Data: the database, tags and freshness
- **L17120**: 9. Live values: reads, streams and their states
- **L17206**: 10. Actions, saves and streams
- **L17899**: 11. Forms, drafts and uploads
- **L18306**: 12. Components, state and the browser
- **L18537**: 13. Pages, navigation, the head, and files
- **L19002**: 14. Markup, built-in components, bindings and styling
- **L19216**: 15. The platform: new builds, offline, workers, web push and installing
- **L19746**: 16. Observability: logs, metrics, traces and browser logs
- **L19878**: 17. Configuration, setting by setting
- **L20178**: 18. Hosts, browsers, downloads and the wire
- **L20570**: 19. Tests
- **L20746**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21211**: The names table

## L22807: The graph
- **L22824**: Sections
- **L22862**: Related topics in other tabs
- **L22877**: 1. The idea on one page
- **L23097**: 2. Words
- **L23177**: 3. Inputs and keys
- **L23330**: 4. Pages: copies and the two answers
- **L23993**: 5. Copies over time: validity and freshness
- **L24150**: 6. Where code may run: places, client files and packages
- **L24312**: 7. Reaction speed: the one measure
- **L24390**: 8. Loading ahead
- **L24484**: 9. Trips
- **L24636**: 10. Privacy: nothing of one visitor reaches another
- **L24726**: 11. Failures: where they show
- **L24862**: 12. Streams, Stop and built-in components
- **L24958**: 13. Forms, passwords and drafts
- **L25075**: 14. Offline, the service worker, push, install and workers
- **L25206**: 15. Download size, browsers and dates
- **L25326**: 16. Errors: one rule
- **L25493**: 17. Lifecycles
- **L25635**: 18. Hover, laros inspect and the build report
- **L25795**: 19. Where the graph sits in the pipeline
- **L25819**: 20. Nodes and bodies
- **L25882**: 21. Links
- **L25918**: 22. Facts
- **L26223**: 23. What links become: the mechanism table
- **L26376**: 24. Server code: the schedule
- **L26474**: 25. Building it, and keeping it current
- **L26531**: 26. The items marked later

## L26725: Compiler
- **L26731**: Sections
- **L26756**: Related topics in other tabs
- **L26768**: 1. What this tab is
- **L26801**: 2. The pipeline
- **L26857**: 3. Five details
- **L26933**: 4. Error nodes
- **L26958**: 5. The graph, as a stage
- **L26979**: 6. What the compiler reads from outside
- **L27009**: 7. Lowering and the emitters: the two output forms
- **L28051**: 8. The language server
- **L28112**: 9. Incremental builds and the 50 ms target
- **L28888**: 10. The front end
- **L29868**: 11. Type checking
- **L30662**: 12. Diagnostics
- **L31165**: 13. The fact engine
- **L32162**: 14. Keys and the route graph
- **L33076**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34130**: 16. Styles and content
- **L35020**: 17. The server runtime: how a server builds and sends a page
- **L36367**: 18. The browser runtime, and the other modules
- **L37646**: 19. The tools built on the compiler
- **L38644**: 20. The parse-back check

## L39469: Runtime
- **L39487**: Sections
- **L39504**: Related topics in other tabs
- **L39520**: Tasks, lifetimes and modules
- **L39600**: Calls and the envelope
- **L39770**: The wire format
- **L39966**: Frames
- **L40132**: The browser runtime: attaching and updating
- **L40295**: Failures and retries
- **L40515**: Writes and idempotency
- **L40700**: The outbox
- **L40748**: Jobs
- **L40846**: Identity in the runtime
- **L40971**: The service worker and the device store
- **L41097**: The server process

## L41178: Security
- **L41184**: Sections
- **L41200**: Related topics in other tabs
- **L41213**: What it protects against
- **L41268**: Trust boundaries
- **L41322**: Providers
- **L41467**: Endpoints and authority
- **L41548**: Page gates
- **L41653**: Owners
- **L41740**: Sensitive data
- **L41826**: Requests from other sites
- **L41929**: Output and the Content Security Policy
- **L42027**: Outside services and webhooks
- **L42120**: What isn't covered yet

## L42174: Deployment
- **L42180**: Sections
- **L42194**: Related topics in other tabs
- **L42207**: What outlives a build
- **L42231**: Hosts and their places
- **L42304**: Place properties
- **L42349**: The manifest
- **L42553**: The compatibility window
- **L42781**: The update flow
- **L42788**: Stored data and time
- **L42807**: Build output
- **L42849**: The build report

## L42961: Technology we reuse
- **L42967**: What Laros builds
- **L42982**: Compiler and editor tools
- **L43012**: Build and server
- **L43028**: Browser runtime
- **L43046**: Data, jobs and storage
- **L43057**: Assets, content and translations
- **L43073**: Quality, testing and observability
- **L43086**: Browser features
- **L43105**: Standards
- **L43119**: Where each tool runs
- **L43141**: Hosts
- **L43147**: Rules for reused tools

## L43222: Roadmap and open questions
- **L43226**: Sections
- **L43237**: What ships when
- **L43333**: Known gaps
- **L43402**: Awaiting confirmation
- **L43422**: Open questions, in blocking order
- **L43444**: Known risks
- **L43517**: Settle while building
