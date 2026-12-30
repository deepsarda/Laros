# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43633 lines). Use exact line numbers with `read_file`.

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
- **L1554**: Pages
- **L2640**: Data
- **L5508**: Delivery
- **L6018**: More features
- **L6611**: Shipping

## L7167: Language specification
- **L7175**: Sections
- **L7193**: Related topics in other tabs
- **L7208**: How to read this specification
- **L7304**: Lexical structure
- **L7975**: Types
- **L9115**: Declarations
- **L9838**: Expressions
- **L10468**: Statements
- **L10837**: Patterns
- **L11059**: Errors
- **L11253**: Markup
- **L11929**: Styles
- **L12154**: Effects and contexts
- **L12598**: Modules
- **L13095**: Attributes

## L13242: API reference
- **L13250**: Sections
- **L13280**: Related topics in other tabs
- **L13292**: How to read an entry
- **L13315**: The rules every API follows
- **L13345**: One name for one concept
- **L13379**: The example app
- **L13505**: 1. Values: the built-in types and their members
- **L14126**: 2. Failures: results, errors, statuses and deadlines
- **L14398**: 3. The common modules
- **L14708**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14974**: 5. Server functions, endpoints and raw routes
- **L15613**: 6. Sign-in, providers and cookies
- **L16583**: 7. Other services: `http` and npm packages
- **L17129**: 8. Data: the database, tags and freshness
- **L17194**: 9. Live values: reads, streams and their states
- **L17280**: 10. Actions, saves and streams
- **L17988**: 11. Forms, drafts and uploads
- **L18396**: 12. Components, state and the browser
- **L18627**: 13. Pages, navigation, the head, and files
- **L19103**: 14. Markup, built-in components, bindings and styling
- **L19317**: 15. The platform: new builds, offline, workers, web push and installing
- **L19857**: 16. Observability: logs, metrics, traces and browser logs
- **L19989**: 17. Configuration, setting by setting
- **L20307**: 18. Hosts, browsers, downloads and the wire
- **L20699**: 19. Tests
- **L20888**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21353**: The names table

## L22959: The graph
- **L22976**: Sections
- **L23014**: Related topics in other tabs
- **L23029**: 1. The idea on one page
- **L23249**: 2. Words
- **L23329**: 3. Inputs and keys
- **L23482**: 4. Pages: copies and the two answers
- **L24145**: 5. Copies over time: validity and freshness
- **L24302**: 6. Where code may run: places, client files and packages
- **L24464**: 7. Reaction speed: the one measure
- **L24542**: 8. Loading ahead
- **L24636**: 9. Trips
- **L24788**: 10. Privacy: nothing of one visitor reaches another
- **L24878**: 11. Failures: where they show
- **L25014**: 12. Streams, Stop and built-in components
- **L25110**: 13. Forms, passwords and drafts
- **L25227**: 14. Offline, the service worker, push, install and workers
- **L25358**: 15. Download size, browsers and dates
- **L25478**: 16. Errors: one rule
- **L25645**: 17. Lifecycles
- **L25787**: 18. Hover, laros inspect and the build report
- **L25947**: 19. Where the graph sits in the pipeline
- **L25971**: 20. Nodes and bodies
- **L26034**: 21. Links
- **L26070**: 22. Facts
- **L26375**: 23. What links become: the mechanism table
- **L26528**: 24. Server code: the schedule
- **L26626**: 25. Building it, and keeping it current
- **L26683**: 26. The items marked later

## L26877: Compiler
- **L26883**: Sections
- **L26908**: Related topics in other tabs
- **L26920**: 1. What this tab is
- **L26953**: 2. The pipeline
- **L27009**: 3. Five details
- **L27086**: 4. Error nodes
- **L27111**: 5. The graph, as a stage
- **L27132**: 6. What the compiler reads from outside
- **L27162**: 7. Lowering and the emitters: the two output forms
- **L28204**: 8. The language server
- **L28265**: 9. Incremental builds and the 50 ms target
- **L29041**: 10. The front end
- **L30023**: 11. Type checking
- **L30821**: 12. Diagnostics
- **L31324**: 13. The fact engine
- **L32321**: 14. Keys and the route graph
- **L33235**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34289**: 16. Styles and content
- **L35179**: 17. The server runtime: how a server builds and sends a page
- **L36526**: 18. The browser runtime, and the other modules
- **L37805**: 19. The tools built on the compiler
- **L38803**: 20. The parse-back check

## L39570: Runtime
- **L39588**: Sections
- **L39605**: Related topics in other tabs
- **L39621**: Tasks, lifetimes and modules
- **L39701**: Calls and the envelope
- **L39871**: The wire format
- **L40067**: Frames
- **L40233**: The browser runtime: attaching and updating
- **L40396**: Failures and retries
- **L40616**: Writes and idempotency
- **L40801**: The outbox
- **L40849**: Jobs
- **L40947**: Identity in the runtime
- **L41072**: The service worker and the device store
- **L41198**: The server process

## L41279: Security
- **L41285**: Sections
- **L41301**: Related topics in other tabs
- **L41314**: What it protects against
- **L41369**: Trust boundaries
- **L41423**: Providers
- **L41568**: Endpoints and authority
- **L41649**: Page gates
- **L41754**: Owners
- **L41841**: Sensitive data
- **L41927**: Requests from other sites
- **L42030**: Output and the Content Security Policy
- **L42128**: Outside services and webhooks
- **L42221**: What isn't covered yet

## L42275: Deployment
- **L42281**: Sections
- **L42295**: Related topics in other tabs
- **L42308**: What outlives a build
- **L42332**: Hosts and their places
- **L42405**: Place properties
- **L42450**: The manifest
- **L42654**: The compatibility window
- **L42882**: The update flow
- **L42889**: Stored data and time
- **L42908**: Build output
- **L42950**: The build report

## L43062: Technology we reuse
- **L43068**: What Laros builds
- **L43083**: Compiler and editor tools
- **L43112**: Build and server
- **L43128**: Browser runtime
- **L43146**: Data, jobs and storage
- **L43157**: Assets, content and translations
- **L43173**: Quality, testing and observability
- **L43186**: Browser features
- **L43205**: Standards
- **L43219**: Where each tool runs
- **L43241**: Hosts
- **L43247**: Rules for reused tools

## L43321: Roadmap and open questions
- **L43325**: Sections
- **L43336**: What ships when
- **L43432**: Known gaps
- **L43501**: Awaiting confirmation
- **L43521**: Open questions, in blocking order
- **L43543**: Known risks
- **L43616**: Settle while building
