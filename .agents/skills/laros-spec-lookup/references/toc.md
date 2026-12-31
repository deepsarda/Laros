# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43694 lines). Use exact line numbers with `read_file`.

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
- **L1574**: Pages
- **L2660**: Data
- **L5528**: Delivery
- **L6038**: More features
- **L6631**: Shipping

## L7187: Language specification
- **L7195**: Sections
- **L7213**: Related topics in other tabs
- **L7228**: How to read this specification
- **L7324**: Lexical structure
- **L7996**: Types
- **L9155**: Declarations
- **L9880**: Expressions
- **L10523**: Statements
- **L10892**: Patterns
- **L11114**: Errors
- **L11308**: Markup
- **L11987**: Styles
- **L12212**: Effects and contexts
- **L12658**: Modules
- **L13126**: Attributes

## L13273: API reference
- **L13281**: Sections
- **L13311**: Related topics in other tabs
- **L13323**: How to read an entry
- **L13346**: The rules every API follows
- **L13376**: One name for one concept
- **L13410**: The example app
- **L13536**: 1. Values: the built-in types and their members
- **L14159**: 2. Failures: results, errors, statuses and deadlines
- **L14432**: 3. The common modules
- **L14742**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15011**: 5. Server functions, endpoints and raw routes
- **L15650**: 6. Sign-in, providers and cookies
- **L16620**: 7. Other services: `http` and npm packages
- **L17177**: 8. Data: the database, tags and freshness
- **L17244**: 9. Live values: reads, streams and their states
- **L17330**: 10. Actions, saves and streams
- **L18038**: 11. Forms, drafts and uploads
- **L18446**: 12. Components, state and the browser
- **L18677**: 13. Pages, navigation, the head, and files
- **L19153**: 14. Markup, built-in components, bindings and styling
- **L19367**: 15. The platform: new builds, offline, workers, web push and installing
- **L19907**: 16. Observability: logs, metrics, traces and browser logs
- **L20039**: 17. Configuration, setting by setting
- **L20357**: 18. Hosts, browsers, downloads and the wire
- **L20749**: 19. Tests
- **L20938**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21403**: The names table

## L23010: The graph
- **L23027**: Sections
- **L23065**: Related topics in other tabs
- **L23080**: 1. The idea on one page
- **L23300**: 2. Words
- **L23380**: 3. Inputs and keys
- **L23533**: 4. Pages: copies and the two answers
- **L24196**: 5. Copies over time: validity and freshness
- **L24353**: 6. Where code may run: places, client files and packages
- **L24515**: 7. Reaction speed: the one measure
- **L24593**: 8. Loading ahead
- **L24687**: 9. Trips
- **L24839**: 10. Privacy: nothing of one visitor reaches another
- **L24929**: 11. Failures: where they show
- **L25065**: 12. Streams, Stop and built-in components
- **L25161**: 13. Forms, passwords and drafts
- **L25278**: 14. Offline, the service worker, push, install and workers
- **L25409**: 15. Download size, browsers and dates
- **L25529**: 16. Errors: one rule
- **L25696**: 17. Lifecycles
- **L25838**: 18. Hover, laros inspect and the build report
- **L25998**: 19. Where the graph sits in the pipeline
- **L26022**: 20. Nodes and bodies
- **L26085**: 21. Links
- **L26121**: 22. Facts
- **L26427**: 23. What links become: the mechanism table
- **L26580**: 24. Server code: the schedule
- **L26678**: 25. Building it, and keeping it current
- **L26734**: 26. The items marked later

## L26928: Compiler
- **L26934**: Sections
- **L26959**: Related topics in other tabs
- **L26971**: 1. What this tab is
- **L27004**: 2. The pipeline
- **L27060**: 3. Five details
- **L27137**: 4. Error nodes
- **L27162**: 5. The graph, as a stage
- **L27183**: 6. What the compiler reads from outside
- **L27213**: 7. Lowering and the emitters: the two output forms
- **L28256**: 8. The language server
- **L28317**: 9. Incremental builds and the 50 ms target
- **L29090**: 10. The front end
- **L30072**: 11. Type checking
- **L30859**: 12. Diagnostics
- **L31360**: 13. The fact engine
- **L32392**: 14. Keys and the route graph
- **L33301**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34350**: 16. Styles and content
- **L35240**: 17. The server runtime: how a server builds and sends a page
- **L36587**: 18. The browser runtime, and the other modules
- **L37866**: 19. The tools built on the compiler
- **L38864**: 20. The parse-back check

## L39631: Runtime
- **L39649**: Sections
- **L39666**: Related topics in other tabs
- **L39682**: Tasks, lifetimes and modules
- **L39762**: Calls and the envelope
- **L39932**: The wire format
- **L40128**: Frames
- **L40294**: The browser runtime: attaching and updating
- **L40457**: Failures and retries
- **L40677**: Writes and idempotency
- **L40862**: The outbox
- **L40910**: Jobs
- **L41008**: Identity in the runtime
- **L41133**: The service worker and the device store
- **L41259**: The server process

## L41340: Security
- **L41346**: Sections
- **L41362**: Related topics in other tabs
- **L41375**: What it protects against
- **L41430**: Trust boundaries
- **L41484**: Providers
- **L41629**: Endpoints and authority
- **L41710**: Page gates
- **L41815**: Owners
- **L41902**: Sensitive data
- **L41988**: Requests from other sites
- **L42091**: Output and the Content Security Policy
- **L42189**: Outside services and webhooks
- **L42282**: What isn't covered yet

## L42336: Deployment
- **L42342**: Sections
- **L42356**: Related topics in other tabs
- **L42369**: What outlives a build
- **L42393**: Hosts and their places
- **L42466**: Place properties
- **L42511**: The manifest
- **L42715**: The compatibility window
- **L42943**: The update flow
- **L42950**: Stored data and time
- **L42969**: Build output
- **L43011**: The build report

## L43123: Technology we reuse
- **L43129**: What Laros builds
- **L43144**: Compiler and editor tools
- **L43173**: Build and server
- **L43189**: Browser runtime
- **L43207**: Data, jobs and storage
- **L43218**: Assets, content and translations
- **L43234**: Quality, testing and observability
- **L43247**: Browser features
- **L43266**: Standards
- **L43280**: Where each tool runs
- **L43302**: Hosts
- **L43308**: Rules for reused tools

## L43382: Roadmap and open questions
- **L43386**: Sections
- **L43397**: What ships when
- **L43493**: Known gaps
- **L43562**: Awaiting confirmation
- **L43582**: Open questions, in blocking order
- **L43604**: Known risks
- **L43677**: Settle while building
