# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43602 lines). Use exact line numbers with `read_file`.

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
- **L27015**: 4. Error nodes
- **L27040**: 5. The graph, as a stage
- **L27061**: 6. What the compiler reads from outside
- **L27091**: 7. Lowering and the emitters: the two output forms
- **L28133**: 8. The language server
- **L28194**: 9. Incremental builds and the 50 ms target
- **L28970**: 10. The front end
- **L29950**: 11. Type checking
- **L30747**: 12. Diagnostics
- **L31250**: 13. The fact engine
- **L32247**: 14. Keys and the route graph
- **L33161**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34215**: 16. Styles and content
- **L35105**: 17. The server runtime: how a server builds and sends a page
- **L36452**: 18. The browser runtime, and the other modules
- **L37731**: 19. The tools built on the compiler
- **L38729**: 20. The parse-back check

## L39539: Runtime
- **L39557**: Sections
- **L39574**: Related topics in other tabs
- **L39590**: Tasks, lifetimes and modules
- **L39670**: Calls and the envelope
- **L39840**: The wire format
- **L40036**: Frames
- **L40202**: The browser runtime: attaching and updating
- **L40365**: Failures and retries
- **L40585**: Writes and idempotency
- **L40770**: The outbox
- **L40818**: Jobs
- **L40916**: Identity in the runtime
- **L41041**: The service worker and the device store
- **L41167**: The server process

## L41248: Security
- **L41254**: Sections
- **L41270**: Related topics in other tabs
- **L41283**: What it protects against
- **L41338**: Trust boundaries
- **L41392**: Providers
- **L41537**: Endpoints and authority
- **L41618**: Page gates
- **L41723**: Owners
- **L41810**: Sensitive data
- **L41896**: Requests from other sites
- **L41999**: Output and the Content Security Policy
- **L42097**: Outside services and webhooks
- **L42190**: What isn't covered yet

## L42244: Deployment
- **L42250**: Sections
- **L42264**: Related topics in other tabs
- **L42277**: What outlives a build
- **L42301**: Hosts and their places
- **L42374**: Place properties
- **L42419**: The manifest
- **L42623**: The compatibility window
- **L42851**: The update flow
- **L42858**: Stored data and time
- **L42877**: Build output
- **L42919**: The build report

## L43031: Technology we reuse
- **L43037**: What Laros builds
- **L43052**: Compiler and editor tools
- **L43081**: Build and server
- **L43097**: Browser runtime
- **L43115**: Data, jobs and storage
- **L43126**: Assets, content and translations
- **L43142**: Quality, testing and observability
- **L43155**: Browser features
- **L43174**: Standards
- **L43188**: Where each tool runs
- **L43210**: Hosts
- **L43216**: Rules for reused tools

## L43290: Roadmap and open questions
- **L43294**: Sections
- **L43305**: What ships when
- **L43401**: Known gaps
- **L43470**: Awaiting confirmation
- **L43490**: Open questions, in blocking order
- **L43512**: Known risks
- **L43585**: Settle while building
