# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43384 lines). Use exact line numbers with `read_file`.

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
- **L7269**: Lexical structure
- **L7939**: Types
- **L9070**: Declarations
- **L9789**: Expressions
- **L10400**: Statements
- **L10768**: Patterns
- **L10980**: Errors
- **L11173**: Markup
- **L11836**: Styles
- **L12061**: Effects and contexts
- **L12503**: Modules
- **L12999**: Attributes

## L13146: API reference
- **L13154**: Sections
- **L13184**: Related topics in other tabs
- **L13196**: How to read an entry
- **L13219**: The rules every API follows
- **L13249**: One name for one concept
- **L13283**: The example app
- **L13409**: 1. Values: the built-in types and their members
- **L14011**: 2. Failures: results, errors, statuses and deadlines
- **L14283**: 3. The common modules
- **L14591**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14854**: 5. Server functions, endpoints and raw routes
- **L15490**: 6. Sign-in, providers and cookies
- **L16460**: 7. Other services: `http` and npm packages
- **L16977**: 8. Data: the database, tags and freshness
- **L17042**: 9. Live values: reads, streams and their states
- **L17128**: 10. Actions, saves and streams
- **L17805**: 11. Forms, drafts and uploads
- **L18212**: 12. Components, state and the browser
- **L18443**: 13. Pages, navigation, the head, and files
- **L18908**: 14. Markup, built-in components, bindings and styling
- **L19120**: 15. The platform: new builds, offline, workers, web push and installing
- **L19650**: 16. Observability: logs, metrics, traces and browser logs
- **L19782**: 17. Configuration, setting by setting
- **L20082**: 18. Hosts, browsers, downloads and the wire
- **L20474**: 19. Tests
- **L20650**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21101**: The names table

## L22683: The graph
- **L22700**: Sections
- **L22738**: Related topics in other tabs
- **L22753**: 1. The idea on one page
- **L22973**: 2. Words
- **L23053**: 3. Inputs and keys
- **L23206**: 4. Pages: copies and the two answers
- **L23869**: 5. Copies over time: validity and freshness
- **L24026**: 6. Where code may run: places, client files and packages
- **L24188**: 7. Reaction speed: the one measure
- **L24266**: 8. Loading ahead
- **L24360**: 9. Trips
- **L24512**: 10. Privacy: nothing of one visitor reaches another
- **L24602**: 11. Failures: where they show
- **L24738**: 12. Streams, Stop and built-in components
- **L24834**: 13. Forms, passwords and drafts
- **L24951**: 14. Offline, the service worker, push, install and workers
- **L25082**: 15. Download size, browsers and dates
- **L25202**: 16. Errors: one rule
- **L25369**: 17. Lifecycles
- **L25511**: 18. Hover, laros inspect and the build report
- **L25671**: 19. Where the graph sits in the pipeline
- **L25695**: 20. Nodes and bodies
- **L25758**: 21. Links
- **L25794**: 22. Facts
- **L26099**: 23. What links become: the mechanism table
- **L26252**: 24. Server code: the schedule
- **L26350**: 25. Building it, and keeping it current
- **L26407**: 26. The items marked later

## L26601: Compiler
- **L26607**: Sections
- **L26632**: Related topics in other tabs
- **L26644**: 1. What this tab is
- **L26677**: 2. The pipeline
- **L26733**: 3. Five details
- **L26809**: 4. Error nodes
- **L26834**: 5. The graph, as a stage
- **L26855**: 6. What the compiler reads from outside
- **L26883**: 7. Lowering and the emitters: the two output forms
- **L27925**: 8. The language server
- **L27986**: 9. Incremental builds and the 50 ms target
- **L28760**: 10. The front end
- **L29739**: 11. Type checking
- **L30531**: 12. Diagnostics
- **L31034**: 13. The fact engine
- **L32031**: 14. Keys and the route graph
- **L32945**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33999**: 16. Styles and content
- **L34889**: 17. The server runtime: how a server builds and sends a page
- **L36236**: 18. The browser runtime, and the other modules
- **L37514**: 19. The tools built on the compiler
- **L38509**: 20. The parse-back check

## L39319: Runtime
- **L39337**: Sections
- **L39354**: Related topics in other tabs
- **L39370**: Tasks, lifetimes and modules
- **L39450**: Calls and the envelope
- **L39620**: The wire format
- **L39816**: Frames
- **L39982**: The browser runtime: attaching and updating
- **L40145**: Failures and retries
- **L40365**: Writes and idempotency
- **L40550**: The outbox
- **L40598**: Jobs
- **L40696**: Identity in the runtime
- **L40821**: The service worker and the device store
- **L40947**: The server process

## L41028: Security
- **L41034**: Sections
- **L41050**: Related topics in other tabs
- **L41063**: What it protects against
- **L41118**: Trust boundaries
- **L41172**: Providers
- **L41317**: Endpoints and authority
- **L41398**: Page gates
- **L41503**: Owners
- **L41590**: Sensitive data
- **L41676**: Requests from other sites
- **L41779**: Output and the Content Security Policy
- **L41877**: Outside services and webhooks
- **L41970**: What isn't covered yet

## L42024: Deployment
- **L42030**: Sections
- **L42044**: Related topics in other tabs
- **L42057**: What outlives a build
- **L42081**: Hosts and their places
- **L42154**: Place properties
- **L42199**: The manifest
- **L42403**: The compatibility window
- **L42631**: The update flow
- **L42638**: Stored data and time
- **L42657**: Build output
- **L42699**: The build report

## L42811: Technology we reuse
- **L42817**: What Laros builds
- **L42832**: Compiler and editor tools
- **L42862**: Build and server
- **L42878**: Browser runtime
- **L42896**: Data, jobs and storage
- **L42907**: Assets, content and translations
- **L42923**: Quality, testing and observability
- **L42936**: Browser features
- **L42955**: Standards
- **L42969**: Where each tool runs
- **L42991**: Hosts
- **L42997**: Rules for reused tools

## L43072: Roadmap and open questions
- **L43076**: Sections
- **L43087**: What ships when
- **L43183**: Known gaps
- **L43252**: Awaiting confirmation
- **L43272**: Open questions, in blocking order
- **L43294**: Known risks
- **L43367**: Settle while building
