# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43115 lines). Use exact line numbers with `read_file`.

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
- **L7840**: Types
- **L8969**: Declarations
- **L9636**: Expressions
- **L10247**: Statements
- **L10614**: Patterns
- **L10825**: Errors
- **L11018**: Markup
- **L11632**: Styles
- **L11857**: Effects and contexts
- **L12299**: Modules
- **L12774**: Attributes

## L12921: API reference
- **L12929**: Sections
- **L12959**: Related topics in other tabs
- **L12971**: How to read an entry
- **L12994**: The rules every API follows
- **L13024**: One name for one concept
- **L13058**: The example app
- **L13184**: 1. Values: the built-in types and their members
- **L13786**: 2. Failures: results, errors, statuses and deadlines
- **L14058**: 3. The common modules
- **L14359**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14622**: 5. Server functions, endpoints and raw routes
- **L15257**: 6. Sign-in, providers and cookies
- **L16227**: 7. Other services: `http` and npm packages
- **L16744**: 8. Data: the database, tags and freshness
- **L16809**: 9. Live values: reads, streams and their states
- **L16895**: 10. Actions, saves and streams
- **L17572**: 11. Forms, drafts and uploads
- **L17979**: 12. Components, state and the browser
- **L18210**: 13. Pages, navigation, the head, and files
- **L18675**: 14. Markup, built-in components, bindings and styling
- **L18887**: 15. The platform: new builds, offline, workers, web push and installing
- **L19417**: 16. Observability: logs, metrics, traces and browser logs
- **L19549**: 17. Configuration, setting by setting
- **L19849**: 18. Hosts, browsers, downloads and the wire
- **L20241**: 19. Tests
- **L20417**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20867**: The names table

## L22449: The graph
- **L22466**: Sections
- **L22504**: Related topics in other tabs
- **L22519**: 1. The idea on one page
- **L22739**: 2. Words
- **L22819**: 3. Inputs and keys
- **L22972**: 4. Pages: copies and the two answers
- **L23635**: 5. Copies over time: validity and freshness
- **L23792**: 6. Where code may run: places, client files and packages
- **L23954**: 7. Reaction speed: the one measure
- **L24032**: 8. Loading ahead
- **L24126**: 9. Trips
- **L24278**: 10. Privacy: nothing of one visitor reaches another
- **L24368**: 11. Failures: where they show
- **L24504**: 12. Streams, Stop and built-in components
- **L24600**: 13. Forms, passwords and drafts
- **L24717**: 14. Offline, the service worker, push, install and workers
- **L24848**: 15. Download size, browsers and dates
- **L24968**: 16. Errors: one rule
- **L25135**: 17. Lifecycles
- **L25277**: 18. Hover, laros inspect and the build report
- **L25437**: 19. Where the graph sits in the pipeline
- **L25461**: 20. Nodes and bodies
- **L25524**: 21. Links
- **L25560**: 22. Facts
- **L25865**: 23. What links become: the mechanism table
- **L26018**: 24. Server code: the schedule
- **L26116**: 25. Building it, and keeping it current
- **L26173**: 26. The items marked later

## L26367: Compiler
- **L26373**: Sections
- **L26398**: Related topics in other tabs
- **L26410**: 1. What this tab is
- **L26443**: 2. The pipeline
- **L26499**: 3. Five details
- **L26575**: 4. Error nodes
- **L26600**: 5. The graph, as a stage
- **L26621**: 6. What the compiler reads from outside
- **L26649**: 7. Lowering and the emitters: the two output forms
- **L27691**: 8. The language server
- **L27752**: 9. Incremental builds and the 50 ms target
- **L28526**: 10. The front end
- **L29490**: 11. Type checking
- **L30282**: 12. Diagnostics
- **L30762**: 13. The fact engine
- **L31759**: 14. Keys and the route graph
- **L32673**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33727**: 16. Styles and content
- **L34617**: 17. The server runtime: how a server builds and sends a page
- **L35964**: 18. The browser runtime, and the other modules
- **L37242**: 19. The tools built on the compiler
- **L38240**: 20. The parse-back check

## L39050: Runtime
- **L39068**: Sections
- **L39085**: Related topics in other tabs
- **L39101**: Tasks, lifetimes and modules
- **L39181**: Calls and the envelope
- **L39351**: The wire format
- **L39547**: Frames
- **L39713**: The browser runtime: attaching and updating
- **L39876**: Failures and retries
- **L40096**: Writes and idempotency
- **L40281**: The outbox
- **L40329**: Jobs
- **L40427**: Identity in the runtime
- **L40552**: The service worker and the device store
- **L40678**: The server process

## L40759: Security
- **L40765**: Sections
- **L40781**: Related topics in other tabs
- **L40794**: What it protects against
- **L40849**: Trust boundaries
- **L40903**: Providers
- **L41048**: Endpoints and authority
- **L41129**: Page gates
- **L41234**: Owners
- **L41321**: Sensitive data
- **L41407**: Requests from other sites
- **L41510**: Output and the Content Security Policy
- **L41608**: Outside services and webhooks
- **L41701**: What isn't covered yet

## L41755: Deployment
- **L41761**: Sections
- **L41775**: Related topics in other tabs
- **L41788**: What outlives a build
- **L41812**: Hosts and their places
- **L41885**: Place properties
- **L41930**: The manifest
- **L42134**: The compatibility window
- **L42362**: The update flow
- **L42369**: Stored data and time
- **L42388**: Build output
- **L42430**: The build report

## L42542: Technology we reuse
- **L42548**: What Laros builds
- **L42563**: Compiler and editor tools
- **L42593**: Build and server
- **L42609**: Browser runtime
- **L42627**: Data, jobs and storage
- **L42638**: Assets, content and translations
- **L42654**: Quality, testing and observability
- **L42667**: Browser features
- **L42686**: Standards
- **L42700**: Where each tool runs
- **L42722**: Hosts
- **L42728**: Rules for reused tools

## L42803: Roadmap and open questions
- **L42807**: Sections
- **L42818**: What ships when
- **L42914**: Known gaps
- **L42983**: Awaiting confirmation
- **L43003**: Open questions, in blocking order
- **L43025**: Known risks
- **L43098**: Settle while building
