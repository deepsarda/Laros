# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42946 lines). Use exact line numbers with `read_file`.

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
- **L7807**: Types
- **L8935**: Declarations
- **L9575**: Expressions
- **L10185**: Statements
- **L10544**: Patterns
- **L10755**: Errors
- **L10948**: Markup
- **L11554**: Styles
- **L11779**: Effects and contexts
- **L12221**: Modules
- **L12658**: Attributes

## L12805: API reference
- **L12813**: Sections
- **L12843**: Related topics in other tabs
- **L12855**: How to read an entry
- **L12878**: The rules every API follows
- **L12908**: One name for one concept
- **L12942**: The example app
- **L13068**: 1. Values: the built-in types and their members
- **L13670**: 2. Failures: results, errors, statuses and deadlines
- **L13942**: 3. The common modules
- **L14204**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14467**: 5. Server functions, endpoints and raw routes
- **L15101**: 6. Sign-in, providers and cookies
- **L16071**: 7. Other services: `http` and npm packages
- **L16588**: 8. Data: the database, tags and freshness
- **L16653**: 9. Live values: reads, streams and their states
- **L16739**: 10. Actions, saves and streams
- **L17416**: 11. Forms, drafts and uploads
- **L17823**: 12. Components, state and the browser
- **L18054**: 13. Pages, navigation, the head, and files
- **L18519**: 14. Markup, built-in components, bindings and styling
- **L18731**: 15. The platform: new builds, offline, workers, web push and installing
- **L19261**: 16. Observability: logs, metrics, traces and browser logs
- **L19393**: 17. Configuration, setting by setting
- **L19693**: 18. Hosts, browsers, downloads and the wire
- **L20085**: 19. Tests
- **L20261**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20709**: The names table

## L22291: The graph
- **L22308**: Sections
- **L22346**: Related topics in other tabs
- **L22361**: 1. The idea on one page
- **L22581**: 2. Words
- **L22661**: 3. Inputs and keys
- **L22814**: 4. Pages: copies and the two answers
- **L23477**: 5. Copies over time: validity and freshness
- **L23634**: 6. Where code may run: places, client files and packages
- **L23796**: 7. Reaction speed: the one measure
- **L23874**: 8. Loading ahead
- **L23968**: 9. Trips
- **L24120**: 10. Privacy: nothing of one visitor reaches another
- **L24210**: 11. Failures: where they show
- **L24346**: 12. Streams, Stop and built-in components
- **L24442**: 13. Forms, passwords and drafts
- **L24559**: 14. Offline, the service worker, push, install and workers
- **L24690**: 15. Download size, browsers and dates
- **L24810**: 16. Errors: one rule
- **L24977**: 17. Lifecycles
- **L25119**: 18. Hover, laros inspect and the build report
- **L25279**: 19. Where the graph sits in the pipeline
- **L25303**: 20. Nodes and bodies
- **L25366**: 21. Links
- **L25402**: 22. Facts
- **L25707**: 23. What links become: the mechanism table
- **L25860**: 24. Server code: the schedule
- **L25958**: 25. Building it, and keeping it current
- **L26015**: 26. The items marked later

## L26209: Compiler
- **L26215**: Sections
- **L26240**: Related topics in other tabs
- **L26252**: 1. What this tab is
- **L26285**: 2. The pipeline
- **L26341**: 3. Five details
- **L26417**: 4. Error nodes
- **L26442**: 5. The graph, as a stage
- **L26463**: 6. What the compiler reads from outside
- **L26491**: 7. Lowering and the emitters: the two output forms
- **L27533**: 8. The language server
- **L27594**: 9. Incremental builds and the 50 ms target
- **L28368**: 10. The front end
- **L29326**: 11. Type checking
- **L30117**: 12. Diagnostics
- **L30593**: 13. The fact engine
- **L31590**: 14. Keys and the route graph
- **L32504**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33558**: 16. Styles and content
- **L34448**: 17. The server runtime: how a server builds and sends a page
- **L35795**: 18. The browser runtime, and the other modules
- **L37073**: 19. The tools built on the compiler
- **L38071**: 20. The parse-back check

## L38881: Runtime
- **L38899**: Sections
- **L38916**: Related topics in other tabs
- **L38932**: Tasks, lifetimes and modules
- **L39012**: Calls and the envelope
- **L39182**: The wire format
- **L39378**: Frames
- **L39544**: The browser runtime: attaching and updating
- **L39707**: Failures and retries
- **L39927**: Writes and idempotency
- **L40112**: The outbox
- **L40160**: Jobs
- **L40258**: Identity in the runtime
- **L40383**: The service worker and the device store
- **L40509**: The server process

## L40590: Security
- **L40596**: Sections
- **L40612**: Related topics in other tabs
- **L40625**: What it protects against
- **L40680**: Trust boundaries
- **L40734**: Providers
- **L40879**: Endpoints and authority
- **L40960**: Page gates
- **L41065**: Owners
- **L41152**: Sensitive data
- **L41238**: Requests from other sites
- **L41341**: Output and the Content Security Policy
- **L41439**: Outside services and webhooks
- **L41532**: What isn't covered yet

## L41586: Deployment
- **L41592**: Sections
- **L41606**: Related topics in other tabs
- **L41619**: What outlives a build
- **L41643**: Hosts and their places
- **L41716**: Place properties
- **L41761**: The manifest
- **L41965**: The compatibility window
- **L42193**: The update flow
- **L42200**: Stored data and time
- **L42219**: Build output
- **L42261**: The build report

## L42373: Technology we reuse
- **L42379**: What Laros builds
- **L42394**: Compiler and editor tools
- **L42424**: Build and server
- **L42440**: Browser runtime
- **L42458**: Data, jobs and storage
- **L42469**: Assets, content and translations
- **L42485**: Quality, testing and observability
- **L42498**: Browser features
- **L42517**: Standards
- **L42531**: Where each tool runs
- **L42553**: Hosts
- **L42559**: Rules for reused tools

## L42634: Roadmap and open questions
- **L42638**: Sections
- **L42649**: What ships when
- **L42745**: Known gaps
- **L42814**: Awaiting confirmation
- **L42834**: Open questions, in blocking order
- **L42856**: Known risks
- **L42929**: Settle while building
