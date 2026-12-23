# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42996 lines). Use exact line numbers with `read_file`.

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
- **L561**: The language
- **L1534**: Pages
- **L2619**: Data
- **L5472**: Delivery
- **L5980**: More features
- **L6567**: Shipping

## L7123: Language specification
- **L7131**: Sections
- **L7149**: Related topics in other tabs
- **L7164**: How to read this specification
- **L7258**: Lexical structure
- **L7809**: Types
- **L8937**: Declarations
- **L9602**: Expressions
- **L10212**: Statements
- **L10572**: Patterns
- **L10783**: Errors
- **L10976**: Markup
- **L11582**: Styles
- **L11807**: Effects and contexts
- **L12249**: Modules
- **L12687**: Attributes

## L12834: API reference
- **L12842**: Sections
- **L12872**: Related topics in other tabs
- **L12884**: How to read an entry
- **L12907**: The rules every API follows
- **L12937**: One name for one concept
- **L12971**: The example app
- **L13097**: 1. Values: the built-in types and their members
- **L13699**: 2. Failures: results, errors, statuses and deadlines
- **L13971**: 3. The common modules
- **L14252**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14515**: 5. Server functions, endpoints and raw routes
- **L15149**: 6. Sign-in, providers and cookies
- **L16119**: 7. Other services: `http` and npm packages
- **L16636**: 8. Data: the database, tags and freshness
- **L16701**: 9. Live values: reads, streams and their states
- **L16787**: 10. Actions, saves and streams
- **L17464**: 11. Forms, drafts and uploads
- **L17871**: 12. Components, state and the browser
- **L18102**: 13. Pages, navigation, the head, and files
- **L18567**: 14. Markup, built-in components, bindings and styling
- **L18779**: 15. The platform: new builds, offline, workers, web push and installing
- **L19309**: 16. Observability: logs, metrics, traces and browser logs
- **L19441**: 17. Configuration, setting by setting
- **L19741**: 18. Hosts, browsers, downloads and the wire
- **L20133**: 19. Tests
- **L20309**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20757**: The names table

## L22339: The graph
- **L22356**: Sections
- **L22394**: Related topics in other tabs
- **L22409**: 1. The idea on one page
- **L22629**: 2. Words
- **L22709**: 3. Inputs and keys
- **L22862**: 4. Pages: copies and the two answers
- **L23525**: 5. Copies over time: validity and freshness
- **L23682**: 6. Where code may run: places, client files and packages
- **L23844**: 7. Reaction speed: the one measure
- **L23922**: 8. Loading ahead
- **L24016**: 9. Trips
- **L24168**: 10. Privacy: nothing of one visitor reaches another
- **L24258**: 11. Failures: where they show
- **L24394**: 12. Streams, Stop and built-in components
- **L24490**: 13. Forms, passwords and drafts
- **L24607**: 14. Offline, the service worker, push, install and workers
- **L24738**: 15. Download size, browsers and dates
- **L24858**: 16. Errors: one rule
- **L25025**: 17. Lifecycles
- **L25167**: 18. Hover, laros inspect and the build report
- **L25327**: 19. Where the graph sits in the pipeline
- **L25351**: 20. Nodes and bodies
- **L25414**: 21. Links
- **L25450**: 22. Facts
- **L25755**: 23. What links become: the mechanism table
- **L25908**: 24. Server code: the schedule
- **L26006**: 25. Building it, and keeping it current
- **L26063**: 26. The items marked later

## L26257: Compiler
- **L26263**: Sections
- **L26288**: Related topics in other tabs
- **L26300**: 1. What this tab is
- **L26333**: 2. The pipeline
- **L26389**: 3. Five details
- **L26465**: 4. Error nodes
- **L26490**: 5. The graph, as a stage
- **L26511**: 6. What the compiler reads from outside
- **L26539**: 7. Lowering and the emitters: the two output forms
- **L27581**: 8. The language server
- **L27642**: 9. Incremental builds and the 50 ms target
- **L28416**: 10. The front end
- **L29374**: 11. Type checking
- **L30165**: 12. Diagnostics
- **L30643**: 13. The fact engine
- **L31640**: 14. Keys and the route graph
- **L32554**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33608**: 16. Styles and content
- **L34498**: 17. The server runtime: how a server builds and sends a page
- **L35845**: 18. The browser runtime, and the other modules
- **L37123**: 19. The tools built on the compiler
- **L38121**: 20. The parse-back check

## L38931: Runtime
- **L38949**: Sections
- **L38966**: Related topics in other tabs
- **L38982**: Tasks, lifetimes and modules
- **L39062**: Calls and the envelope
- **L39232**: The wire format
- **L39428**: Frames
- **L39594**: The browser runtime: attaching and updating
- **L39757**: Failures and retries
- **L39977**: Writes and idempotency
- **L40162**: The outbox
- **L40210**: Jobs
- **L40308**: Identity in the runtime
- **L40433**: The service worker and the device store
- **L40559**: The server process

## L40640: Security
- **L40646**: Sections
- **L40662**: Related topics in other tabs
- **L40675**: What it protects against
- **L40730**: Trust boundaries
- **L40784**: Providers
- **L40929**: Endpoints and authority
- **L41010**: Page gates
- **L41115**: Owners
- **L41202**: Sensitive data
- **L41288**: Requests from other sites
- **L41391**: Output and the Content Security Policy
- **L41489**: Outside services and webhooks
- **L41582**: What isn't covered yet

## L41636: Deployment
- **L41642**: Sections
- **L41656**: Related topics in other tabs
- **L41669**: What outlives a build
- **L41693**: Hosts and their places
- **L41766**: Place properties
- **L41811**: The manifest
- **L42015**: The compatibility window
- **L42243**: The update flow
- **L42250**: Stored data and time
- **L42269**: Build output
- **L42311**: The build report

## L42423: Technology we reuse
- **L42429**: What Laros builds
- **L42444**: Compiler and editor tools
- **L42474**: Build and server
- **L42490**: Browser runtime
- **L42508**: Data, jobs and storage
- **L42519**: Assets, content and translations
- **L42535**: Quality, testing and observability
- **L42548**: Browser features
- **L42567**: Standards
- **L42581**: Where each tool runs
- **L42603**: Hosts
- **L42609**: Rules for reused tools

## L42684: Roadmap and open questions
- **L42688**: Sections
- **L42699**: What ships when
- **L42795**: Known gaps
- **L42864**: Awaiting confirmation
- **L42884**: Open questions, in blocking order
- **L42906**: Known risks
- **L42979**: Settle while building
