# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42837 lines). Use exact line numbers with `read_file`.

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
- **L7798**: Types
- **L8926**: Declarations
- **L9539**: Expressions
- **L10117**: Statements
- **L10463**: Patterns
- **L10674**: Errors
- **L10867**: Markup
- **L11452**: Styles
- **L11677**: Effects and contexts
- **L12119**: Modules
- **L12556**: Attributes

## L12703: API reference
- **L12711**: Sections
- **L12741**: Related topics in other tabs
- **L12753**: How to read an entry
- **L12776**: The rules every API follows
- **L12806**: One name for one concept
- **L12840**: The example app
- **L12966**: 1. Values: the built-in types and their members
- **L13568**: 2. Failures: results, errors, statuses and deadlines
- **L13840**: 3. The common modules
- **L14102**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14365**: 5. Server functions, endpoints and raw routes
- **L14999**: 6. Sign-in, providers and cookies
- **L15969**: 7. Other services: `http` and npm packages
- **L16486**: 8. Data: the database, tags and freshness
- **L16551**: 9. Live values: reads, streams and their states
- **L16637**: 10. Actions, saves and streams
- **L17314**: 11. Forms, drafts and uploads
- **L17721**: 12. Components, state and the browser
- **L17952**: 13. Pages, navigation, the head, and files
- **L18417**: 14. Markup, built-in components, bindings and styling
- **L18629**: 15. The platform: new builds, offline, workers, web push and installing
- **L19159**: 16. Observability: logs, metrics, traces and browser logs
- **L19291**: 17. Configuration, setting by setting
- **L19591**: 18. Hosts, browsers, downloads and the wire
- **L19983**: 19. Tests
- **L20159**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20607**: The names table

## L22189: The graph
- **L22206**: Sections
- **L22244**: Related topics in other tabs
- **L22259**: 1. The idea on one page
- **L22479**: 2. Words
- **L22559**: 3. Inputs and keys
- **L22712**: 4. Pages: copies and the two answers
- **L23375**: 5. Copies over time: validity and freshness
- **L23532**: 6. Where code may run: places, client files and packages
- **L23694**: 7. Reaction speed: the one measure
- **L23772**: 8. Loading ahead
- **L23866**: 9. Trips
- **L24018**: 10. Privacy: nothing of one visitor reaches another
- **L24108**: 11. Failures: where they show
- **L24244**: 12. Streams, Stop and built-in components
- **L24340**: 13. Forms, passwords and drafts
- **L24457**: 14. Offline, the service worker, push, install and workers
- **L24588**: 15. Download size, browsers and dates
- **L24708**: 16. Errors: one rule
- **L24875**: 17. Lifecycles
- **L25017**: 18. Hover, laros inspect and the build report
- **L25177**: 19. Where the graph sits in the pipeline
- **L25201**: 20. Nodes and bodies
- **L25264**: 21. Links
- **L25300**: 22. Facts
- **L25605**: 23. What links become: the mechanism table
- **L25758**: 24. Server code: the schedule
- **L25856**: 25. Building it, and keeping it current
- **L25913**: 26. The items marked later

## L26107: Compiler
- **L26113**: Sections
- **L26138**: Related topics in other tabs
- **L26150**: 1. What this tab is
- **L26183**: 2. The pipeline
- **L26239**: 3. Five details
- **L26315**: 4. Error nodes
- **L26340**: 5. The graph, as a stage
- **L26361**: 6. What the compiler reads from outside
- **L26389**: 7. Lowering and the emitters: the two output forms
- **L27431**: 8. The language server
- **L27492**: 9. Incremental builds and the 50 ms target
- **L28266**: 10. The front end
- **L29217**: 11. Type checking
- **L30008**: 12. Diagnostics
- **L30484**: 13. The fact engine
- **L31481**: 14. Keys and the route graph
- **L32395**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33449**: 16. Styles and content
- **L34339**: 17. The server runtime: how a server builds and sends a page
- **L35686**: 18. The browser runtime, and the other modules
- **L36964**: 19. The tools built on the compiler
- **L37962**: 20. The parse-back check

## L38772: Runtime
- **L38790**: Sections
- **L38807**: Related topics in other tabs
- **L38823**: Tasks, lifetimes and modules
- **L38903**: Calls and the envelope
- **L39073**: The wire format
- **L39269**: Frames
- **L39435**: The browser runtime: attaching and updating
- **L39598**: Failures and retries
- **L39818**: Writes and idempotency
- **L40003**: The outbox
- **L40051**: Jobs
- **L40149**: Identity in the runtime
- **L40274**: The service worker and the device store
- **L40400**: The server process

## L40481: Security
- **L40487**: Sections
- **L40503**: Related topics in other tabs
- **L40516**: What it protects against
- **L40571**: Trust boundaries
- **L40625**: Providers
- **L40770**: Endpoints and authority
- **L40851**: Page gates
- **L40956**: Owners
- **L41043**: Sensitive data
- **L41129**: Requests from other sites
- **L41232**: Output and the Content Security Policy
- **L41330**: Outside services and webhooks
- **L41423**: What isn't covered yet

## L41477: Deployment
- **L41483**: Sections
- **L41497**: Related topics in other tabs
- **L41510**: What outlives a build
- **L41534**: Hosts and their places
- **L41607**: Place properties
- **L41652**: The manifest
- **L41856**: The compatibility window
- **L42084**: The update flow
- **L42091**: Stored data and time
- **L42110**: Build output
- **L42152**: The build report

## L42264: Technology we reuse
- **L42270**: What Laros builds
- **L42285**: Compiler and editor tools
- **L42315**: Build and server
- **L42331**: Browser runtime
- **L42349**: Data, jobs and storage
- **L42360**: Assets, content and translations
- **L42376**: Quality, testing and observability
- **L42389**: Browser features
- **L42408**: Standards
- **L42422**: Where each tool runs
- **L42444**: Hosts
- **L42450**: Rules for reused tools

## L42525: Roadmap and open questions
- **L42529**: Sections
- **L42540**: What ships when
- **L42636**: Known gaps
- **L42705**: Awaiting confirmation
- **L42725**: Open questions, in blocking order
- **L42747**: Known risks
- **L42820**: Settle while building
