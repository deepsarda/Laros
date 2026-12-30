# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43658 lines). Use exact line numbers with `read_file`.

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
- **L10521**: Statements
- **L10890**: Patterns
- **L11113**: Errors
- **L11307**: Markup
- **L11986**: Styles
- **L12211**: Effects and contexts
- **L12655**: Modules
- **L13123**: Attributes

## L13270: API reference
- **L13278**: Sections
- **L13308**: Related topics in other tabs
- **L13320**: How to read an entry
- **L13343**: The rules every API follows
- **L13373**: One name for one concept
- **L13407**: The example app
- **L13533**: 1. Values: the built-in types and their members
- **L14155**: 2. Failures: results, errors, statuses and deadlines
- **L14428**: 3. The common modules
- **L14738**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15007**: 5. Server functions, endpoints and raw routes
- **L15646**: 6. Sign-in, providers and cookies
- **L16616**: 7. Other services: `http` and npm packages
- **L17173**: 8. Data: the database, tags and freshness
- **L17238**: 9. Live values: reads, streams and their states
- **L17324**: 10. Actions, saves and streams
- **L18032**: 11. Forms, drafts and uploads
- **L18440**: 12. Components, state and the browser
- **L18671**: 13. Pages, navigation, the head, and files
- **L19147**: 14. Markup, built-in components, bindings and styling
- **L19361**: 15. The platform: new builds, offline, workers, web push and installing
- **L19901**: 16. Observability: logs, metrics, traces and browser logs
- **L20033**: 17. Configuration, setting by setting
- **L20351**: 18. Hosts, browsers, downloads and the wire
- **L20743**: 19. Tests
- **L20932**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21397**: The names table

## L23003: The graph
- **L23020**: Sections
- **L23058**: Related topics in other tabs
- **L23073**: 1. The idea on one page
- **L23293**: 2. Words
- **L23373**: 3. Inputs and keys
- **L23526**: 4. Pages: copies and the two answers
- **L24189**: 5. Copies over time: validity and freshness
- **L24346**: 6. Where code may run: places, client files and packages
- **L24508**: 7. Reaction speed: the one measure
- **L24586**: 8. Loading ahead
- **L24680**: 9. Trips
- **L24832**: 10. Privacy: nothing of one visitor reaches another
- **L24922**: 11. Failures: where they show
- **L25058**: 12. Streams, Stop and built-in components
- **L25154**: 13. Forms, passwords and drafts
- **L25271**: 14. Offline, the service worker, push, install and workers
- **L25402**: 15. Download size, browsers and dates
- **L25522**: 16. Errors: one rule
- **L25689**: 17. Lifecycles
- **L25831**: 18. Hover, laros inspect and the build report
- **L25991**: 19. Where the graph sits in the pipeline
- **L26015**: 20. Nodes and bodies
- **L26078**: 21. Links
- **L26114**: 22. Facts
- **L26419**: 23. What links become: the mechanism table
- **L26572**: 24. Server code: the schedule
- **L26670**: 25. Building it, and keeping it current
- **L26727**: 26. The items marked later

## L26921: Compiler
- **L26927**: Sections
- **L26952**: Related topics in other tabs
- **L26964**: 1. What this tab is
- **L26997**: 2. The pipeline
- **L27053**: 3. Five details
- **L27130**: 4. Error nodes
- **L27155**: 5. The graph, as a stage
- **L27176**: 6. What the compiler reads from outside
- **L27206**: 7. Lowering and the emitters: the two output forms
- **L28249**: 8. The language server
- **L28310**: 9. Incremental builds and the 50 ms target
- **L29085**: 10. The front end
- **L30067**: 11. Type checking
- **L30848**: 12. Diagnostics
- **L31349**: 13. The fact engine
- **L32346**: 14. Keys and the route graph
- **L33260**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34314**: 16. Styles and content
- **L35204**: 17. The server runtime: how a server builds and sends a page
- **L36551**: 18. The browser runtime, and the other modules
- **L37830**: 19. The tools built on the compiler
- **L38828**: 20. The parse-back check

## L39595: Runtime
- **L39613**: Sections
- **L39630**: Related topics in other tabs
- **L39646**: Tasks, lifetimes and modules
- **L39726**: Calls and the envelope
- **L39896**: The wire format
- **L40092**: Frames
- **L40258**: The browser runtime: attaching and updating
- **L40421**: Failures and retries
- **L40641**: Writes and idempotency
- **L40826**: The outbox
- **L40874**: Jobs
- **L40972**: Identity in the runtime
- **L41097**: The service worker and the device store
- **L41223**: The server process

## L41304: Security
- **L41310**: Sections
- **L41326**: Related topics in other tabs
- **L41339**: What it protects against
- **L41394**: Trust boundaries
- **L41448**: Providers
- **L41593**: Endpoints and authority
- **L41674**: Page gates
- **L41779**: Owners
- **L41866**: Sensitive data
- **L41952**: Requests from other sites
- **L42055**: Output and the Content Security Policy
- **L42153**: Outside services and webhooks
- **L42246**: What isn't covered yet

## L42300: Deployment
- **L42306**: Sections
- **L42320**: Related topics in other tabs
- **L42333**: What outlives a build
- **L42357**: Hosts and their places
- **L42430**: Place properties
- **L42475**: The manifest
- **L42679**: The compatibility window
- **L42907**: The update flow
- **L42914**: Stored data and time
- **L42933**: Build output
- **L42975**: The build report

## L43087: Technology we reuse
- **L43093**: What Laros builds
- **L43108**: Compiler and editor tools
- **L43137**: Build and server
- **L43153**: Browser runtime
- **L43171**: Data, jobs and storage
- **L43182**: Assets, content and translations
- **L43198**: Quality, testing and observability
- **L43211**: Browser features
- **L43230**: Standards
- **L43244**: Where each tool runs
- **L43266**: Hosts
- **L43272**: Rules for reused tools

## L43346: Roadmap and open questions
- **L43350**: Sections
- **L43361**: What ships when
- **L43457**: Known gaps
- **L43526**: Awaiting confirmation
- **L43546**: Open questions, in blocking order
- **L43568**: Known risks
- **L43641**: Settle while building
