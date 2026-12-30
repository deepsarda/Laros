# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43601 lines). Use exact line numbers with `read_file`.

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
- **L14077**: 2. Failures: results, errors, statuses and deadlines
- **L14349**: 3. The common modules
- **L14658**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14924**: 5. Server functions, endpoints and raw routes
- **L15560**: 6. Sign-in, providers and cookies
- **L16530**: 7. Other services: `http` and npm packages
- **L17073**: 8. Data: the database, tags and freshness
- **L17138**: 9. Live values: reads, streams and their states
- **L17224**: 10. Actions, saves and streams
- **L17929**: 11. Forms, drafts and uploads
- **L18336**: 12. Components, state and the browser
- **L18567**: 13. Pages, navigation, the head, and files
- **L19032**: 14. Markup, built-in components, bindings and styling
- **L19246**: 15. The platform: new builds, offline, workers, web push and installing
- **L19786**: 16. Observability: logs, metrics, traces and browser logs
- **L19918**: 17. Configuration, setting by setting
- **L20236**: 18. Hosts, browsers, downloads and the wire
- **L20628**: 19. Tests
- **L20817**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21282**: The names table

## L22888: The graph
- **L22905**: Sections
- **L22943**: Related topics in other tabs
- **L22958**: 1. The idea on one page
- **L23178**: 2. Words
- **L23258**: 3. Inputs and keys
- **L23411**: 4. Pages: copies and the two answers
- **L24074**: 5. Copies over time: validity and freshness
- **L24231**: 6. Where code may run: places, client files and packages
- **L24393**: 7. Reaction speed: the one measure
- **L24471**: 8. Loading ahead
- **L24565**: 9. Trips
- **L24717**: 10. Privacy: nothing of one visitor reaches another
- **L24807**: 11. Failures: where they show
- **L24943**: 12. Streams, Stop and built-in components
- **L25039**: 13. Forms, passwords and drafts
- **L25156**: 14. Offline, the service worker, push, install and workers
- **L25287**: 15. Download size, browsers and dates
- **L25407**: 16. Errors: one rule
- **L25574**: 17. Lifecycles
- **L25716**: 18. Hover, laros inspect and the build report
- **L25876**: 19. Where the graph sits in the pipeline
- **L25900**: 20. Nodes and bodies
- **L25963**: 21. Links
- **L25999**: 22. Facts
- **L26304**: 23. What links become: the mechanism table
- **L26457**: 24. Server code: the schedule
- **L26555**: 25. Building it, and keeping it current
- **L26612**: 26. The items marked later

## L26806: Compiler
- **L26812**: Sections
- **L26837**: Related topics in other tabs
- **L26849**: 1. What this tab is
- **L26882**: 2. The pipeline
- **L26938**: 3. Five details
- **L27014**: 4. Error nodes
- **L27039**: 5. The graph, as a stage
- **L27060**: 6. What the compiler reads from outside
- **L27090**: 7. Lowering and the emitters: the two output forms
- **L28132**: 8. The language server
- **L28193**: 9. Incremental builds and the 50 ms target
- **L28969**: 10. The front end
- **L29949**: 11. Type checking
- **L30746**: 12. Diagnostics
- **L31249**: 13. The fact engine
- **L32246**: 14. Keys and the route graph
- **L33160**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34214**: 16. Styles and content
- **L35104**: 17. The server runtime: how a server builds and sends a page
- **L36451**: 18. The browser runtime, and the other modules
- **L37730**: 19. The tools built on the compiler
- **L38728**: 20. The parse-back check

## L39538: Runtime
- **L39556**: Sections
- **L39573**: Related topics in other tabs
- **L39589**: Tasks, lifetimes and modules
- **L39669**: Calls and the envelope
- **L39839**: The wire format
- **L40035**: Frames
- **L40201**: The browser runtime: attaching and updating
- **L40364**: Failures and retries
- **L40584**: Writes and idempotency
- **L40769**: The outbox
- **L40817**: Jobs
- **L40915**: Identity in the runtime
- **L41040**: The service worker and the device store
- **L41166**: The server process

## L41247: Security
- **L41253**: Sections
- **L41269**: Related topics in other tabs
- **L41282**: What it protects against
- **L41337**: Trust boundaries
- **L41391**: Providers
- **L41536**: Endpoints and authority
- **L41617**: Page gates
- **L41722**: Owners
- **L41809**: Sensitive data
- **L41895**: Requests from other sites
- **L41998**: Output and the Content Security Policy
- **L42096**: Outside services and webhooks
- **L42189**: What isn't covered yet

## L42243: Deployment
- **L42249**: Sections
- **L42263**: Related topics in other tabs
- **L42276**: What outlives a build
- **L42300**: Hosts and their places
- **L42373**: Place properties
- **L42418**: The manifest
- **L42622**: The compatibility window
- **L42850**: The update flow
- **L42857**: Stored data and time
- **L42876**: Build output
- **L42918**: The build report

## L43030: Technology we reuse
- **L43036**: What Laros builds
- **L43051**: Compiler and editor tools
- **L43080**: Build and server
- **L43096**: Browser runtime
- **L43114**: Data, jobs and storage
- **L43125**: Assets, content and translations
- **L43141**: Quality, testing and observability
- **L43154**: Browser features
- **L43173**: Standards
- **L43187**: Where each tool runs
- **L43209**: Hosts
- **L43215**: Rules for reused tools

## L43289: Roadmap and open questions
- **L43293**: Sections
- **L43304**: What ships when
- **L43400**: Known gaps
- **L43469**: Awaiting confirmation
- **L43489**: Open questions, in blocking order
- **L43511**: Known risks
- **L43584**: Settle while building
