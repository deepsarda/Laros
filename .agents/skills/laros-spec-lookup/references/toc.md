# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43535 lines). Use exact line numbers with `read_file`.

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
- **L11031**: Errors
- **L11224**: Markup
- **L11888**: Styles
- **L12113**: Effects and contexts
- **L12555**: Modules
- **L13051**: Attributes

## L13198: API reference
- **L13206**: Sections
- **L13236**: Related topics in other tabs
- **L13248**: How to read an entry
- **L13271**: The rules every API follows
- **L13301**: One name for one concept
- **L13335**: The example app
- **L13461**: 1. Values: the built-in types and their members
- **L14065**: 2. Failures: results, errors, statuses and deadlines
- **L14337**: 3. The common modules
- **L14646**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14912**: 5. Server functions, endpoints and raw routes
- **L15548**: 6. Sign-in, providers and cookies
- **L16518**: 7. Other services: `http` and npm packages
- **L17057**: 8. Data: the database, tags and freshness
- **L17122**: 9. Live values: reads, streams and their states
- **L17208**: 10. Actions, saves and streams
- **L17901**: 11. Forms, drafts and uploads
- **L18308**: 12. Components, state and the browser
- **L18539**: 13. Pages, navigation, the head, and files
- **L19004**: 14. Markup, built-in components, bindings and styling
- **L19218**: 15. The platform: new builds, offline, workers, web push and installing
- **L19748**: 16. Observability: logs, metrics, traces and browser logs
- **L19880**: 17. Configuration, setting by setting
- **L20194**: 18. Hosts, browsers, downloads and the wire
- **L20586**: 19. Tests
- **L20762**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21227**: The names table

## L22823: The graph
- **L22840**: Sections
- **L22878**: Related topics in other tabs
- **L22893**: 1. The idea on one page
- **L23113**: 2. Words
- **L23193**: 3. Inputs and keys
- **L23346**: 4. Pages: copies and the two answers
- **L24009**: 5. Copies over time: validity and freshness
- **L24166**: 6. Where code may run: places, client files and packages
- **L24328**: 7. Reaction speed: the one measure
- **L24406**: 8. Loading ahead
- **L24500**: 9. Trips
- **L24652**: 10. Privacy: nothing of one visitor reaches another
- **L24742**: 11. Failures: where they show
- **L24878**: 12. Streams, Stop and built-in components
- **L24974**: 13. Forms, passwords and drafts
- **L25091**: 14. Offline, the service worker, push, install and workers
- **L25222**: 15. Download size, browsers and dates
- **L25342**: 16. Errors: one rule
- **L25509**: 17. Lifecycles
- **L25651**: 18. Hover, laros inspect and the build report
- **L25811**: 19. Where the graph sits in the pipeline
- **L25835**: 20. Nodes and bodies
- **L25898**: 21. Links
- **L25934**: 22. Facts
- **L26239**: 23. What links become: the mechanism table
- **L26392**: 24. Server code: the schedule
- **L26490**: 25. Building it, and keeping it current
- **L26547**: 26. The items marked later

## L26741: Compiler
- **L26747**: Sections
- **L26772**: Related topics in other tabs
- **L26784**: 1. What this tab is
- **L26817**: 2. The pipeline
- **L26873**: 3. Five details
- **L26949**: 4. Error nodes
- **L26974**: 5. The graph, as a stage
- **L26995**: 6. What the compiler reads from outside
- **L27025**: 7. Lowering and the emitters: the two output forms
- **L28067**: 8. The language server
- **L28128**: 9. Incremental builds and the 50 ms target
- **L28904**: 10. The front end
- **L29884**: 11. Type checking
- **L30680**: 12. Diagnostics
- **L31183**: 13. The fact engine
- **L32180**: 14. Keys and the route graph
- **L33094**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34148**: 16. Styles and content
- **L35038**: 17. The server runtime: how a server builds and sends a page
- **L36385**: 18. The browser runtime, and the other modules
- **L37664**: 19. The tools built on the compiler
- **L38662**: 20. The parse-back check

## L39472: Runtime
- **L39490**: Sections
- **L39507**: Related topics in other tabs
- **L39523**: Tasks, lifetimes and modules
- **L39603**: Calls and the envelope
- **L39773**: The wire format
- **L39969**: Frames
- **L40135**: The browser runtime: attaching and updating
- **L40298**: Failures and retries
- **L40518**: Writes and idempotency
- **L40703**: The outbox
- **L40751**: Jobs
- **L40849**: Identity in the runtime
- **L40974**: The service worker and the device store
- **L41100**: The server process

## L41181: Security
- **L41187**: Sections
- **L41203**: Related topics in other tabs
- **L41216**: What it protects against
- **L41271**: Trust boundaries
- **L41325**: Providers
- **L41470**: Endpoints and authority
- **L41551**: Page gates
- **L41656**: Owners
- **L41743**: Sensitive data
- **L41829**: Requests from other sites
- **L41932**: Output and the Content Security Policy
- **L42030**: Outside services and webhooks
- **L42123**: What isn't covered yet

## L42177: Deployment
- **L42183**: Sections
- **L42197**: Related topics in other tabs
- **L42210**: What outlives a build
- **L42234**: Hosts and their places
- **L42307**: Place properties
- **L42352**: The manifest
- **L42556**: The compatibility window
- **L42784**: The update flow
- **L42791**: Stored data and time
- **L42810**: Build output
- **L42852**: The build report

## L42964: Technology we reuse
- **L42970**: What Laros builds
- **L42985**: Compiler and editor tools
- **L43014**: Build and server
- **L43030**: Browser runtime
- **L43048**: Data, jobs and storage
- **L43059**: Assets, content and translations
- **L43075**: Quality, testing and observability
- **L43088**: Browser features
- **L43107**: Standards
- **L43121**: Where each tool runs
- **L43143**: Hosts
- **L43149**: Rules for reused tools

## L43223: Roadmap and open questions
- **L43227**: Sections
- **L43238**: What ships when
- **L43334**: Known gaps
- **L43403**: Awaiting confirmation
- **L43423**: Open questions, in blocking order
- **L43445**: Known risks
- **L43518**: Settle while building
