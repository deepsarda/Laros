# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43725 lines). Use exact line numbers with `read_file`.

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
- **L9899**: Expressions
- **L10542**: Statements
- **L10911**: Patterns
- **L11133**: Errors
- **L11327**: Markup
- **L12006**: Styles
- **L12231**: Effects and contexts
- **L12677**: Modules
- **L13145**: Attributes

## L13292: API reference
- **L13300**: Sections
- **L13330**: Related topics in other tabs
- **L13342**: How to read an entry
- **L13365**: The rules every API follows
- **L13395**: One name for one concept
- **L13429**: The example app
- **L13555**: 1. Values: the built-in types and their members
- **L14178**: 2. Failures: results, errors, statuses and deadlines
- **L14451**: 3. The common modules
- **L14761**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15030**: 5. Server functions, endpoints and raw routes
- **L15669**: 6. Sign-in, providers and cookies
- **L16639**: 7. Other services: `http` and npm packages
- **L17196**: 8. Data: the database, tags and freshness
- **L17263**: 9. Live values: reads, streams and their states
- **L17349**: 10. Actions, saves and streams
- **L18057**: 11. Forms, drafts and uploads
- **L18465**: 12. Components, state and the browser
- **L18696**: 13. Pages, navigation, the head, and files
- **L19172**: 14. Markup, built-in components, bindings and styling
- **L19386**: 15. The platform: new builds, offline, workers, web push and installing
- **L19926**: 16. Observability: logs, metrics, traces and browser logs
- **L20058**: 17. Configuration, setting by setting
- **L20376**: 18. Hosts, browsers, downloads and the wire
- **L20768**: 19. Tests
- **L20957**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21422**: The names table

## L23029: The graph
- **L23046**: Sections
- **L23084**: Related topics in other tabs
- **L23099**: 1. The idea on one page
- **L23319**: 2. Words
- **L23399**: 3. Inputs and keys
- **L23552**: 4. Pages: copies and the two answers
- **L24218**: 5. Copies over time: validity and freshness
- **L24375**: 6. Where code may run: places, client files and packages
- **L24537**: 7. Reaction speed: the one measure
- **L24615**: 8. Loading ahead
- **L24709**: 9. Trips
- **L24861**: 10. Privacy: nothing of one visitor reaches another
- **L24951**: 11. Failures: where they show
- **L25087**: 12. Streams, Stop and built-in components
- **L25183**: 13. Forms, passwords and drafts
- **L25301**: 14. Offline, the service worker, push, install and workers
- **L25432**: 15. Download size, browsers and dates
- **L25552**: 16. Errors: one rule
- **L25719**: 17. Lifecycles
- **L25861**: 18. Hover, laros inspect and the build report
- **L26021**: 19. Where the graph sits in the pipeline
- **L26045**: 20. Nodes and bodies
- **L26108**: 21. Links
- **L26144**: 22. Facts
- **L26450**: 23. What links become: the mechanism table
- **L26603**: 24. Server code: the schedule
- **L26701**: 25. Building it, and keeping it current
- **L26757**: 26. The items marked later

## L26951: Compiler
- **L26957**: Sections
- **L26982**: Related topics in other tabs
- **L26994**: 1. What this tab is
- **L27027**: 2. The pipeline
- **L27083**: 3. Five details
- **L27160**: 4. Error nodes
- **L27185**: 5. The graph, as a stage
- **L27206**: 6. What the compiler reads from outside
- **L27236**: 7. Lowering and the emitters: the two output forms
- **L28279**: 8. The language server
- **L28340**: 9. Incremental builds and the 50 ms target
- **L29113**: 10. The front end
- **L30095**: 11. Type checking
- **L30882**: 12. Diagnostics
- **L31383**: 13. The fact engine
- **L32419**: 14. Keys and the route graph
- **L33328**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34379**: 16. Styles and content
- **L35269**: 17. The server runtime: how a server builds and sends a page
- **L36616**: 18. The browser runtime, and the other modules
- **L37897**: 19. The tools built on the compiler
- **L38895**: 20. The parse-back check

## L39662: Runtime
- **L39680**: Sections
- **L39697**: Related topics in other tabs
- **L39713**: Tasks, lifetimes and modules
- **L39793**: Calls and the envelope
- **L39963**: The wire format
- **L40159**: Frames
- **L40325**: The browser runtime: attaching and updating
- **L40488**: Failures and retries
- **L40708**: Writes and idempotency
- **L40893**: The outbox
- **L40941**: Jobs
- **L41039**: Identity in the runtime
- **L41164**: The service worker and the device store
- **L41290**: The server process

## L41371: Security
- **L41377**: Sections
- **L41393**: Related topics in other tabs
- **L41406**: What it protects against
- **L41461**: Trust boundaries
- **L41515**: Providers
- **L41660**: Endpoints and authority
- **L41741**: Page gates
- **L41846**: Owners
- **L41933**: Sensitive data
- **L42019**: Requests from other sites
- **L42122**: Output and the Content Security Policy
- **L42220**: Outside services and webhooks
- **L42313**: What isn't covered yet

## L42367: Deployment
- **L42373**: Sections
- **L42387**: Related topics in other tabs
- **L42400**: What outlives a build
- **L42424**: Hosts and their places
- **L42497**: Place properties
- **L42542**: The manifest
- **L42746**: The compatibility window
- **L42974**: The update flow
- **L42981**: Stored data and time
- **L43000**: Build output
- **L43042**: The build report

## L43154: Technology we reuse
- **L43160**: What Laros builds
- **L43175**: Compiler and editor tools
- **L43204**: Build and server
- **L43220**: Browser runtime
- **L43238**: Data, jobs and storage
- **L43249**: Assets, content and translations
- **L43265**: Quality, testing and observability
- **L43278**: Browser features
- **L43297**: Standards
- **L43311**: Where each tool runs
- **L43333**: Hosts
- **L43339**: Rules for reused tools

## L43413: Roadmap and open questions
- **L43417**: Sections
- **L43428**: What ships when
- **L43524**: Known gaps
- **L43593**: Awaiting confirmation
- **L43613**: Open questions, in blocking order
- **L43635**: Known risks
- **L43708**: Settle while building
