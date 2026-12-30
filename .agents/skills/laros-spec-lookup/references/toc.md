# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43567 lines). Use exact line numbers with `read_file`.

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
- **L10442**: Statements
- **L10810**: Patterns
- **L11032**: Errors
- **L11225**: Markup
- **L11889**: Styles
- **L12114**: Effects and contexts
- **L12556**: Modules
- **L13053**: Attributes

## L13200: API reference
- **L13208**: Sections
- **L13238**: Related topics in other tabs
- **L13250**: How to read an entry
- **L13273**: The rules every API follows
- **L13303**: One name for one concept
- **L13337**: The example app
- **L13463**: 1. Values: the built-in types and their members
- **L14075**: 2. Failures: results, errors, statuses and deadlines
- **L14347**: 3. The common modules
- **L14656**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14922**: 5. Server functions, endpoints and raw routes
- **L15558**: 6. Sign-in, providers and cookies
- **L16528**: 7. Other services: `http` and npm packages
- **L17067**: 8. Data: the database, tags and freshness
- **L17132**: 9. Live values: reads, streams and their states
- **L17218**: 10. Actions, saves and streams
- **L17912**: 11. Forms, drafts and uploads
- **L18319**: 12. Components, state and the browser
- **L18550**: 13. Pages, navigation, the head, and files
- **L19015**: 14. Markup, built-in components, bindings and styling
- **L19229**: 15. The platform: new builds, offline, workers, web push and installing
- **L19760**: 16. Observability: logs, metrics, traces and browser logs
- **L19892**: 17. Configuration, setting by setting
- **L20210**: 18. Hosts, browsers, downloads and the wire
- **L20602**: 19. Tests
- **L20789**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21254**: The names table

## L22855: The graph
- **L22872**: Sections
- **L22910**: Related topics in other tabs
- **L22925**: 1. The idea on one page
- **L23145**: 2. Words
- **L23225**: 3. Inputs and keys
- **L23378**: 4. Pages: copies and the two answers
- **L24041**: 5. Copies over time: validity and freshness
- **L24198**: 6. Where code may run: places, client files and packages
- **L24360**: 7. Reaction speed: the one measure
- **L24438**: 8. Loading ahead
- **L24532**: 9. Trips
- **L24684**: 10. Privacy: nothing of one visitor reaches another
- **L24774**: 11. Failures: where they show
- **L24910**: 12. Streams, Stop and built-in components
- **L25006**: 13. Forms, passwords and drafts
- **L25123**: 14. Offline, the service worker, push, install and workers
- **L25254**: 15. Download size, browsers and dates
- **L25374**: 16. Errors: one rule
- **L25541**: 17. Lifecycles
- **L25683**: 18. Hover, laros inspect and the build report
- **L25843**: 19. Where the graph sits in the pipeline
- **L25867**: 20. Nodes and bodies
- **L25930**: 21. Links
- **L25966**: 22. Facts
- **L26271**: 23. What links become: the mechanism table
- **L26424**: 24. Server code: the schedule
- **L26522**: 25. Building it, and keeping it current
- **L26579**: 26. The items marked later

## L26773: Compiler
- **L26779**: Sections
- **L26804**: Related topics in other tabs
- **L26816**: 1. What this tab is
- **L26849**: 2. The pipeline
- **L26905**: 3. Five details
- **L26981**: 4. Error nodes
- **L27006**: 5. The graph, as a stage
- **L27027**: 6. What the compiler reads from outside
- **L27057**: 7. Lowering and the emitters: the two output forms
- **L28099**: 8. The language server
- **L28160**: 9. Incremental builds and the 50 ms target
- **L28936**: 10. The front end
- **L29916**: 11. Type checking
- **L30712**: 12. Diagnostics
- **L31215**: 13. The fact engine
- **L32212**: 14. Keys and the route graph
- **L33126**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34180**: 16. Styles and content
- **L35070**: 17. The server runtime: how a server builds and sends a page
- **L36417**: 18. The browser runtime, and the other modules
- **L37696**: 19. The tools built on the compiler
- **L38694**: 20. The parse-back check

## L39504: Runtime
- **L39522**: Sections
- **L39539**: Related topics in other tabs
- **L39555**: Tasks, lifetimes and modules
- **L39635**: Calls and the envelope
- **L39805**: The wire format
- **L40001**: Frames
- **L40167**: The browser runtime: attaching and updating
- **L40330**: Failures and retries
- **L40550**: Writes and idempotency
- **L40735**: The outbox
- **L40783**: Jobs
- **L40881**: Identity in the runtime
- **L41006**: The service worker and the device store
- **L41132**: The server process

## L41213: Security
- **L41219**: Sections
- **L41235**: Related topics in other tabs
- **L41248**: What it protects against
- **L41303**: Trust boundaries
- **L41357**: Providers
- **L41502**: Endpoints and authority
- **L41583**: Page gates
- **L41688**: Owners
- **L41775**: Sensitive data
- **L41861**: Requests from other sites
- **L41964**: Output and the Content Security Policy
- **L42062**: Outside services and webhooks
- **L42155**: What isn't covered yet

## L42209: Deployment
- **L42215**: Sections
- **L42229**: Related topics in other tabs
- **L42242**: What outlives a build
- **L42266**: Hosts and their places
- **L42339**: Place properties
- **L42384**: The manifest
- **L42588**: The compatibility window
- **L42816**: The update flow
- **L42823**: Stored data and time
- **L42842**: Build output
- **L42884**: The build report

## L42996: Technology we reuse
- **L43002**: What Laros builds
- **L43017**: Compiler and editor tools
- **L43046**: Build and server
- **L43062**: Browser runtime
- **L43080**: Data, jobs and storage
- **L43091**: Assets, content and translations
- **L43107**: Quality, testing and observability
- **L43120**: Browser features
- **L43139**: Standards
- **L43153**: Where each tool runs
- **L43175**: Hosts
- **L43181**: Rules for reused tools

## L43255: Roadmap and open questions
- **L43259**: Sections
- **L43270**: What ships when
- **L43366**: Known gaps
- **L43435**: Awaiting confirmation
- **L43455**: Open questions, in blocking order
- **L43477**: Known risks
- **L43550**: Settle while building
