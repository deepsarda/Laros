# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43411 lines). Use exact line numbers with `read_file`.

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
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9089**: Declarations
- **L9811**: Expressions
- **L10422**: Statements
- **L10790**: Patterns
- **L11002**: Errors
- **L11195**: Markup
- **L11858**: Styles
- **L12083**: Effects and contexts
- **L12525**: Modules
- **L13021**: Attributes

## L13168: API reference
- **L13176**: Sections
- **L13206**: Related topics in other tabs
- **L13218**: How to read an entry
- **L13241**: The rules every API follows
- **L13271**: One name for one concept
- **L13305**: The example app
- **L13431**: 1. Values: the built-in types and their members
- **L14033**: 2. Failures: results, errors, statuses and deadlines
- **L14305**: 3. The common modules
- **L14613**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14879**: 5. Server functions, endpoints and raw routes
- **L15515**: 6. Sign-in, providers and cookies
- **L16485**: 7. Other services: `http` and npm packages
- **L17002**: 8. Data: the database, tags and freshness
- **L17067**: 9. Live values: reads, streams and their states
- **L17153**: 10. Actions, saves and streams
- **L17830**: 11. Forms, drafts and uploads
- **L18237**: 12. Components, state and the browser
- **L18468**: 13. Pages, navigation, the head, and files
- **L18933**: 14. Markup, built-in components, bindings and styling
- **L19145**: 15. The platform: new builds, offline, workers, web push and installing
- **L19675**: 16. Observability: logs, metrics, traces and browser logs
- **L19807**: 17. Configuration, setting by setting
- **L20107**: 18. Hosts, browsers, downloads and the wire
- **L20499**: 19. Tests
- **L20675**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21126**: The names table

## L22708: The graph
- **L22725**: Sections
- **L22763**: Related topics in other tabs
- **L22778**: 1. The idea on one page
- **L22998**: 2. Words
- **L23078**: 3. Inputs and keys
- **L23231**: 4. Pages: copies and the two answers
- **L23894**: 5. Copies over time: validity and freshness
- **L24051**: 6. Where code may run: places, client files and packages
- **L24213**: 7. Reaction speed: the one measure
- **L24291**: 8. Loading ahead
- **L24385**: 9. Trips
- **L24537**: 10. Privacy: nothing of one visitor reaches another
- **L24627**: 11. Failures: where they show
- **L24763**: 12. Streams, Stop and built-in components
- **L24859**: 13. Forms, passwords and drafts
- **L24976**: 14. Offline, the service worker, push, install and workers
- **L25107**: 15. Download size, browsers and dates
- **L25227**: 16. Errors: one rule
- **L25394**: 17. Lifecycles
- **L25536**: 18. Hover, laros inspect and the build report
- **L25696**: 19. Where the graph sits in the pipeline
- **L25720**: 20. Nodes and bodies
- **L25783**: 21. Links
- **L25819**: 22. Facts
- **L26124**: 23. What links become: the mechanism table
- **L26277**: 24. Server code: the schedule
- **L26375**: 25. Building it, and keeping it current
- **L26432**: 26. The items marked later

## L26626: Compiler
- **L26632**: Sections
- **L26657**: Related topics in other tabs
- **L26669**: 1. What this tab is
- **L26702**: 2. The pipeline
- **L26758**: 3. Five details
- **L26834**: 4. Error nodes
- **L26859**: 5. The graph, as a stage
- **L26880**: 6. What the compiler reads from outside
- **L26908**: 7. Lowering and the emitters: the two output forms
- **L27950**: 8. The language server
- **L28011**: 9. Incremental builds and the 50 ms target
- **L28787**: 10. The front end
- **L29766**: 11. Type checking
- **L30558**: 12. Diagnostics
- **L31061**: 13. The fact engine
- **L32058**: 14. Keys and the route graph
- **L32972**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34026**: 16. Styles and content
- **L34916**: 17. The server runtime: how a server builds and sends a page
- **L36263**: 18. The browser runtime, and the other modules
- **L37541**: 19. The tools built on the compiler
- **L38536**: 20. The parse-back check

## L39346: Runtime
- **L39364**: Sections
- **L39381**: Related topics in other tabs
- **L39397**: Tasks, lifetimes and modules
- **L39477**: Calls and the envelope
- **L39647**: The wire format
- **L39843**: Frames
- **L40009**: The browser runtime: attaching and updating
- **L40172**: Failures and retries
- **L40392**: Writes and idempotency
- **L40577**: The outbox
- **L40625**: Jobs
- **L40723**: Identity in the runtime
- **L40848**: The service worker and the device store
- **L40974**: The server process

## L41055: Security
- **L41061**: Sections
- **L41077**: Related topics in other tabs
- **L41090**: What it protects against
- **L41145**: Trust boundaries
- **L41199**: Providers
- **L41344**: Endpoints and authority
- **L41425**: Page gates
- **L41530**: Owners
- **L41617**: Sensitive data
- **L41703**: Requests from other sites
- **L41806**: Output and the Content Security Policy
- **L41904**: Outside services and webhooks
- **L41997**: What isn't covered yet

## L42051: Deployment
- **L42057**: Sections
- **L42071**: Related topics in other tabs
- **L42084**: What outlives a build
- **L42108**: Hosts and their places
- **L42181**: Place properties
- **L42226**: The manifest
- **L42430**: The compatibility window
- **L42658**: The update flow
- **L42665**: Stored data and time
- **L42684**: Build output
- **L42726**: The build report

## L42838: Technology we reuse
- **L42844**: What Laros builds
- **L42859**: Compiler and editor tools
- **L42889**: Build and server
- **L42905**: Browser runtime
- **L42923**: Data, jobs and storage
- **L42934**: Assets, content and translations
- **L42950**: Quality, testing and observability
- **L42963**: Browser features
- **L42982**: Standards
- **L42996**: Where each tool runs
- **L43018**: Hosts
- **L43024**: Rules for reused tools

## L43099: Roadmap and open questions
- **L43103**: Sections
- **L43114**: What ships when
- **L43210**: Known gaps
- **L43279**: Awaiting confirmation
- **L43299**: Open questions, in blocking order
- **L43321**: Known risks
- **L43394**: Settle while building
