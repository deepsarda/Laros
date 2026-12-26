# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43321 lines). Use exact line numbers with `read_file`.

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
- **L9778**: Expressions
- **L10388**: Statements
- **L10753**: Patterns
- **L10965**: Errors
- **L11158**: Markup
- **L11797**: Styles
- **L12022**: Effects and contexts
- **L12464**: Modules
- **L12959**: Attributes

## L13106: API reference
- **L13114**: Sections
- **L13144**: Related topics in other tabs
- **L13156**: How to read an entry
- **L13179**: The rules every API follows
- **L13209**: One name for one concept
- **L13243**: The example app
- **L13369**: 1. Values: the built-in types and their members
- **L13971**: 2. Failures: results, errors, statuses and deadlines
- **L14243**: 3. The common modules
- **L14551**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14814**: 5. Server functions, endpoints and raw routes
- **L15450**: 6. Sign-in, providers and cookies
- **L16420**: 7. Other services: `http` and npm packages
- **L16937**: 8. Data: the database, tags and freshness
- **L17002**: 9. Live values: reads, streams and their states
- **L17088**: 10. Actions, saves and streams
- **L17765**: 11. Forms, drafts and uploads
- **L18172**: 12. Components, state and the browser
- **L18403**: 13. Pages, navigation, the head, and files
- **L18868**: 14. Markup, built-in components, bindings and styling
- **L19080**: 15. The platform: new builds, offline, workers, web push and installing
- **L19610**: 16. Observability: logs, metrics, traces and browser logs
- **L19742**: 17. Configuration, setting by setting
- **L20042**: 18. Hosts, browsers, downloads and the wire
- **L20434**: 19. Tests
- **L20610**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21061**: The names table

## L22643: The graph
- **L22660**: Sections
- **L22698**: Related topics in other tabs
- **L22713**: 1. The idea on one page
- **L22933**: 2. Words
- **L23013**: 3. Inputs and keys
- **L23166**: 4. Pages: copies and the two answers
- **L23829**: 5. Copies over time: validity and freshness
- **L23986**: 6. Where code may run: places, client files and packages
- **L24148**: 7. Reaction speed: the one measure
- **L24226**: 8. Loading ahead
- **L24320**: 9. Trips
- **L24472**: 10. Privacy: nothing of one visitor reaches another
- **L24562**: 11. Failures: where they show
- **L24698**: 12. Streams, Stop and built-in components
- **L24794**: 13. Forms, passwords and drafts
- **L24911**: 14. Offline, the service worker, push, install and workers
- **L25042**: 15. Download size, browsers and dates
- **L25162**: 16. Errors: one rule
- **L25329**: 17. Lifecycles
- **L25471**: 18. Hover, laros inspect and the build report
- **L25631**: 19. Where the graph sits in the pipeline
- **L25655**: 20. Nodes and bodies
- **L25718**: 21. Links
- **L25754**: 22. Facts
- **L26059**: 23. What links become: the mechanism table
- **L26212**: 24. Server code: the schedule
- **L26310**: 25. Building it, and keeping it current
- **L26367**: 26. The items marked later

## L26561: Compiler
- **L26567**: Sections
- **L26592**: Related topics in other tabs
- **L26604**: 1. What this tab is
- **L26637**: 2. The pipeline
- **L26693**: 3. Five details
- **L26769**: 4. Error nodes
- **L26794**: 5. The graph, as a stage
- **L26815**: 6. What the compiler reads from outside
- **L26843**: 7. Lowering and the emitters: the two output forms
- **L27885**: 8. The language server
- **L27946**: 9. Incremental builds and the 50 ms target
- **L28720**: 10. The front end
- **L29691**: 11. Type checking
- **L30483**: 12. Diagnostics
- **L30968**: 13. The fact engine
- **L31965**: 14. Keys and the route graph
- **L32879**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33933**: 16. Styles and content
- **L34823**: 17. The server runtime: how a server builds and sends a page
- **L36170**: 18. The browser runtime, and the other modules
- **L37448**: 19. The tools built on the compiler
- **L38446**: 20. The parse-back check

## L39256: Runtime
- **L39274**: Sections
- **L39291**: Related topics in other tabs
- **L39307**: Tasks, lifetimes and modules
- **L39387**: Calls and the envelope
- **L39557**: The wire format
- **L39753**: Frames
- **L39919**: The browser runtime: attaching and updating
- **L40082**: Failures and retries
- **L40302**: Writes and idempotency
- **L40487**: The outbox
- **L40535**: Jobs
- **L40633**: Identity in the runtime
- **L40758**: The service worker and the device store
- **L40884**: The server process

## L40965: Security
- **L40971**: Sections
- **L40987**: Related topics in other tabs
- **L41000**: What it protects against
- **L41055**: Trust boundaries
- **L41109**: Providers
- **L41254**: Endpoints and authority
- **L41335**: Page gates
- **L41440**: Owners
- **L41527**: Sensitive data
- **L41613**: Requests from other sites
- **L41716**: Output and the Content Security Policy
- **L41814**: Outside services and webhooks
- **L41907**: What isn't covered yet

## L41961: Deployment
- **L41967**: Sections
- **L41981**: Related topics in other tabs
- **L41994**: What outlives a build
- **L42018**: Hosts and their places
- **L42091**: Place properties
- **L42136**: The manifest
- **L42340**: The compatibility window
- **L42568**: The update flow
- **L42575**: Stored data and time
- **L42594**: Build output
- **L42636**: The build report

## L42748: Technology we reuse
- **L42754**: What Laros builds
- **L42769**: Compiler and editor tools
- **L42799**: Build and server
- **L42815**: Browser runtime
- **L42833**: Data, jobs and storage
- **L42844**: Assets, content and translations
- **L42860**: Quality, testing and observability
- **L42873**: Browser features
- **L42892**: Standards
- **L42906**: Where each tool runs
- **L42928**: Hosts
- **L42934**: Rules for reused tools

## L43009: Roadmap and open questions
- **L43013**: Sections
- **L43024**: What ships when
- **L43120**: Known gaps
- **L43189**: Awaiting confirmation
- **L43209**: Open questions, in blocking order
- **L43231**: Known risks
- **L43304**: Settle while building
