# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43597 lines). Use exact line numbers with `read_file`.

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
- **L17071**: 8. Data: the database, tags and freshness
- **L17136**: 9. Live values: reads, streams and their states
- **L17222**: 10. Actions, saves and streams
- **L17927**: 11. Forms, drafts and uploads
- **L18334**: 12. Components, state and the browser
- **L18565**: 13. Pages, navigation, the head, and files
- **L19030**: 14. Markup, built-in components, bindings and styling
- **L19244**: 15. The platform: new builds, offline, workers, web push and installing
- **L19784**: 16. Observability: logs, metrics, traces and browser logs
- **L19916**: 17. Configuration, setting by setting
- **L20234**: 18. Hosts, browsers, downloads and the wire
- **L20626**: 19. Tests
- **L20815**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21280**: The names table

## L22884: The graph
- **L22901**: Sections
- **L22939**: Related topics in other tabs
- **L22954**: 1. The idea on one page
- **L23174**: 2. Words
- **L23254**: 3. Inputs and keys
- **L23407**: 4. Pages: copies and the two answers
- **L24070**: 5. Copies over time: validity and freshness
- **L24227**: 6. Where code may run: places, client files and packages
- **L24389**: 7. Reaction speed: the one measure
- **L24467**: 8. Loading ahead
- **L24561**: 9. Trips
- **L24713**: 10. Privacy: nothing of one visitor reaches another
- **L24803**: 11. Failures: where they show
- **L24939**: 12. Streams, Stop and built-in components
- **L25035**: 13. Forms, passwords and drafts
- **L25152**: 14. Offline, the service worker, push, install and workers
- **L25283**: 15. Download size, browsers and dates
- **L25403**: 16. Errors: one rule
- **L25570**: 17. Lifecycles
- **L25712**: 18. Hover, laros inspect and the build report
- **L25872**: 19. Where the graph sits in the pipeline
- **L25896**: 20. Nodes and bodies
- **L25959**: 21. Links
- **L25995**: 22. Facts
- **L26300**: 23. What links become: the mechanism table
- **L26453**: 24. Server code: the schedule
- **L26551**: 25. Building it, and keeping it current
- **L26608**: 26. The items marked later

## L26802: Compiler
- **L26808**: Sections
- **L26833**: Related topics in other tabs
- **L26845**: 1. What this tab is
- **L26878**: 2. The pipeline
- **L26934**: 3. Five details
- **L27010**: 4. Error nodes
- **L27035**: 5. The graph, as a stage
- **L27056**: 6. What the compiler reads from outside
- **L27086**: 7. Lowering and the emitters: the two output forms
- **L28128**: 8. The language server
- **L28189**: 9. Incremental builds and the 50 ms target
- **L28965**: 10. The front end
- **L29945**: 11. Type checking
- **L30742**: 12. Diagnostics
- **L31245**: 13. The fact engine
- **L32242**: 14. Keys and the route graph
- **L33156**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34210**: 16. Styles and content
- **L35100**: 17. The server runtime: how a server builds and sends a page
- **L36447**: 18. The browser runtime, and the other modules
- **L37726**: 19. The tools built on the compiler
- **L38724**: 20. The parse-back check

## L39534: Runtime
- **L39552**: Sections
- **L39569**: Related topics in other tabs
- **L39585**: Tasks, lifetimes and modules
- **L39665**: Calls and the envelope
- **L39835**: The wire format
- **L40031**: Frames
- **L40197**: The browser runtime: attaching and updating
- **L40360**: Failures and retries
- **L40580**: Writes and idempotency
- **L40765**: The outbox
- **L40813**: Jobs
- **L40911**: Identity in the runtime
- **L41036**: The service worker and the device store
- **L41162**: The server process

## L41243: Security
- **L41249**: Sections
- **L41265**: Related topics in other tabs
- **L41278**: What it protects against
- **L41333**: Trust boundaries
- **L41387**: Providers
- **L41532**: Endpoints and authority
- **L41613**: Page gates
- **L41718**: Owners
- **L41805**: Sensitive data
- **L41891**: Requests from other sites
- **L41994**: Output and the Content Security Policy
- **L42092**: Outside services and webhooks
- **L42185**: What isn't covered yet

## L42239: Deployment
- **L42245**: Sections
- **L42259**: Related topics in other tabs
- **L42272**: What outlives a build
- **L42296**: Hosts and their places
- **L42369**: Place properties
- **L42414**: The manifest
- **L42618**: The compatibility window
- **L42846**: The update flow
- **L42853**: Stored data and time
- **L42872**: Build output
- **L42914**: The build report

## L43026: Technology we reuse
- **L43032**: What Laros builds
- **L43047**: Compiler and editor tools
- **L43076**: Build and server
- **L43092**: Browser runtime
- **L43110**: Data, jobs and storage
- **L43121**: Assets, content and translations
- **L43137**: Quality, testing and observability
- **L43150**: Browser features
- **L43169**: Standards
- **L43183**: Where each tool runs
- **L43205**: Hosts
- **L43211**: Rules for reused tools

## L43285: Roadmap and open questions
- **L43289**: Sections
- **L43300**: What ships when
- **L43396**: Known gaps
- **L43465**: Awaiting confirmation
- **L43485**: Open questions, in blocking order
- **L43507**: Known risks
- **L43580**: Settle while building
