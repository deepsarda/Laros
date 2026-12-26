# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43270 lines). Use exact line numbers with `read_file`.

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
- **L10337**: Statements
- **L10702**: Patterns
- **L10914**: Errors
- **L11107**: Markup
- **L11746**: Styles
- **L11971**: Effects and contexts
- **L12413**: Modules
- **L12908**: Attributes

## L13055: API reference
- **L13063**: Sections
- **L13093**: Related topics in other tabs
- **L13105**: How to read an entry
- **L13128**: The rules every API follows
- **L13158**: One name for one concept
- **L13192**: The example app
- **L13318**: 1. Values: the built-in types and their members
- **L13920**: 2. Failures: results, errors, statuses and deadlines
- **L14192**: 3. The common modules
- **L14500**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14763**: 5. Server functions, endpoints and raw routes
- **L15399**: 6. Sign-in, providers and cookies
- **L16369**: 7. Other services: `http` and npm packages
- **L16886**: 8. Data: the database, tags and freshness
- **L16951**: 9. Live values: reads, streams and their states
- **L17037**: 10. Actions, saves and streams
- **L17714**: 11. Forms, drafts and uploads
- **L18121**: 12. Components, state and the browser
- **L18352**: 13. Pages, navigation, the head, and files
- **L18817**: 14. Markup, built-in components, bindings and styling
- **L19029**: 15. The platform: new builds, offline, workers, web push and installing
- **L19559**: 16. Observability: logs, metrics, traces and browser logs
- **L19691**: 17. Configuration, setting by setting
- **L19991**: 18. Hosts, browsers, downloads and the wire
- **L20383**: 19. Tests
- **L20559**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21010**: The names table

## L22592: The graph
- **L22609**: Sections
- **L22647**: Related topics in other tabs
- **L22662**: 1. The idea on one page
- **L22882**: 2. Words
- **L22962**: 3. Inputs and keys
- **L23115**: 4. Pages: copies and the two answers
- **L23778**: 5. Copies over time: validity and freshness
- **L23935**: 6. Where code may run: places, client files and packages
- **L24097**: 7. Reaction speed: the one measure
- **L24175**: 8. Loading ahead
- **L24269**: 9. Trips
- **L24421**: 10. Privacy: nothing of one visitor reaches another
- **L24511**: 11. Failures: where they show
- **L24647**: 12. Streams, Stop and built-in components
- **L24743**: 13. Forms, passwords and drafts
- **L24860**: 14. Offline, the service worker, push, install and workers
- **L24991**: 15. Download size, browsers and dates
- **L25111**: 16. Errors: one rule
- **L25278**: 17. Lifecycles
- **L25420**: 18. Hover, laros inspect and the build report
- **L25580**: 19. Where the graph sits in the pipeline
- **L25604**: 20. Nodes and bodies
- **L25667**: 21. Links
- **L25703**: 22. Facts
- **L26008**: 23. What links become: the mechanism table
- **L26161**: 24. Server code: the schedule
- **L26259**: 25. Building it, and keeping it current
- **L26316**: 26. The items marked later

## L26510: Compiler
- **L26516**: Sections
- **L26541**: Related topics in other tabs
- **L26553**: 1. What this tab is
- **L26586**: 2. The pipeline
- **L26642**: 3. Five details
- **L26718**: 4. Error nodes
- **L26743**: 5. The graph, as a stage
- **L26764**: 6. What the compiler reads from outside
- **L26792**: 7. Lowering and the emitters: the two output forms
- **L27834**: 8. The language server
- **L27895**: 9. Incremental builds and the 50 ms target
- **L28669**: 10. The front end
- **L29640**: 11. Type checking
- **L30432**: 12. Diagnostics
- **L30917**: 13. The fact engine
- **L31914**: 14. Keys and the route graph
- **L32828**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33882**: 16. Styles and content
- **L34772**: 17. The server runtime: how a server builds and sends a page
- **L36119**: 18. The browser runtime, and the other modules
- **L37397**: 19. The tools built on the compiler
- **L38395**: 20. The parse-back check

## L39205: Runtime
- **L39223**: Sections
- **L39240**: Related topics in other tabs
- **L39256**: Tasks, lifetimes and modules
- **L39336**: Calls and the envelope
- **L39506**: The wire format
- **L39702**: Frames
- **L39868**: The browser runtime: attaching and updating
- **L40031**: Failures and retries
- **L40251**: Writes and idempotency
- **L40436**: The outbox
- **L40484**: Jobs
- **L40582**: Identity in the runtime
- **L40707**: The service worker and the device store
- **L40833**: The server process

## L40914: Security
- **L40920**: Sections
- **L40936**: Related topics in other tabs
- **L40949**: What it protects against
- **L41004**: Trust boundaries
- **L41058**: Providers
- **L41203**: Endpoints and authority
- **L41284**: Page gates
- **L41389**: Owners
- **L41476**: Sensitive data
- **L41562**: Requests from other sites
- **L41665**: Output and the Content Security Policy
- **L41763**: Outside services and webhooks
- **L41856**: What isn't covered yet

## L41910: Deployment
- **L41916**: Sections
- **L41930**: Related topics in other tabs
- **L41943**: What outlives a build
- **L41967**: Hosts and their places
- **L42040**: Place properties
- **L42085**: The manifest
- **L42289**: The compatibility window
- **L42517**: The update flow
- **L42524**: Stored data and time
- **L42543**: Build output
- **L42585**: The build report

## L42697: Technology we reuse
- **L42703**: What Laros builds
- **L42718**: Compiler and editor tools
- **L42748**: Build and server
- **L42764**: Browser runtime
- **L42782**: Data, jobs and storage
- **L42793**: Assets, content and translations
- **L42809**: Quality, testing and observability
- **L42822**: Browser features
- **L42841**: Standards
- **L42855**: Where each tool runs
- **L42877**: Hosts
- **L42883**: Rules for reused tools

## L42958: Roadmap and open questions
- **L42962**: Sections
- **L42973**: What ships when
- **L43069**: Known gaps
- **L43138**: Awaiting confirmation
- **L43158**: Open questions, in blocking order
- **L43180**: Known risks
- **L43253**: Settle while building
