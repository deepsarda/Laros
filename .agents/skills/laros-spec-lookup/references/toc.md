# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43246 lines). Use exact line numbers with `read_file`.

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
- **L9012**: Declarations
- **L9705**: Expressions
- **L10316**: Statements
- **L10681**: Patterns
- **L10893**: Errors
- **L11086**: Markup
- **L11725**: Styles
- **L11950**: Effects and contexts
- **L12392**: Modules
- **L12887**: Attributes

## L13034: API reference
- **L13042**: Sections
- **L13072**: Related topics in other tabs
- **L13084**: How to read an entry
- **L13107**: The rules every API follows
- **L13137**: One name for one concept
- **L13171**: The example app
- **L13297**: 1. Values: the built-in types and their members
- **L13899**: 2. Failures: results, errors, statuses and deadlines
- **L14171**: 3. The common modules
- **L14477**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14740**: 5. Server functions, endpoints and raw routes
- **L15376**: 6. Sign-in, providers and cookies
- **L16346**: 7. Other services: `http` and npm packages
- **L16863**: 8. Data: the database, tags and freshness
- **L16928**: 9. Live values: reads, streams and their states
- **L17014**: 10. Actions, saves and streams
- **L17691**: 11. Forms, drafts and uploads
- **L18098**: 12. Components, state and the browser
- **L18329**: 13. Pages, navigation, the head, and files
- **L18794**: 14. Markup, built-in components, bindings and styling
- **L19006**: 15. The platform: new builds, offline, workers, web push and installing
- **L19536**: 16. Observability: logs, metrics, traces and browser logs
- **L19668**: 17. Configuration, setting by setting
- **L19968**: 18. Hosts, browsers, downloads and the wire
- **L20360**: 19. Tests
- **L20536**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20987**: The names table

## L22569: The graph
- **L22586**: Sections
- **L22624**: Related topics in other tabs
- **L22639**: 1. The idea on one page
- **L22859**: 2. Words
- **L22939**: 3. Inputs and keys
- **L23092**: 4. Pages: copies and the two answers
- **L23755**: 5. Copies over time: validity and freshness
- **L23912**: 6. Where code may run: places, client files and packages
- **L24074**: 7. Reaction speed: the one measure
- **L24152**: 8. Loading ahead
- **L24246**: 9. Trips
- **L24398**: 10. Privacy: nothing of one visitor reaches another
- **L24488**: 11. Failures: where they show
- **L24624**: 12. Streams, Stop and built-in components
- **L24720**: 13. Forms, passwords and drafts
- **L24837**: 14. Offline, the service worker, push, install and workers
- **L24968**: 15. Download size, browsers and dates
- **L25088**: 16. Errors: one rule
- **L25255**: 17. Lifecycles
- **L25397**: 18. Hover, laros inspect and the build report
- **L25557**: 19. Where the graph sits in the pipeline
- **L25581**: 20. Nodes and bodies
- **L25644**: 21. Links
- **L25680**: 22. Facts
- **L25985**: 23. What links become: the mechanism table
- **L26138**: 24. Server code: the schedule
- **L26236**: 25. Building it, and keeping it current
- **L26293**: 26. The items marked later

## L26487: Compiler
- **L26493**: Sections
- **L26518**: Related topics in other tabs
- **L26530**: 1. What this tab is
- **L26563**: 2. The pipeline
- **L26619**: 3. Five details
- **L26695**: 4. Error nodes
- **L26720**: 5. The graph, as a stage
- **L26741**: 6. What the compiler reads from outside
- **L26769**: 7. Lowering and the emitters: the two output forms
- **L27811**: 8. The language server
- **L27872**: 9. Incremental builds and the 50 ms target
- **L28646**: 10. The front end
- **L29616**: 11. Type checking
- **L30408**: 12. Diagnostics
- **L30893**: 13. The fact engine
- **L31890**: 14. Keys and the route graph
- **L32804**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33858**: 16. Styles and content
- **L34748**: 17. The server runtime: how a server builds and sends a page
- **L36095**: 18. The browser runtime, and the other modules
- **L37373**: 19. The tools built on the compiler
- **L38371**: 20. The parse-back check

## L39181: Runtime
- **L39199**: Sections
- **L39216**: Related topics in other tabs
- **L39232**: Tasks, lifetimes and modules
- **L39312**: Calls and the envelope
- **L39482**: The wire format
- **L39678**: Frames
- **L39844**: The browser runtime: attaching and updating
- **L40007**: Failures and retries
- **L40227**: Writes and idempotency
- **L40412**: The outbox
- **L40460**: Jobs
- **L40558**: Identity in the runtime
- **L40683**: The service worker and the device store
- **L40809**: The server process

## L40890: Security
- **L40896**: Sections
- **L40912**: Related topics in other tabs
- **L40925**: What it protects against
- **L40980**: Trust boundaries
- **L41034**: Providers
- **L41179**: Endpoints and authority
- **L41260**: Page gates
- **L41365**: Owners
- **L41452**: Sensitive data
- **L41538**: Requests from other sites
- **L41641**: Output and the Content Security Policy
- **L41739**: Outside services and webhooks
- **L41832**: What isn't covered yet

## L41886: Deployment
- **L41892**: Sections
- **L41906**: Related topics in other tabs
- **L41919**: What outlives a build
- **L41943**: Hosts and their places
- **L42016**: Place properties
- **L42061**: The manifest
- **L42265**: The compatibility window
- **L42493**: The update flow
- **L42500**: Stored data and time
- **L42519**: Build output
- **L42561**: The build report

## L42673: Technology we reuse
- **L42679**: What Laros builds
- **L42694**: Compiler and editor tools
- **L42724**: Build and server
- **L42740**: Browser runtime
- **L42758**: Data, jobs and storage
- **L42769**: Assets, content and translations
- **L42785**: Quality, testing and observability
- **L42798**: Browser features
- **L42817**: Standards
- **L42831**: Where each tool runs
- **L42853**: Hosts
- **L42859**: Rules for reused tools

## L42934: Roadmap and open questions
- **L42938**: Sections
- **L42949**: What ships when
- **L43045**: Known gaps
- **L43114**: Awaiting confirmation
- **L43134**: Open questions, in blocking order
- **L43156**: Known risks
- **L43229**: Settle while building
