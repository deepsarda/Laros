# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43322 lines). Use exact line numbers with `read_file`.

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
- **L9779**: Expressions
- **L10389**: Statements
- **L10754**: Patterns
- **L10966**: Errors
- **L11159**: Markup
- **L11798**: Styles
- **L12023**: Effects and contexts
- **L12465**: Modules
- **L12960**: Attributes

## L13107: API reference
- **L13115**: Sections
- **L13145**: Related topics in other tabs
- **L13157**: How to read an entry
- **L13180**: The rules every API follows
- **L13210**: One name for one concept
- **L13244**: The example app
- **L13370**: 1. Values: the built-in types and their members
- **L13972**: 2. Failures: results, errors, statuses and deadlines
- **L14244**: 3. The common modules
- **L14552**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14815**: 5. Server functions, endpoints and raw routes
- **L15451**: 6. Sign-in, providers and cookies
- **L16421**: 7. Other services: `http` and npm packages
- **L16938**: 8. Data: the database, tags and freshness
- **L17003**: 9. Live values: reads, streams and their states
- **L17089**: 10. Actions, saves and streams
- **L17766**: 11. Forms, drafts and uploads
- **L18173**: 12. Components, state and the browser
- **L18404**: 13. Pages, navigation, the head, and files
- **L18869**: 14. Markup, built-in components, bindings and styling
- **L19081**: 15. The platform: new builds, offline, workers, web push and installing
- **L19611**: 16. Observability: logs, metrics, traces and browser logs
- **L19743**: 17. Configuration, setting by setting
- **L20043**: 18. Hosts, browsers, downloads and the wire
- **L20435**: 19. Tests
- **L20611**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21062**: The names table

## L22644: The graph
- **L22661**: Sections
- **L22699**: Related topics in other tabs
- **L22714**: 1. The idea on one page
- **L22934**: 2. Words
- **L23014**: 3. Inputs and keys
- **L23167**: 4. Pages: copies and the two answers
- **L23830**: 5. Copies over time: validity and freshness
- **L23987**: 6. Where code may run: places, client files and packages
- **L24149**: 7. Reaction speed: the one measure
- **L24227**: 8. Loading ahead
- **L24321**: 9. Trips
- **L24473**: 10. Privacy: nothing of one visitor reaches another
- **L24563**: 11. Failures: where they show
- **L24699**: 12. Streams, Stop and built-in components
- **L24795**: 13. Forms, passwords and drafts
- **L24912**: 14. Offline, the service worker, push, install and workers
- **L25043**: 15. Download size, browsers and dates
- **L25163**: 16. Errors: one rule
- **L25330**: 17. Lifecycles
- **L25472**: 18. Hover, laros inspect and the build report
- **L25632**: 19. Where the graph sits in the pipeline
- **L25656**: 20. Nodes and bodies
- **L25719**: 21. Links
- **L25755**: 22. Facts
- **L26060**: 23. What links become: the mechanism table
- **L26213**: 24. Server code: the schedule
- **L26311**: 25. Building it, and keeping it current
- **L26368**: 26. The items marked later

## L26562: Compiler
- **L26568**: Sections
- **L26593**: Related topics in other tabs
- **L26605**: 1. What this tab is
- **L26638**: 2. The pipeline
- **L26694**: 3. Five details
- **L26770**: 4. Error nodes
- **L26795**: 5. The graph, as a stage
- **L26816**: 6. What the compiler reads from outside
- **L26844**: 7. Lowering and the emitters: the two output forms
- **L27886**: 8. The language server
- **L27947**: 9. Incremental builds and the 50 ms target
- **L28721**: 10. The front end
- **L29692**: 11. Type checking
- **L30484**: 12. Diagnostics
- **L30969**: 13. The fact engine
- **L31966**: 14. Keys and the route graph
- **L32880**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33934**: 16. Styles and content
- **L34824**: 17. The server runtime: how a server builds and sends a page
- **L36171**: 18. The browser runtime, and the other modules
- **L37449**: 19. The tools built on the compiler
- **L38447**: 20. The parse-back check

## L39257: Runtime
- **L39275**: Sections
- **L39292**: Related topics in other tabs
- **L39308**: Tasks, lifetimes and modules
- **L39388**: Calls and the envelope
- **L39558**: The wire format
- **L39754**: Frames
- **L39920**: The browser runtime: attaching and updating
- **L40083**: Failures and retries
- **L40303**: Writes and idempotency
- **L40488**: The outbox
- **L40536**: Jobs
- **L40634**: Identity in the runtime
- **L40759**: The service worker and the device store
- **L40885**: The server process

## L40966: Security
- **L40972**: Sections
- **L40988**: Related topics in other tabs
- **L41001**: What it protects against
- **L41056**: Trust boundaries
- **L41110**: Providers
- **L41255**: Endpoints and authority
- **L41336**: Page gates
- **L41441**: Owners
- **L41528**: Sensitive data
- **L41614**: Requests from other sites
- **L41717**: Output and the Content Security Policy
- **L41815**: Outside services and webhooks
- **L41908**: What isn't covered yet

## L41962: Deployment
- **L41968**: Sections
- **L41982**: Related topics in other tabs
- **L41995**: What outlives a build
- **L42019**: Hosts and their places
- **L42092**: Place properties
- **L42137**: The manifest
- **L42341**: The compatibility window
- **L42569**: The update flow
- **L42576**: Stored data and time
- **L42595**: Build output
- **L42637**: The build report

## L42749: Technology we reuse
- **L42755**: What Laros builds
- **L42770**: Compiler and editor tools
- **L42800**: Build and server
- **L42816**: Browser runtime
- **L42834**: Data, jobs and storage
- **L42845**: Assets, content and translations
- **L42861**: Quality, testing and observability
- **L42874**: Browser features
- **L42893**: Standards
- **L42907**: Where each tool runs
- **L42929**: Hosts
- **L42935**: Rules for reused tools

## L43010: Roadmap and open questions
- **L43014**: Sections
- **L43025**: What ships when
- **L43121**: Known gaps
- **L43190**: Awaiting confirmation
- **L43210**: Open questions, in blocking order
- **L43232**: Known risks
- **L43305**: Settle while building
