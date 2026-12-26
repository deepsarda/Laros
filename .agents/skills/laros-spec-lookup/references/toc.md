# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43271 lines). Use exact line numbers with `read_file`.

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
- **L7267**: Lexical structure
- **L7882**: Types
- **L9013**: Declarations
- **L9727**: Expressions
- **L10338**: Statements
- **L10703**: Patterns
- **L10915**: Errors
- **L11108**: Markup
- **L11747**: Styles
- **L11972**: Effects and contexts
- **L12414**: Modules
- **L12909**: Attributes

## L13056: API reference
- **L13064**: Sections
- **L13094**: Related topics in other tabs
- **L13106**: How to read an entry
- **L13129**: The rules every API follows
- **L13159**: One name for one concept
- **L13193**: The example app
- **L13319**: 1. Values: the built-in types and their members
- **L13921**: 2. Failures: results, errors, statuses and deadlines
- **L14193**: 3. The common modules
- **L14501**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14764**: 5. Server functions, endpoints and raw routes
- **L15400**: 6. Sign-in, providers and cookies
- **L16370**: 7. Other services: `http` and npm packages
- **L16887**: 8. Data: the database, tags and freshness
- **L16952**: 9. Live values: reads, streams and their states
- **L17038**: 10. Actions, saves and streams
- **L17715**: 11. Forms, drafts and uploads
- **L18122**: 12. Components, state and the browser
- **L18353**: 13. Pages, navigation, the head, and files
- **L18818**: 14. Markup, built-in components, bindings and styling
- **L19030**: 15. The platform: new builds, offline, workers, web push and installing
- **L19560**: 16. Observability: logs, metrics, traces and browser logs
- **L19692**: 17. Configuration, setting by setting
- **L19992**: 18. Hosts, browsers, downloads and the wire
- **L20384**: 19. Tests
- **L20560**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21011**: The names table

## L22593: The graph
- **L22610**: Sections
- **L22648**: Related topics in other tabs
- **L22663**: 1. The idea on one page
- **L22883**: 2. Words
- **L22963**: 3. Inputs and keys
- **L23116**: 4. Pages: copies and the two answers
- **L23779**: 5. Copies over time: validity and freshness
- **L23936**: 6. Where code may run: places, client files and packages
- **L24098**: 7. Reaction speed: the one measure
- **L24176**: 8. Loading ahead
- **L24270**: 9. Trips
- **L24422**: 10. Privacy: nothing of one visitor reaches another
- **L24512**: 11. Failures: where they show
- **L24648**: 12. Streams, Stop and built-in components
- **L24744**: 13. Forms, passwords and drafts
- **L24861**: 14. Offline, the service worker, push, install and workers
- **L24992**: 15. Download size, browsers and dates
- **L25112**: 16. Errors: one rule
- **L25279**: 17. Lifecycles
- **L25421**: 18. Hover, laros inspect and the build report
- **L25581**: 19. Where the graph sits in the pipeline
- **L25605**: 20. Nodes and bodies
- **L25668**: 21. Links
- **L25704**: 22. Facts
- **L26009**: 23. What links become: the mechanism table
- **L26162**: 24. Server code: the schedule
- **L26260**: 25. Building it, and keeping it current
- **L26317**: 26. The items marked later

## L26511: Compiler
- **L26517**: Sections
- **L26542**: Related topics in other tabs
- **L26554**: 1. What this tab is
- **L26587**: 2. The pipeline
- **L26643**: 3. Five details
- **L26719**: 4. Error nodes
- **L26744**: 5. The graph, as a stage
- **L26765**: 6. What the compiler reads from outside
- **L26793**: 7. Lowering and the emitters: the two output forms
- **L27835**: 8. The language server
- **L27896**: 9. Incremental builds and the 50 ms target
- **L28670**: 10. The front end
- **L29641**: 11. Type checking
- **L30433**: 12. Diagnostics
- **L30918**: 13. The fact engine
- **L31915**: 14. Keys and the route graph
- **L32829**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33883**: 16. Styles and content
- **L34773**: 17. The server runtime: how a server builds and sends a page
- **L36120**: 18. The browser runtime, and the other modules
- **L37398**: 19. The tools built on the compiler
- **L38396**: 20. The parse-back check

## L39206: Runtime
- **L39224**: Sections
- **L39241**: Related topics in other tabs
- **L39257**: Tasks, lifetimes and modules
- **L39337**: Calls and the envelope
- **L39507**: The wire format
- **L39703**: Frames
- **L39869**: The browser runtime: attaching and updating
- **L40032**: Failures and retries
- **L40252**: Writes and idempotency
- **L40437**: The outbox
- **L40485**: Jobs
- **L40583**: Identity in the runtime
- **L40708**: The service worker and the device store
- **L40834**: The server process

## L40915: Security
- **L40921**: Sections
- **L40937**: Related topics in other tabs
- **L40950**: What it protects against
- **L41005**: Trust boundaries
- **L41059**: Providers
- **L41204**: Endpoints and authority
- **L41285**: Page gates
- **L41390**: Owners
- **L41477**: Sensitive data
- **L41563**: Requests from other sites
- **L41666**: Output and the Content Security Policy
- **L41764**: Outside services and webhooks
- **L41857**: What isn't covered yet

## L41911: Deployment
- **L41917**: Sections
- **L41931**: Related topics in other tabs
- **L41944**: What outlives a build
- **L41968**: Hosts and their places
- **L42041**: Place properties
- **L42086**: The manifest
- **L42290**: The compatibility window
- **L42518**: The update flow
- **L42525**: Stored data and time
- **L42544**: Build output
- **L42586**: The build report

## L42698: Technology we reuse
- **L42704**: What Laros builds
- **L42719**: Compiler and editor tools
- **L42749**: Build and server
- **L42765**: Browser runtime
- **L42783**: Data, jobs and storage
- **L42794**: Assets, content and translations
- **L42810**: Quality, testing and observability
- **L42823**: Browser features
- **L42842**: Standards
- **L42856**: Where each tool runs
- **L42878**: Hosts
- **L42884**: Rules for reused tools

## L42959: Roadmap and open questions
- **L42963**: Sections
- **L42974**: What ships when
- **L43070**: Known gaps
- **L43139**: Awaiting confirmation
- **L43159**: Open questions, in blocking order
- **L43181**: Known risks
- **L43254**: Settle while building
