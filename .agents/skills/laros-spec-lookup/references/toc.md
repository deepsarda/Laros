# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43323 lines). Use exact line numbers with `read_file`.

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
- **L7935**: Types
- **L9066**: Declarations
- **L9780**: Expressions
- **L10390**: Statements
- **L10755**: Patterns
- **L10967**: Errors
- **L11160**: Markup
- **L11799**: Styles
- **L12024**: Effects and contexts
- **L12466**: Modules
- **L12961**: Attributes

## L13108: API reference
- **L13116**: Sections
- **L13146**: Related topics in other tabs
- **L13158**: How to read an entry
- **L13181**: The rules every API follows
- **L13211**: One name for one concept
- **L13245**: The example app
- **L13371**: 1. Values: the built-in types and their members
- **L13973**: 2. Failures: results, errors, statuses and deadlines
- **L14245**: 3. The common modules
- **L14553**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14816**: 5. Server functions, endpoints and raw routes
- **L15452**: 6. Sign-in, providers and cookies
- **L16422**: 7. Other services: `http` and npm packages
- **L16939**: 8. Data: the database, tags and freshness
- **L17004**: 9. Live values: reads, streams and their states
- **L17090**: 10. Actions, saves and streams
- **L17767**: 11. Forms, drafts and uploads
- **L18174**: 12. Components, state and the browser
- **L18405**: 13. Pages, navigation, the head, and files
- **L18870**: 14. Markup, built-in components, bindings and styling
- **L19082**: 15. The platform: new builds, offline, workers, web push and installing
- **L19612**: 16. Observability: logs, metrics, traces and browser logs
- **L19744**: 17. Configuration, setting by setting
- **L20044**: 18. Hosts, browsers, downloads and the wire
- **L20436**: 19. Tests
- **L20612**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21063**: The names table

## L22645: The graph
- **L22662**: Sections
- **L22700**: Related topics in other tabs
- **L22715**: 1. The idea on one page
- **L22935**: 2. Words
- **L23015**: 3. Inputs and keys
- **L23168**: 4. Pages: copies and the two answers
- **L23831**: 5. Copies over time: validity and freshness
- **L23988**: 6. Where code may run: places, client files and packages
- **L24150**: 7. Reaction speed: the one measure
- **L24228**: 8. Loading ahead
- **L24322**: 9. Trips
- **L24474**: 10. Privacy: nothing of one visitor reaches another
- **L24564**: 11. Failures: where they show
- **L24700**: 12. Streams, Stop and built-in components
- **L24796**: 13. Forms, passwords and drafts
- **L24913**: 14. Offline, the service worker, push, install and workers
- **L25044**: 15. Download size, browsers and dates
- **L25164**: 16. Errors: one rule
- **L25331**: 17. Lifecycles
- **L25473**: 18. Hover, laros inspect and the build report
- **L25633**: 19. Where the graph sits in the pipeline
- **L25657**: 20. Nodes and bodies
- **L25720**: 21. Links
- **L25756**: 22. Facts
- **L26061**: 23. What links become: the mechanism table
- **L26214**: 24. Server code: the schedule
- **L26312**: 25. Building it, and keeping it current
- **L26369**: 26. The items marked later

## L26563: Compiler
- **L26569**: Sections
- **L26594**: Related topics in other tabs
- **L26606**: 1. What this tab is
- **L26639**: 2. The pipeline
- **L26695**: 3. Five details
- **L26771**: 4. Error nodes
- **L26796**: 5. The graph, as a stage
- **L26817**: 6. What the compiler reads from outside
- **L26845**: 7. Lowering and the emitters: the two output forms
- **L27887**: 8. The language server
- **L27948**: 9. Incremental builds and the 50 ms target
- **L28722**: 10. The front end
- **L29693**: 11. Type checking
- **L30485**: 12. Diagnostics
- **L30970**: 13. The fact engine
- **L31967**: 14. Keys and the route graph
- **L32881**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33935**: 16. Styles and content
- **L34825**: 17. The server runtime: how a server builds and sends a page
- **L36172**: 18. The browser runtime, and the other modules
- **L37450**: 19. The tools built on the compiler
- **L38448**: 20. The parse-back check

## L39258: Runtime
- **L39276**: Sections
- **L39293**: Related topics in other tabs
- **L39309**: Tasks, lifetimes and modules
- **L39389**: Calls and the envelope
- **L39559**: The wire format
- **L39755**: Frames
- **L39921**: The browser runtime: attaching and updating
- **L40084**: Failures and retries
- **L40304**: Writes and idempotency
- **L40489**: The outbox
- **L40537**: Jobs
- **L40635**: Identity in the runtime
- **L40760**: The service worker and the device store
- **L40886**: The server process

## L40967: Security
- **L40973**: Sections
- **L40989**: Related topics in other tabs
- **L41002**: What it protects against
- **L41057**: Trust boundaries
- **L41111**: Providers
- **L41256**: Endpoints and authority
- **L41337**: Page gates
- **L41442**: Owners
- **L41529**: Sensitive data
- **L41615**: Requests from other sites
- **L41718**: Output and the Content Security Policy
- **L41816**: Outside services and webhooks
- **L41909**: What isn't covered yet

## L41963: Deployment
- **L41969**: Sections
- **L41983**: Related topics in other tabs
- **L41996**: What outlives a build
- **L42020**: Hosts and their places
- **L42093**: Place properties
- **L42138**: The manifest
- **L42342**: The compatibility window
- **L42570**: The update flow
- **L42577**: Stored data and time
- **L42596**: Build output
- **L42638**: The build report

## L42750: Technology we reuse
- **L42756**: What Laros builds
- **L42771**: Compiler and editor tools
- **L42801**: Build and server
- **L42817**: Browser runtime
- **L42835**: Data, jobs and storage
- **L42846**: Assets, content and translations
- **L42862**: Quality, testing and observability
- **L42875**: Browser features
- **L42894**: Standards
- **L42908**: Where each tool runs
- **L42930**: Hosts
- **L42936**: Rules for reused tools

## L43011: Roadmap and open questions
- **L43015**: Sections
- **L43026**: What ships when
- **L43122**: Known gaps
- **L43191**: Awaiting confirmation
- **L43211**: Open questions, in blocking order
- **L43233**: Known risks
- **L43306**: Settle while building
