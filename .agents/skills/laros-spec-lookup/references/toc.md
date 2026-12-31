# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43753 lines). Use exact line numbers with `read_file`.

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
- **L9899**: Expressions
- **L10542**: Statements
- **L10911**: Patterns
- **L11133**: Errors
- **L11327**: Markup
- **L12006**: Styles
- **L12231**: Effects and contexts
- **L12677**: Modules
- **L13145**: Attributes

## L13292: API reference
- **L13300**: Sections
- **L13330**: Related topics in other tabs
- **L13342**: How to read an entry
- **L13365**: The rules every API follows
- **L13395**: One name for one concept
- **L13429**: The example app
- **L13555**: 1. Values: the built-in types and their members
- **L14178**: 2. Failures: results, errors, statuses and deadlines
- **L14451**: 3. The common modules
- **L14761**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15032**: 5. Server functions, endpoints and raw routes
- **L15671**: 6. Sign-in, providers and cookies
- **L16641**: 7. Other services: `http` and npm packages
- **L17198**: 8. Data: the database, tags and freshness
- **L17264**: 9. Live values: reads, streams and their states
- **L17350**: 10. Actions, saves and streams
- **L18058**: 11. Forms, drafts and uploads
- **L18466**: 12. Components, state and the browser
- **L18696**: 13. Pages, navigation, the head, and files
- **L19172**: 14. Markup, built-in components, bindings and styling
- **L19386**: 15. The platform: new builds, offline, workers, web push and installing
- **L19926**: 16. Observability: logs, metrics, traces and browser logs
- **L20058**: 17. Configuration, setting by setting
- **L20376**: 18. Hosts, browsers, downloads and the wire
- **L20768**: 19. Tests
- **L20957**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21422**: The names table

## L23029: The graph
- **L23046**: Sections
- **L23084**: Related topics in other tabs
- **L23099**: 1. The idea on one page
- **L23319**: 2. Words
- **L23399**: 3. Inputs and keys
- **L23551**: 4. Pages: copies and the two answers
- **L24208**: 5. Copies over time: validity and freshness
- **L24365**: 6. Where code may run: places, client files and packages
- **L24528**: 7. Reaction speed: the one measure
- **L24606**: 8. Loading ahead
- **L24700**: 9. Trips
- **L24852**: 10. Privacy: nothing of one visitor reaches another
- **L24942**: 11. Failures: where they show
- **L25078**: 12. Streams, Stop and built-in components
- **L25174**: 13. Forms, passwords and drafts
- **L25292**: 14. Offline, the service worker, push, install and workers
- **L25423**: 15. Download size, browsers and dates
- **L25543**: 16. Errors: one rule
- **L25700**: 17. Lifecycles
- **L25842**: 18. Hover, laros inspect and the build report
- **L26002**: 19. Where the graph sits in the pipeline
- **L26026**: 20. Nodes and bodies
- **L26089**: 21. Links
- **L26125**: 22. Facts
- **L26431**: 23. What links become: the mechanism table
- **L26584**: 24. Server code: the schedule
- **L26682**: 25. Building it, and keeping it current
- **L26738**: 26. The items marked later

## L26932: Compiler
- **L26938**: Sections
- **L26963**: Related topics in other tabs
- **L26975**: 1. What this tab is
- **L27008**: 2. The pipeline
- **L27064**: 3. Five details
- **L27141**: 4. Error nodes
- **L27166**: 5. The graph, as a stage
- **L27187**: 6. What the compiler reads from outside
- **L27217**: 7. Lowering and the emitters: the two output forms
- **L28260**: 8. The language server
- **L28321**: 9. Incremental builds and the 50 ms target
- **L29094**: 10. The front end
- **L30076**: 11. Type checking
- **L30863**: 12. Diagnostics
- **L31365**: 13. The fact engine
- **L32426**: 14. Keys and the route graph
- **L33357**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34407**: 16. Styles and content
- **L35297**: 17. The server runtime: how a server builds and sends a page
- **L36644**: 18. The browser runtime, and the other modules
- **L37925**: 19. The tools built on the compiler
- **L38923**: 20. The parse-back check

## L39690: Runtime
- **L39708**: Sections
- **L39725**: Related topics in other tabs
- **L39741**: Tasks, lifetimes and modules
- **L39821**: Calls and the envelope
- **L39991**: The wire format
- **L40187**: Frames
- **L40353**: The browser runtime: attaching and updating
- **L40516**: Failures and retries
- **L40736**: Writes and idempotency
- **L40921**: The outbox
- **L40969**: Jobs
- **L41067**: Identity in the runtime
- **L41192**: The service worker and the device store
- **L41318**: The server process

## L41399: Security
- **L41405**: Sections
- **L41421**: Related topics in other tabs
- **L41434**: What it protects against
- **L41489**: Trust boundaries
- **L41543**: Providers
- **L41688**: Endpoints and authority
- **L41769**: Page gates
- **L41874**: Owners
- **L41961**: Sensitive data
- **L42047**: Requests from other sites
- **L42150**: Output and the Content Security Policy
- **L42248**: Outside services and webhooks
- **L42341**: What isn't covered yet

## L42395: Deployment
- **L42401**: Sections
- **L42415**: Related topics in other tabs
- **L42428**: What outlives a build
- **L42452**: Hosts and their places
- **L42525**: Place properties
- **L42570**: The manifest
- **L42774**: The compatibility window
- **L43002**: The update flow
- **L43009**: Stored data and time
- **L43028**: Build output
- **L43070**: The build report

## L43182: Technology we reuse
- **L43188**: What Laros builds
- **L43203**: Compiler and editor tools
- **L43232**: Build and server
- **L43248**: Browser runtime
- **L43266**: Data, jobs and storage
- **L43277**: Assets, content and translations
- **L43293**: Quality, testing and observability
- **L43306**: Browser features
- **L43325**: Standards
- **L43339**: Where each tool runs
- **L43361**: Hosts
- **L43367**: Rules for reused tools

## L43441: Roadmap and open questions
- **L43445**: Sections
- **L43456**: What ships when
- **L43552**: Known gaps
- **L43621**: Awaiting confirmation
- **L43641**: Open questions, in blocking order
- **L43663**: Known risks
- **L43736**: Settle while building
