# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43739 lines). Use exact line numbers with `read_file`.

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
- **L23552**: 4. Pages: copies and the two answers
- **L24218**: 5. Copies over time: validity and freshness
- **L24375**: 6. Where code may run: places, client files and packages
- **L24537**: 7. Reaction speed: the one measure
- **L24615**: 8. Loading ahead
- **L24709**: 9. Trips
- **L24861**: 10. Privacy: nothing of one visitor reaches another
- **L24951**: 11. Failures: where they show
- **L25087**: 12. Streams, Stop and built-in components
- **L25183**: 13. Forms, passwords and drafts
- **L25301**: 14. Offline, the service worker, push, install and workers
- **L25432**: 15. Download size, browsers and dates
- **L25552**: 16. Errors: one rule
- **L25709**: 17. Lifecycles
- **L25851**: 18. Hover, laros inspect and the build report
- **L26011**: 19. Where the graph sits in the pipeline
- **L26035**: 20. Nodes and bodies
- **L26098**: 21. Links
- **L26134**: 22. Facts
- **L26440**: 23. What links become: the mechanism table
- **L26593**: 24. Server code: the schedule
- **L26691**: 25. Building it, and keeping it current
- **L26747**: 26. The items marked later

## L26941: Compiler
- **L26947**: Sections
- **L26972**: Related topics in other tabs
- **L26984**: 1. What this tab is
- **L27017**: 2. The pipeline
- **L27073**: 3. Five details
- **L27150**: 4. Error nodes
- **L27175**: 5. The graph, as a stage
- **L27196**: 6. What the compiler reads from outside
- **L27226**: 7. Lowering and the emitters: the two output forms
- **L28269**: 8. The language server
- **L28330**: 9. Incremental builds and the 50 ms target
- **L29103**: 10. The front end
- **L30085**: 11. Type checking
- **L30872**: 12. Diagnostics
- **L31373**: 13. The fact engine
- **L32433**: 14. Keys and the route graph
- **L33342**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34393**: 16. Styles and content
- **L35283**: 17. The server runtime: how a server builds and sends a page
- **L36630**: 18. The browser runtime, and the other modules
- **L37911**: 19. The tools built on the compiler
- **L38909**: 20. The parse-back check

## L39676: Runtime
- **L39694**: Sections
- **L39711**: Related topics in other tabs
- **L39727**: Tasks, lifetimes and modules
- **L39807**: Calls and the envelope
- **L39977**: The wire format
- **L40173**: Frames
- **L40339**: The browser runtime: attaching and updating
- **L40502**: Failures and retries
- **L40722**: Writes and idempotency
- **L40907**: The outbox
- **L40955**: Jobs
- **L41053**: Identity in the runtime
- **L41178**: The service worker and the device store
- **L41304**: The server process

## L41385: Security
- **L41391**: Sections
- **L41407**: Related topics in other tabs
- **L41420**: What it protects against
- **L41475**: Trust boundaries
- **L41529**: Providers
- **L41674**: Endpoints and authority
- **L41755**: Page gates
- **L41860**: Owners
- **L41947**: Sensitive data
- **L42033**: Requests from other sites
- **L42136**: Output and the Content Security Policy
- **L42234**: Outside services and webhooks
- **L42327**: What isn't covered yet

## L42381: Deployment
- **L42387**: Sections
- **L42401**: Related topics in other tabs
- **L42414**: What outlives a build
- **L42438**: Hosts and their places
- **L42511**: Place properties
- **L42556**: The manifest
- **L42760**: The compatibility window
- **L42988**: The update flow
- **L42995**: Stored data and time
- **L43014**: Build output
- **L43056**: The build report

## L43168: Technology we reuse
- **L43174**: What Laros builds
- **L43189**: Compiler and editor tools
- **L43218**: Build and server
- **L43234**: Browser runtime
- **L43252**: Data, jobs and storage
- **L43263**: Assets, content and translations
- **L43279**: Quality, testing and observability
- **L43292**: Browser features
- **L43311**: Standards
- **L43325**: Where each tool runs
- **L43347**: Hosts
- **L43353**: Rules for reused tools

## L43427: Roadmap and open questions
- **L43431**: Sections
- **L43442**: What ships when
- **L43538**: Known gaps
- **L43607**: Awaiting confirmation
- **L43627**: Open questions, in blocking order
- **L43649**: Known risks
- **L43722**: Settle while building
