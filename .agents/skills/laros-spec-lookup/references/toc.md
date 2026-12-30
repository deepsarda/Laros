# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43578 lines). Use exact line numbers with `read_file`.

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
- **L2639**: Data
- **L5507**: Delivery
- **L6017**: More features
- **L6610**: Shipping

## L7166: Language specification
- **L7174**: Sections
- **L7192**: Related topics in other tabs
- **L7207**: How to read this specification
- **L7303**: Lexical structure
- **L7973**: Types
- **L9106**: Declarations
- **L9829**: Expressions
- **L10457**: Statements
- **L10825**: Patterns
- **L11047**: Errors
- **L11240**: Markup
- **L11905**: Styles
- **L12130**: Effects and contexts
- **L12572**: Modules
- **L13069**: Attributes

## L13216: API reference
- **L13224**: Sections
- **L13254**: Related topics in other tabs
- **L13266**: How to read an entry
- **L13289**: The rules every API follows
- **L13319**: One name for one concept
- **L13353**: The example app
- **L13479**: 1. Values: the built-in types and their members
- **L14093**: 2. Failures: results, errors, statuses and deadlines
- **L14365**: 3. The common modules
- **L14674**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14940**: 5. Server functions, endpoints and raw routes
- **L15576**: 6. Sign-in, providers and cookies
- **L16546**: 7. Other services: `http` and npm packages
- **L17089**: 8. Data: the database, tags and freshness
- **L17154**: 9. Live values: reads, streams and their states
- **L17240**: 10. Actions, saves and streams
- **L17945**: 11. Forms, drafts and uploads
- **L18352**: 12. Components, state and the browser
- **L18583**: 13. Pages, navigation, the head, and files
- **L19048**: 14. Markup, built-in components, bindings and styling
- **L19262**: 15. The platform: new builds, offline, workers, web push and installing
- **L19802**: 16. Observability: logs, metrics, traces and browser logs
- **L19934**: 17. Configuration, setting by setting
- **L20252**: 18. Hosts, browsers, downloads and the wire
- **L20644**: 19. Tests
- **L20833**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21298**: The names table

## L22904: The graph
- **L22921**: Sections
- **L22959**: Related topics in other tabs
- **L22974**: 1. The idea on one page
- **L23194**: 2. Words
- **L23274**: 3. Inputs and keys
- **L23427**: 4. Pages: copies and the two answers
- **L24090**: 5. Copies over time: validity and freshness
- **L24247**: 6. Where code may run: places, client files and packages
- **L24409**: 7. Reaction speed: the one measure
- **L24487**: 8. Loading ahead
- **L24581**: 9. Trips
- **L24733**: 10. Privacy: nothing of one visitor reaches another
- **L24823**: 11. Failures: where they show
- **L24959**: 12. Streams, Stop and built-in components
- **L25055**: 13. Forms, passwords and drafts
- **L25172**: 14. Offline, the service worker, push, install and workers
- **L25303**: 15. Download size, browsers and dates
- **L25423**: 16. Errors: one rule
- **L25590**: 17. Lifecycles
- **L25732**: 18. Hover, laros inspect and the build report
- **L25892**: 19. Where the graph sits in the pipeline
- **L25916**: 20. Nodes and bodies
- **L25979**: 21. Links
- **L26015**: 22. Facts
- **L26320**: 23. What links become: the mechanism table
- **L26473**: 24. Server code: the schedule
- **L26571**: 25. Building it, and keeping it current
- **L26628**: 26. The items marked later

## L26822: Compiler
- **L26828**: Sections
- **L26853**: Related topics in other tabs
- **L26865**: 1. What this tab is
- **L26898**: 2. The pipeline
- **L26954**: 3. Five details
- **L27031**: 4. Error nodes
- **L27056**: 5. The graph, as a stage
- **L27077**: 6. What the compiler reads from outside
- **L27107**: 7. Lowering and the emitters: the two output forms
- **L28149**: 8. The language server
- **L28210**: 9. Incremental builds and the 50 ms target
- **L28986**: 10. The front end
- **L29968**: 11. Type checking
- **L30766**: 12. Diagnostics
- **L31269**: 13. The fact engine
- **L32266**: 14. Keys and the route graph
- **L33180**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34234**: 16. Styles and content
- **L35124**: 17. The server runtime: how a server builds and sends a page
- **L36471**: 18. The browser runtime, and the other modules
- **L37750**: 19. The tools built on the compiler
- **L38748**: 20. The parse-back check

## L39515: Runtime
- **L39533**: Sections
- **L39550**: Related topics in other tabs
- **L39566**: Tasks, lifetimes and modules
- **L39646**: Calls and the envelope
- **L39816**: The wire format
- **L40012**: Frames
- **L40178**: The browser runtime: attaching and updating
- **L40341**: Failures and retries
- **L40561**: Writes and idempotency
- **L40746**: The outbox
- **L40794**: Jobs
- **L40892**: Identity in the runtime
- **L41017**: The service worker and the device store
- **L41143**: The server process

## L41224: Security
- **L41230**: Sections
- **L41246**: Related topics in other tabs
- **L41259**: What it protects against
- **L41314**: Trust boundaries
- **L41368**: Providers
- **L41513**: Endpoints and authority
- **L41594**: Page gates
- **L41699**: Owners
- **L41786**: Sensitive data
- **L41872**: Requests from other sites
- **L41975**: Output and the Content Security Policy
- **L42073**: Outside services and webhooks
- **L42166**: What isn't covered yet

## L42220: Deployment
- **L42226**: Sections
- **L42240**: Related topics in other tabs
- **L42253**: What outlives a build
- **L42277**: Hosts and their places
- **L42350**: Place properties
- **L42395**: The manifest
- **L42599**: The compatibility window
- **L42827**: The update flow
- **L42834**: Stored data and time
- **L42853**: Build output
- **L42895**: The build report

## L43007: Technology we reuse
- **L43013**: What Laros builds
- **L43028**: Compiler and editor tools
- **L43057**: Build and server
- **L43073**: Browser runtime
- **L43091**: Data, jobs and storage
- **L43102**: Assets, content and translations
- **L43118**: Quality, testing and observability
- **L43131**: Browser features
- **L43150**: Standards
- **L43164**: Where each tool runs
- **L43186**: Hosts
- **L43192**: Rules for reused tools

## L43266: Roadmap and open questions
- **L43270**: Sections
- **L43281**: What ships when
- **L43377**: Known gaps
- **L43446**: Awaiting confirmation
- **L43466**: Open questions, in blocking order
- **L43488**: Known risks
- **L43561**: Settle while building
