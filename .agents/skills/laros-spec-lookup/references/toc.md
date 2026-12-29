# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43401 lines). Use exact line numbers with `read_file`.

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
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9087**: Declarations
- **L9806**: Expressions
- **L10417**: Statements
- **L10785**: Patterns
- **L10997**: Errors
- **L11190**: Markup
- **L11853**: Styles
- **L12078**: Effects and contexts
- **L12520**: Modules
- **L13016**: Attributes

## L13163: API reference
- **L13171**: Sections
- **L13201**: Related topics in other tabs
- **L13213**: How to read an entry
- **L13236**: The rules every API follows
- **L13266**: One name for one concept
- **L13300**: The example app
- **L13426**: 1. Values: the built-in types and their members
- **L14028**: 2. Failures: results, errors, statuses and deadlines
- **L14300**: 3. The common modules
- **L14608**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14871**: 5. Server functions, endpoints and raw routes
- **L15507**: 6. Sign-in, providers and cookies
- **L16477**: 7. Other services: `http` and npm packages
- **L16994**: 8. Data: the database, tags and freshness
- **L17059**: 9. Live values: reads, streams and their states
- **L17145**: 10. Actions, saves and streams
- **L17822**: 11. Forms, drafts and uploads
- **L18229**: 12. Components, state and the browser
- **L18460**: 13. Pages, navigation, the head, and files
- **L18925**: 14. Markup, built-in components, bindings and styling
- **L19137**: 15. The platform: new builds, offline, workers, web push and installing
- **L19667**: 16. Observability: logs, metrics, traces and browser logs
- **L19799**: 17. Configuration, setting by setting
- **L20099**: 18. Hosts, browsers, downloads and the wire
- **L20491**: 19. Tests
- **L20667**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21118**: The names table

## L22700: The graph
- **L22717**: Sections
- **L22755**: Related topics in other tabs
- **L22770**: 1. The idea on one page
- **L22990**: 2. Words
- **L23070**: 3. Inputs and keys
- **L23223**: 4. Pages: copies and the two answers
- **L23886**: 5. Copies over time: validity and freshness
- **L24043**: 6. Where code may run: places, client files and packages
- **L24205**: 7. Reaction speed: the one measure
- **L24283**: 8. Loading ahead
- **L24377**: 9. Trips
- **L24529**: 10. Privacy: nothing of one visitor reaches another
- **L24619**: 11. Failures: where they show
- **L24755**: 12. Streams, Stop and built-in components
- **L24851**: 13. Forms, passwords and drafts
- **L24968**: 14. Offline, the service worker, push, install and workers
- **L25099**: 15. Download size, browsers and dates
- **L25219**: 16. Errors: one rule
- **L25386**: 17. Lifecycles
- **L25528**: 18. Hover, laros inspect and the build report
- **L25688**: 19. Where the graph sits in the pipeline
- **L25712**: 20. Nodes and bodies
- **L25775**: 21. Links
- **L25811**: 22. Facts
- **L26116**: 23. What links become: the mechanism table
- **L26269**: 24. Server code: the schedule
- **L26367**: 25. Building it, and keeping it current
- **L26424**: 26. The items marked later

## L26618: Compiler
- **L26624**: Sections
- **L26649**: Related topics in other tabs
- **L26661**: 1. What this tab is
- **L26694**: 2. The pipeline
- **L26750**: 3. Five details
- **L26826**: 4. Error nodes
- **L26851**: 5. The graph, as a stage
- **L26872**: 6. What the compiler reads from outside
- **L26900**: 7. Lowering and the emitters: the two output forms
- **L27942**: 8. The language server
- **L28003**: 9. Incremental builds and the 50 ms target
- **L28777**: 10. The front end
- **L29756**: 11. Type checking
- **L30548**: 12. Diagnostics
- **L31051**: 13. The fact engine
- **L32048**: 14. Keys and the route graph
- **L32962**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34016**: 16. Styles and content
- **L34906**: 17. The server runtime: how a server builds and sends a page
- **L36253**: 18. The browser runtime, and the other modules
- **L37531**: 19. The tools built on the compiler
- **L38526**: 20. The parse-back check

## L39336: Runtime
- **L39354**: Sections
- **L39371**: Related topics in other tabs
- **L39387**: Tasks, lifetimes and modules
- **L39467**: Calls and the envelope
- **L39637**: The wire format
- **L39833**: Frames
- **L39999**: The browser runtime: attaching and updating
- **L40162**: Failures and retries
- **L40382**: Writes and idempotency
- **L40567**: The outbox
- **L40615**: Jobs
- **L40713**: Identity in the runtime
- **L40838**: The service worker and the device store
- **L40964**: The server process

## L41045: Security
- **L41051**: Sections
- **L41067**: Related topics in other tabs
- **L41080**: What it protects against
- **L41135**: Trust boundaries
- **L41189**: Providers
- **L41334**: Endpoints and authority
- **L41415**: Page gates
- **L41520**: Owners
- **L41607**: Sensitive data
- **L41693**: Requests from other sites
- **L41796**: Output and the Content Security Policy
- **L41894**: Outside services and webhooks
- **L41987**: What isn't covered yet

## L42041: Deployment
- **L42047**: Sections
- **L42061**: Related topics in other tabs
- **L42074**: What outlives a build
- **L42098**: Hosts and their places
- **L42171**: Place properties
- **L42216**: The manifest
- **L42420**: The compatibility window
- **L42648**: The update flow
- **L42655**: Stored data and time
- **L42674**: Build output
- **L42716**: The build report

## L42828: Technology we reuse
- **L42834**: What Laros builds
- **L42849**: Compiler and editor tools
- **L42879**: Build and server
- **L42895**: Browser runtime
- **L42913**: Data, jobs and storage
- **L42924**: Assets, content and translations
- **L42940**: Quality, testing and observability
- **L42953**: Browser features
- **L42972**: Standards
- **L42986**: Where each tool runs
- **L43008**: Hosts
- **L43014**: Rules for reused tools

## L43089: Roadmap and open questions
- **L43093**: Sections
- **L43104**: What ships when
- **L43200**: Known gaps
- **L43269**: Awaiting confirmation
- **L43289**: Open questions, in blocking order
- **L43311**: Known risks
- **L43384**: Settle while building
