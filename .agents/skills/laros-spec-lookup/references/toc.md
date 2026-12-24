# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43044 lines). Use exact line numbers with `read_file`.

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
- **L7824**: Types
- **L8952**: Declarations
- **L9619**: Expressions
- **L10229**: Statements
- **L10595**: Patterns
- **L10806**: Errors
- **L10999**: Markup
- **L11605**: Styles
- **L11830**: Effects and contexts
- **L12272**: Modules
- **L12711**: Attributes

## L12858: API reference
- **L12866**: Sections
- **L12896**: Related topics in other tabs
- **L12908**: How to read an entry
- **L12931**: The rules every API follows
- **L12961**: One name for one concept
- **L12995**: The example app
- **L13121**: 1. Values: the built-in types and their members
- **L13723**: 2. Failures: results, errors, statuses and deadlines
- **L13995**: 3. The common modules
- **L14295**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14558**: 5. Server functions, endpoints and raw routes
- **L15192**: 6. Sign-in, providers and cookies
- **L16162**: 7. Other services: `http` and npm packages
- **L16679**: 8. Data: the database, tags and freshness
- **L16744**: 9. Live values: reads, streams and their states
- **L16830**: 10. Actions, saves and streams
- **L17507**: 11. Forms, drafts and uploads
- **L17914**: 12. Components, state and the browser
- **L18145**: 13. Pages, navigation, the head, and files
- **L18610**: 14. Markup, built-in components, bindings and styling
- **L18822**: 15. The platform: new builds, offline, workers, web push and installing
- **L19352**: 16. Observability: logs, metrics, traces and browser logs
- **L19484**: 17. Configuration, setting by setting
- **L19784**: 18. Hosts, browsers, downloads and the wire
- **L20176**: 19. Tests
- **L20352**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20800**: The names table

## L22382: The graph
- **L22399**: Sections
- **L22437**: Related topics in other tabs
- **L22452**: 1. The idea on one page
- **L22672**: 2. Words
- **L22752**: 3. Inputs and keys
- **L22905**: 4. Pages: copies and the two answers
- **L23568**: 5. Copies over time: validity and freshness
- **L23725**: 6. Where code may run: places, client files and packages
- **L23887**: 7. Reaction speed: the one measure
- **L23965**: 8. Loading ahead
- **L24059**: 9. Trips
- **L24211**: 10. Privacy: nothing of one visitor reaches another
- **L24301**: 11. Failures: where they show
- **L24437**: 12. Streams, Stop and built-in components
- **L24533**: 13. Forms, passwords and drafts
- **L24650**: 14. Offline, the service worker, push, install and workers
- **L24781**: 15. Download size, browsers and dates
- **L24901**: 16. Errors: one rule
- **L25068**: 17. Lifecycles
- **L25210**: 18. Hover, laros inspect and the build report
- **L25370**: 19. Where the graph sits in the pipeline
- **L25394**: 20. Nodes and bodies
- **L25457**: 21. Links
- **L25493**: 22. Facts
- **L25798**: 23. What links become: the mechanism table
- **L25951**: 24. Server code: the schedule
- **L26049**: 25. Building it, and keeping it current
- **L26106**: 26. The items marked later

## L26300: Compiler
- **L26306**: Sections
- **L26331**: Related topics in other tabs
- **L26343**: 1. What this tab is
- **L26376**: 2. The pipeline
- **L26432**: 3. Five details
- **L26508**: 4. Error nodes
- **L26533**: 5. The graph, as a stage
- **L26554**: 6. What the compiler reads from outside
- **L26582**: 7. Lowering and the emitters: the two output forms
- **L27624**: 8. The language server
- **L27685**: 9. Incremental builds and the 50 ms target
- **L28459**: 10. The front end
- **L29421**: 11. Type checking
- **L30213**: 12. Diagnostics
- **L30691**: 13. The fact engine
- **L31688**: 14. Keys and the route graph
- **L32602**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33656**: 16. Styles and content
- **L34546**: 17. The server runtime: how a server builds and sends a page
- **L35893**: 18. The browser runtime, and the other modules
- **L37171**: 19. The tools built on the compiler
- **L38169**: 20. The parse-back check

## L38979: Runtime
- **L38997**: Sections
- **L39014**: Related topics in other tabs
- **L39030**: Tasks, lifetimes and modules
- **L39110**: Calls and the envelope
- **L39280**: The wire format
- **L39476**: Frames
- **L39642**: The browser runtime: attaching and updating
- **L39805**: Failures and retries
- **L40025**: Writes and idempotency
- **L40210**: The outbox
- **L40258**: Jobs
- **L40356**: Identity in the runtime
- **L40481**: The service worker and the device store
- **L40607**: The server process

## L40688: Security
- **L40694**: Sections
- **L40710**: Related topics in other tabs
- **L40723**: What it protects against
- **L40778**: Trust boundaries
- **L40832**: Providers
- **L40977**: Endpoints and authority
- **L41058**: Page gates
- **L41163**: Owners
- **L41250**: Sensitive data
- **L41336**: Requests from other sites
- **L41439**: Output and the Content Security Policy
- **L41537**: Outside services and webhooks
- **L41630**: What isn't covered yet

## L41684: Deployment
- **L41690**: Sections
- **L41704**: Related topics in other tabs
- **L41717**: What outlives a build
- **L41741**: Hosts and their places
- **L41814**: Place properties
- **L41859**: The manifest
- **L42063**: The compatibility window
- **L42291**: The update flow
- **L42298**: Stored data and time
- **L42317**: Build output
- **L42359**: The build report

## L42471: Technology we reuse
- **L42477**: What Laros builds
- **L42492**: Compiler and editor tools
- **L42522**: Build and server
- **L42538**: Browser runtime
- **L42556**: Data, jobs and storage
- **L42567**: Assets, content and translations
- **L42583**: Quality, testing and observability
- **L42596**: Browser features
- **L42615**: Standards
- **L42629**: Where each tool runs
- **L42651**: Hosts
- **L42657**: Rules for reused tools

## L42732: Roadmap and open questions
- **L42736**: Sections
- **L42747**: What ships when
- **L42843**: Known gaps
- **L42912**: Awaiting confirmation
- **L42932**: Open questions, in blocking order
- **L42954**: Known risks
- **L43027**: Settle while building
