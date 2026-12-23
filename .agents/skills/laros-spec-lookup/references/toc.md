# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42912 lines). Use exact line numbers with `read_file`.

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
- **L7801**: Types
- **L8929**: Declarations
- **L9563**: Expressions
- **L10173**: Statements
- **L10523**: Patterns
- **L10734**: Errors
- **L10927**: Markup
- **L11522**: Styles
- **L11747**: Effects and contexts
- **L12189**: Modules
- **L12626**: Attributes

## L12773: API reference
- **L12781**: Sections
- **L12811**: Related topics in other tabs
- **L12823**: How to read an entry
- **L12846**: The rules every API follows
- **L12876**: One name for one concept
- **L12910**: The example app
- **L13036**: 1. Values: the built-in types and their members
- **L13638**: 2. Failures: results, errors, statuses and deadlines
- **L13910**: 3. The common modules
- **L14172**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14435**: 5. Server functions, endpoints and raw routes
- **L15069**: 6. Sign-in, providers and cookies
- **L16039**: 7. Other services: `http` and npm packages
- **L16556**: 8. Data: the database, tags and freshness
- **L16621**: 9. Live values: reads, streams and their states
- **L16707**: 10. Actions, saves and streams
- **L17384**: 11. Forms, drafts and uploads
- **L17791**: 12. Components, state and the browser
- **L18022**: 13. Pages, navigation, the head, and files
- **L18487**: 14. Markup, built-in components, bindings and styling
- **L18699**: 15. The platform: new builds, offline, workers, web push and installing
- **L19229**: 16. Observability: logs, metrics, traces and browser logs
- **L19361**: 17. Configuration, setting by setting
- **L19661**: 18. Hosts, browsers, downloads and the wire
- **L20053**: 19. Tests
- **L20229**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20677**: The names table

## L22259: The graph
- **L22276**: Sections
- **L22314**: Related topics in other tabs
- **L22329**: 1. The idea on one page
- **L22549**: 2. Words
- **L22629**: 3. Inputs and keys
- **L22782**: 4. Pages: copies and the two answers
- **L23445**: 5. Copies over time: validity and freshness
- **L23602**: 6. Where code may run: places, client files and packages
- **L23764**: 7. Reaction speed: the one measure
- **L23842**: 8. Loading ahead
- **L23936**: 9. Trips
- **L24088**: 10. Privacy: nothing of one visitor reaches another
- **L24178**: 11. Failures: where they show
- **L24314**: 12. Streams, Stop and built-in components
- **L24410**: 13. Forms, passwords and drafts
- **L24527**: 14. Offline, the service worker, push, install and workers
- **L24658**: 15. Download size, browsers and dates
- **L24778**: 16. Errors: one rule
- **L24945**: 17. Lifecycles
- **L25087**: 18. Hover, laros inspect and the build report
- **L25247**: 19. Where the graph sits in the pipeline
- **L25271**: 20. Nodes and bodies
- **L25334**: 21. Links
- **L25370**: 22. Facts
- **L25675**: 23. What links become: the mechanism table
- **L25828**: 24. Server code: the schedule
- **L25926**: 25. Building it, and keeping it current
- **L25983**: 26. The items marked later

## L26177: Compiler
- **L26183**: Sections
- **L26208**: Related topics in other tabs
- **L26220**: 1. What this tab is
- **L26253**: 2. The pipeline
- **L26309**: 3. Five details
- **L26385**: 4. Error nodes
- **L26410**: 5. The graph, as a stage
- **L26431**: 6. What the compiler reads from outside
- **L26459**: 7. Lowering and the emitters: the two output forms
- **L27501**: 8. The language server
- **L27562**: 9. Incremental builds and the 50 ms target
- **L28336**: 10. The front end
- **L29292**: 11. Type checking
- **L30083**: 12. Diagnostics
- **L30559**: 13. The fact engine
- **L31556**: 14. Keys and the route graph
- **L32470**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33524**: 16. Styles and content
- **L34414**: 17. The server runtime: how a server builds and sends a page
- **L35761**: 18. The browser runtime, and the other modules
- **L37039**: 19. The tools built on the compiler
- **L38037**: 20. The parse-back check

## L38847: Runtime
- **L38865**: Sections
- **L38882**: Related topics in other tabs
- **L38898**: Tasks, lifetimes and modules
- **L38978**: Calls and the envelope
- **L39148**: The wire format
- **L39344**: Frames
- **L39510**: The browser runtime: attaching and updating
- **L39673**: Failures and retries
- **L39893**: Writes and idempotency
- **L40078**: The outbox
- **L40126**: Jobs
- **L40224**: Identity in the runtime
- **L40349**: The service worker and the device store
- **L40475**: The server process

## L40556: Security
- **L40562**: Sections
- **L40578**: Related topics in other tabs
- **L40591**: What it protects against
- **L40646**: Trust boundaries
- **L40700**: Providers
- **L40845**: Endpoints and authority
- **L40926**: Page gates
- **L41031**: Owners
- **L41118**: Sensitive data
- **L41204**: Requests from other sites
- **L41307**: Output and the Content Security Policy
- **L41405**: Outside services and webhooks
- **L41498**: What isn't covered yet

## L41552: Deployment
- **L41558**: Sections
- **L41572**: Related topics in other tabs
- **L41585**: What outlives a build
- **L41609**: Hosts and their places
- **L41682**: Place properties
- **L41727**: The manifest
- **L41931**: The compatibility window
- **L42159**: The update flow
- **L42166**: Stored data and time
- **L42185**: Build output
- **L42227**: The build report

## L42339: Technology we reuse
- **L42345**: What Laros builds
- **L42360**: Compiler and editor tools
- **L42390**: Build and server
- **L42406**: Browser runtime
- **L42424**: Data, jobs and storage
- **L42435**: Assets, content and translations
- **L42451**: Quality, testing and observability
- **L42464**: Browser features
- **L42483**: Standards
- **L42497**: Where each tool runs
- **L42519**: Hosts
- **L42525**: Rules for reused tools

## L42600: Roadmap and open questions
- **L42604**: Sections
- **L42615**: What ships when
- **L42711**: Known gaps
- **L42780**: Awaiting confirmation
- **L42800**: Open questions, in blocking order
- **L42822**: Known risks
- **L42895**: Settle while building
