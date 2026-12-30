# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43630 lines). Use exact line numbers with `read_file`.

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
- **L11250**: Markup
- **L11926**: Styles
- **L12151**: Effects and contexts
- **L12595**: Modules
- **L13092**: Attributes

## L13239: API reference
- **L13247**: Sections
- **L13277**: Related topics in other tabs
- **L13289**: How to read an entry
- **L13312**: The rules every API follows
- **L13342**: One name for one concept
- **L13376**: The example app
- **L13502**: 1. Values: the built-in types and their members
- **L14123**: 2. Failures: results, errors, statuses and deadlines
- **L14395**: 3. The common modules
- **L14705**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14971**: 5. Server functions, endpoints and raw routes
- **L15610**: 6. Sign-in, providers and cookies
- **L16580**: 7. Other services: `http` and npm packages
- **L17126**: 8. Data: the database, tags and freshness
- **L17191**: 9. Live values: reads, streams and their states
- **L17277**: 10. Actions, saves and streams
- **L17985**: 11. Forms, drafts and uploads
- **L18393**: 12. Components, state and the browser
- **L18624**: 13. Pages, navigation, the head, and files
- **L19100**: 14. Markup, built-in components, bindings and styling
- **L19314**: 15. The platform: new builds, offline, workers, web push and installing
- **L19854**: 16. Observability: logs, metrics, traces and browser logs
- **L19986**: 17. Configuration, setting by setting
- **L20304**: 18. Hosts, browsers, downloads and the wire
- **L20696**: 19. Tests
- **L20885**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21350**: The names table

## L22956: The graph
- **L22973**: Sections
- **L23011**: Related topics in other tabs
- **L23026**: 1. The idea on one page
- **L23246**: 2. Words
- **L23326**: 3. Inputs and keys
- **L23479**: 4. Pages: copies and the two answers
- **L24142**: 5. Copies over time: validity and freshness
- **L24299**: 6. Where code may run: places, client files and packages
- **L24461**: 7. Reaction speed: the one measure
- **L24539**: 8. Loading ahead
- **L24633**: 9. Trips
- **L24785**: 10. Privacy: nothing of one visitor reaches another
- **L24875**: 11. Failures: where they show
- **L25011**: 12. Streams, Stop and built-in components
- **L25107**: 13. Forms, passwords and drafts
- **L25224**: 14. Offline, the service worker, push, install and workers
- **L25355**: 15. Download size, browsers and dates
- **L25475**: 16. Errors: one rule
- **L25642**: 17. Lifecycles
- **L25784**: 18. Hover, laros inspect and the build report
- **L25944**: 19. Where the graph sits in the pipeline
- **L25968**: 20. Nodes and bodies
- **L26031**: 21. Links
- **L26067**: 22. Facts
- **L26372**: 23. What links become: the mechanism table
- **L26525**: 24. Server code: the schedule
- **L26623**: 25. Building it, and keeping it current
- **L26680**: 26. The items marked later

## L26874: Compiler
- **L26880**: Sections
- **L26905**: Related topics in other tabs
- **L26917**: 1. What this tab is
- **L26950**: 2. The pipeline
- **L27006**: 3. Five details
- **L27083**: 4. Error nodes
- **L27108**: 5. The graph, as a stage
- **L27129**: 6. What the compiler reads from outside
- **L27159**: 7. Lowering and the emitters: the two output forms
- **L28201**: 8. The language server
- **L28262**: 9. Incremental builds and the 50 ms target
- **L29038**: 10. The front end
- **L30020**: 11. Type checking
- **L30818**: 12. Diagnostics
- **L31321**: 13. The fact engine
- **L32318**: 14. Keys and the route graph
- **L33232**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34286**: 16. Styles and content
- **L35176**: 17. The server runtime: how a server builds and sends a page
- **L36523**: 18. The browser runtime, and the other modules
- **L37802**: 19. The tools built on the compiler
- **L38800**: 20. The parse-back check

## L39567: Runtime
- **L39585**: Sections
- **L39602**: Related topics in other tabs
- **L39618**: Tasks, lifetimes and modules
- **L39698**: Calls and the envelope
- **L39868**: The wire format
- **L40064**: Frames
- **L40230**: The browser runtime: attaching and updating
- **L40393**: Failures and retries
- **L40613**: Writes and idempotency
- **L40798**: The outbox
- **L40846**: Jobs
- **L40944**: Identity in the runtime
- **L41069**: The service worker and the device store
- **L41195**: The server process

## L41276: Security
- **L41282**: Sections
- **L41298**: Related topics in other tabs
- **L41311**: What it protects against
- **L41366**: Trust boundaries
- **L41420**: Providers
- **L41565**: Endpoints and authority
- **L41646**: Page gates
- **L41751**: Owners
- **L41838**: Sensitive data
- **L41924**: Requests from other sites
- **L42027**: Output and the Content Security Policy
- **L42125**: Outside services and webhooks
- **L42218**: What isn't covered yet

## L42272: Deployment
- **L42278**: Sections
- **L42292**: Related topics in other tabs
- **L42305**: What outlives a build
- **L42329**: Hosts and their places
- **L42402**: Place properties
- **L42447**: The manifest
- **L42651**: The compatibility window
- **L42879**: The update flow
- **L42886**: Stored data and time
- **L42905**: Build output
- **L42947**: The build report

## L43059: Technology we reuse
- **L43065**: What Laros builds
- **L43080**: Compiler and editor tools
- **L43109**: Build and server
- **L43125**: Browser runtime
- **L43143**: Data, jobs and storage
- **L43154**: Assets, content and translations
- **L43170**: Quality, testing and observability
- **L43183**: Browser features
- **L43202**: Standards
- **L43216**: Where each tool runs
- **L43238**: Hosts
- **L43244**: Rules for reused tools

## L43318: Roadmap and open questions
- **L43322**: Sections
- **L43333**: What ships when
- **L43429**: Known gaps
- **L43498**: Awaiting confirmation
- **L43518**: Open questions, in blocking order
- **L43540**: Known risks
- **L43613**: Settle while building
