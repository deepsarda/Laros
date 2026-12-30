# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43631 lines). Use exact line numbers with `read_file`.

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
- **L1554**: Pages
- **L2640**: Data
- **L5508**: Delivery
- **L6018**: More features
- **L6611**: Shipping

## L7167: Language specification
- **L7175**: Sections
- **L7193**: Related topics in other tabs
- **L7208**: How to read this specification
- **L7304**: Lexical structure
- **L7975**: Types
- **L9115**: Declarations
- **L9838**: Expressions
- **L10466**: Statements
- **L10835**: Patterns
- **L11057**: Errors
- **L11251**: Markup
- **L11927**: Styles
- **L12152**: Effects and contexts
- **L12596**: Modules
- **L13093**: Attributes

## L13240: API reference
- **L13248**: Sections
- **L13278**: Related topics in other tabs
- **L13290**: How to read an entry
- **L13313**: The rules every API follows
- **L13343**: One name for one concept
- **L13377**: The example app
- **L13503**: 1. Values: the built-in types and their members
- **L14124**: 2. Failures: results, errors, statuses and deadlines
- **L14396**: 3. The common modules
- **L14706**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14972**: 5. Server functions, endpoints and raw routes
- **L15611**: 6. Sign-in, providers and cookies
- **L16581**: 7. Other services: `http` and npm packages
- **L17127**: 8. Data: the database, tags and freshness
- **L17192**: 9. Live values: reads, streams and their states
- **L17278**: 10. Actions, saves and streams
- **L17986**: 11. Forms, drafts and uploads
- **L18394**: 12. Components, state and the browser
- **L18625**: 13. Pages, navigation, the head, and files
- **L19101**: 14. Markup, built-in components, bindings and styling
- **L19315**: 15. The platform: new builds, offline, workers, web push and installing
- **L19855**: 16. Observability: logs, metrics, traces and browser logs
- **L19987**: 17. Configuration, setting by setting
- **L20305**: 18. Hosts, browsers, downloads and the wire
- **L20697**: 19. Tests
- **L20886**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21351**: The names table

## L22957: The graph
- **L22974**: Sections
- **L23012**: Related topics in other tabs
- **L23027**: 1. The idea on one page
- **L23247**: 2. Words
- **L23327**: 3. Inputs and keys
- **L23480**: 4. Pages: copies and the two answers
- **L24143**: 5. Copies over time: validity and freshness
- **L24300**: 6. Where code may run: places, client files and packages
- **L24462**: 7. Reaction speed: the one measure
- **L24540**: 8. Loading ahead
- **L24634**: 9. Trips
- **L24786**: 10. Privacy: nothing of one visitor reaches another
- **L24876**: 11. Failures: where they show
- **L25012**: 12. Streams, Stop and built-in components
- **L25108**: 13. Forms, passwords and drafts
- **L25225**: 14. Offline, the service worker, push, install and workers
- **L25356**: 15. Download size, browsers and dates
- **L25476**: 16. Errors: one rule
- **L25643**: 17. Lifecycles
- **L25785**: 18. Hover, laros inspect and the build report
- **L25945**: 19. Where the graph sits in the pipeline
- **L25969**: 20. Nodes and bodies
- **L26032**: 21. Links
- **L26068**: 22. Facts
- **L26373**: 23. What links become: the mechanism table
- **L26526**: 24. Server code: the schedule
- **L26624**: 25. Building it, and keeping it current
- **L26681**: 26. The items marked later

## L26875: Compiler
- **L26881**: Sections
- **L26906**: Related topics in other tabs
- **L26918**: 1. What this tab is
- **L26951**: 2. The pipeline
- **L27007**: 3. Five details
- **L27084**: 4. Error nodes
- **L27109**: 5. The graph, as a stage
- **L27130**: 6. What the compiler reads from outside
- **L27160**: 7. Lowering and the emitters: the two output forms
- **L28202**: 8. The language server
- **L28263**: 9. Incremental builds and the 50 ms target
- **L29039**: 10. The front end
- **L30021**: 11. Type checking
- **L30819**: 12. Diagnostics
- **L31322**: 13. The fact engine
- **L32319**: 14. Keys and the route graph
- **L33233**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34287**: 16. Styles and content
- **L35177**: 17. The server runtime: how a server builds and sends a page
- **L36524**: 18. The browser runtime, and the other modules
- **L37803**: 19. The tools built on the compiler
- **L38801**: 20. The parse-back check

## L39568: Runtime
- **L39586**: Sections
- **L39603**: Related topics in other tabs
- **L39619**: Tasks, lifetimes and modules
- **L39699**: Calls and the envelope
- **L39869**: The wire format
- **L40065**: Frames
- **L40231**: The browser runtime: attaching and updating
- **L40394**: Failures and retries
- **L40614**: Writes and idempotency
- **L40799**: The outbox
- **L40847**: Jobs
- **L40945**: Identity in the runtime
- **L41070**: The service worker and the device store
- **L41196**: The server process

## L41277: Security
- **L41283**: Sections
- **L41299**: Related topics in other tabs
- **L41312**: What it protects against
- **L41367**: Trust boundaries
- **L41421**: Providers
- **L41566**: Endpoints and authority
- **L41647**: Page gates
- **L41752**: Owners
- **L41839**: Sensitive data
- **L41925**: Requests from other sites
- **L42028**: Output and the Content Security Policy
- **L42126**: Outside services and webhooks
- **L42219**: What isn't covered yet

## L42273: Deployment
- **L42279**: Sections
- **L42293**: Related topics in other tabs
- **L42306**: What outlives a build
- **L42330**: Hosts and their places
- **L42403**: Place properties
- **L42448**: The manifest
- **L42652**: The compatibility window
- **L42880**: The update flow
- **L42887**: Stored data and time
- **L42906**: Build output
- **L42948**: The build report

## L43060: Technology we reuse
- **L43066**: What Laros builds
- **L43081**: Compiler and editor tools
- **L43110**: Build and server
- **L43126**: Browser runtime
- **L43144**: Data, jobs and storage
- **L43155**: Assets, content and translations
- **L43171**: Quality, testing and observability
- **L43184**: Browser features
- **L43203**: Standards
- **L43217**: Where each tool runs
- **L43239**: Hosts
- **L43245**: Rules for reused tools

## L43319: Roadmap and open questions
- **L43323**: Sections
- **L43334**: What ships when
- **L43430**: Known gaps
- **L43499**: Awaiting confirmation
- **L43519**: Open questions, in blocking order
- **L43541**: Known risks
- **L43614**: Settle while building
