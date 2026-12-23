# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42995 lines). Use exact line numbers with `read_file`.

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
- **L7809**: Types
- **L8937**: Declarations
- **L9602**: Expressions
- **L10212**: Statements
- **L10571**: Patterns
- **L10782**: Errors
- **L10975**: Markup
- **L11581**: Styles
- **L11806**: Effects and contexts
- **L12248**: Modules
- **L12686**: Attributes

## L12833: API reference
- **L12841**: Sections
- **L12871**: Related topics in other tabs
- **L12883**: How to read an entry
- **L12906**: The rules every API follows
- **L12936**: One name for one concept
- **L12970**: The example app
- **L13096**: 1. Values: the built-in types and their members
- **L13698**: 2. Failures: results, errors, statuses and deadlines
- **L13970**: 3. The common modules
- **L14251**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14514**: 5. Server functions, endpoints and raw routes
- **L15148**: 6. Sign-in, providers and cookies
- **L16118**: 7. Other services: `http` and npm packages
- **L16635**: 8. Data: the database, tags and freshness
- **L16700**: 9. Live values: reads, streams and their states
- **L16786**: 10. Actions, saves and streams
- **L17463**: 11. Forms, drafts and uploads
- **L17870**: 12. Components, state and the browser
- **L18101**: 13. Pages, navigation, the head, and files
- **L18566**: 14. Markup, built-in components, bindings and styling
- **L18778**: 15. The platform: new builds, offline, workers, web push and installing
- **L19308**: 16. Observability: logs, metrics, traces and browser logs
- **L19440**: 17. Configuration, setting by setting
- **L19740**: 18. Hosts, browsers, downloads and the wire
- **L20132**: 19. Tests
- **L20308**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20756**: The names table

## L22338: The graph
- **L22355**: Sections
- **L22393**: Related topics in other tabs
- **L22408**: 1. The idea on one page
- **L22628**: 2. Words
- **L22708**: 3. Inputs and keys
- **L22861**: 4. Pages: copies and the two answers
- **L23524**: 5. Copies over time: validity and freshness
- **L23681**: 6. Where code may run: places, client files and packages
- **L23843**: 7. Reaction speed: the one measure
- **L23921**: 8. Loading ahead
- **L24015**: 9. Trips
- **L24167**: 10. Privacy: nothing of one visitor reaches another
- **L24257**: 11. Failures: where they show
- **L24393**: 12. Streams, Stop and built-in components
- **L24489**: 13. Forms, passwords and drafts
- **L24606**: 14. Offline, the service worker, push, install and workers
- **L24737**: 15. Download size, browsers and dates
- **L24857**: 16. Errors: one rule
- **L25024**: 17. Lifecycles
- **L25166**: 18. Hover, laros inspect and the build report
- **L25326**: 19. Where the graph sits in the pipeline
- **L25350**: 20. Nodes and bodies
- **L25413**: 21. Links
- **L25449**: 22. Facts
- **L25754**: 23. What links become: the mechanism table
- **L25907**: 24. Server code: the schedule
- **L26005**: 25. Building it, and keeping it current
- **L26062**: 26. The items marked later

## L26256: Compiler
- **L26262**: Sections
- **L26287**: Related topics in other tabs
- **L26299**: 1. What this tab is
- **L26332**: 2. The pipeline
- **L26388**: 3. Five details
- **L26464**: 4. Error nodes
- **L26489**: 5. The graph, as a stage
- **L26510**: 6. What the compiler reads from outside
- **L26538**: 7. Lowering and the emitters: the two output forms
- **L27580**: 8. The language server
- **L27641**: 9. Incremental builds and the 50 ms target
- **L28415**: 10. The front end
- **L29373**: 11. Type checking
- **L30164**: 12. Diagnostics
- **L30642**: 13. The fact engine
- **L31639**: 14. Keys and the route graph
- **L32553**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33607**: 16. Styles and content
- **L34497**: 17. The server runtime: how a server builds and sends a page
- **L35844**: 18. The browser runtime, and the other modules
- **L37122**: 19. The tools built on the compiler
- **L38120**: 20. The parse-back check

## L38930: Runtime
- **L38948**: Sections
- **L38965**: Related topics in other tabs
- **L38981**: Tasks, lifetimes and modules
- **L39061**: Calls and the envelope
- **L39231**: The wire format
- **L39427**: Frames
- **L39593**: The browser runtime: attaching and updating
- **L39756**: Failures and retries
- **L39976**: Writes and idempotency
- **L40161**: The outbox
- **L40209**: Jobs
- **L40307**: Identity in the runtime
- **L40432**: The service worker and the device store
- **L40558**: The server process

## L40639: Security
- **L40645**: Sections
- **L40661**: Related topics in other tabs
- **L40674**: What it protects against
- **L40729**: Trust boundaries
- **L40783**: Providers
- **L40928**: Endpoints and authority
- **L41009**: Page gates
- **L41114**: Owners
- **L41201**: Sensitive data
- **L41287**: Requests from other sites
- **L41390**: Output and the Content Security Policy
- **L41488**: Outside services and webhooks
- **L41581**: What isn't covered yet

## L41635: Deployment
- **L41641**: Sections
- **L41655**: Related topics in other tabs
- **L41668**: What outlives a build
- **L41692**: Hosts and their places
- **L41765**: Place properties
- **L41810**: The manifest
- **L42014**: The compatibility window
- **L42242**: The update flow
- **L42249**: Stored data and time
- **L42268**: Build output
- **L42310**: The build report

## L42422: Technology we reuse
- **L42428**: What Laros builds
- **L42443**: Compiler and editor tools
- **L42473**: Build and server
- **L42489**: Browser runtime
- **L42507**: Data, jobs and storage
- **L42518**: Assets, content and translations
- **L42534**: Quality, testing and observability
- **L42547**: Browser features
- **L42566**: Standards
- **L42580**: Where each tool runs
- **L42602**: Hosts
- **L42608**: Rules for reused tools

## L42683: Roadmap and open questions
- **L42687**: Sections
- **L42698**: What ships when
- **L42794**: Known gaps
- **L42863**: Awaiting confirmation
- **L42883**: Open questions, in blocking order
- **L42905**: Known risks
- **L42978**: Settle while building
