# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43248 lines). Use exact line numbers with `read_file`.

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
- **L14479**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14742**: 5. Server functions, endpoints and raw routes
- **L15378**: 6. Sign-in, providers and cookies
- **L16348**: 7. Other services: `http` and npm packages
- **L16865**: 8. Data: the database, tags and freshness
- **L16930**: 9. Live values: reads, streams and their states
- **L17016**: 10. Actions, saves and streams
- **L17693**: 11. Forms, drafts and uploads
- **L18100**: 12. Components, state and the browser
- **L18331**: 13. Pages, navigation, the head, and files
- **L18796**: 14. Markup, built-in components, bindings and styling
- **L19008**: 15. The platform: new builds, offline, workers, web push and installing
- **L19538**: 16. Observability: logs, metrics, traces and browser logs
- **L19670**: 17. Configuration, setting by setting
- **L19970**: 18. Hosts, browsers, downloads and the wire
- **L20362**: 19. Tests
- **L20538**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20989**: The names table

## L22571: The graph
- **L22588**: Sections
- **L22626**: Related topics in other tabs
- **L22641**: 1. The idea on one page
- **L22861**: 2. Words
- **L22941**: 3. Inputs and keys
- **L23094**: 4. Pages: copies and the two answers
- **L23757**: 5. Copies over time: validity and freshness
- **L23914**: 6. Where code may run: places, client files and packages
- **L24076**: 7. Reaction speed: the one measure
- **L24154**: 8. Loading ahead
- **L24248**: 9. Trips
- **L24400**: 10. Privacy: nothing of one visitor reaches another
- **L24490**: 11. Failures: where they show
- **L24626**: 12. Streams, Stop and built-in components
- **L24722**: 13. Forms, passwords and drafts
- **L24839**: 14. Offline, the service worker, push, install and workers
- **L24970**: 15. Download size, browsers and dates
- **L25090**: 16. Errors: one rule
- **L25257**: 17. Lifecycles
- **L25399**: 18. Hover, laros inspect and the build report
- **L25559**: 19. Where the graph sits in the pipeline
- **L25583**: 20. Nodes and bodies
- **L25646**: 21. Links
- **L25682**: 22. Facts
- **L25987**: 23. What links become: the mechanism table
- **L26140**: 24. Server code: the schedule
- **L26238**: 25. Building it, and keeping it current
- **L26295**: 26. The items marked later

## L26489: Compiler
- **L26495**: Sections
- **L26520**: Related topics in other tabs
- **L26532**: 1. What this tab is
- **L26565**: 2. The pipeline
- **L26621**: 3. Five details
- **L26697**: 4. Error nodes
- **L26722**: 5. The graph, as a stage
- **L26743**: 6. What the compiler reads from outside
- **L26771**: 7. Lowering and the emitters: the two output forms
- **L27813**: 8. The language server
- **L27874**: 9. Incremental builds and the 50 ms target
- **L28648**: 10. The front end
- **L29618**: 11. Type checking
- **L30410**: 12. Diagnostics
- **L30895**: 13. The fact engine
- **L31892**: 14. Keys and the route graph
- **L32806**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33860**: 16. Styles and content
- **L34750**: 17. The server runtime: how a server builds and sends a page
- **L36097**: 18. The browser runtime, and the other modules
- **L37375**: 19. The tools built on the compiler
- **L38373**: 20. The parse-back check

## L39183: Runtime
- **L39201**: Sections
- **L39218**: Related topics in other tabs
- **L39234**: Tasks, lifetimes and modules
- **L39314**: Calls and the envelope
- **L39484**: The wire format
- **L39680**: Frames
- **L39846**: The browser runtime: attaching and updating
- **L40009**: Failures and retries
- **L40229**: Writes and idempotency
- **L40414**: The outbox
- **L40462**: Jobs
- **L40560**: Identity in the runtime
- **L40685**: The service worker and the device store
- **L40811**: The server process

## L40892: Security
- **L40898**: Sections
- **L40914**: Related topics in other tabs
- **L40927**: What it protects against
- **L40982**: Trust boundaries
- **L41036**: Providers
- **L41181**: Endpoints and authority
- **L41262**: Page gates
- **L41367**: Owners
- **L41454**: Sensitive data
- **L41540**: Requests from other sites
- **L41643**: Output and the Content Security Policy
- **L41741**: Outside services and webhooks
- **L41834**: What isn't covered yet

## L41888: Deployment
- **L41894**: Sections
- **L41908**: Related topics in other tabs
- **L41921**: What outlives a build
- **L41945**: Hosts and their places
- **L42018**: Place properties
- **L42063**: The manifest
- **L42267**: The compatibility window
- **L42495**: The update flow
- **L42502**: Stored data and time
- **L42521**: Build output
- **L42563**: The build report

## L42675: Technology we reuse
- **L42681**: What Laros builds
- **L42696**: Compiler and editor tools
- **L42726**: Build and server
- **L42742**: Browser runtime
- **L42760**: Data, jobs and storage
- **L42771**: Assets, content and translations
- **L42787**: Quality, testing and observability
- **L42800**: Browser features
- **L42819**: Standards
- **L42833**: Where each tool runs
- **L42855**: Hosts
- **L42861**: Rules for reused tools

## L42936: Roadmap and open questions
- **L42940**: Sections
- **L42951**: What ships when
- **L43047**: Known gaps
- **L43116**: Awaiting confirmation
- **L43136**: Open questions, in blocking order
- **L43158**: Known risks
- **L43231**: Settle while building
