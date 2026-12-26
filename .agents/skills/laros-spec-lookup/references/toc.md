# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43212 lines). Use exact line numbers with `read_file`.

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
- **L563**: The language
- **L1542**: Pages
- **L2627**: Data
- **L5480**: Delivery
- **L5988**: More features
- **L6575**: Shipping

## L7131: Language specification
- **L7139**: Sections
- **L7157**: Related topics in other tabs
- **L7172**: How to read this specification
- **L7266**: Lexical structure
- **L7870**: Types
- **L8999**: Declarations
- **L9679**: Expressions
- **L10290**: Statements
- **L10657**: Patterns
- **L10868**: Errors
- **L11061**: Markup
- **L11700**: Styles
- **L11925**: Effects and contexts
- **L12367**: Modules
- **L12855**: Attributes

## L13002: API reference
- **L13010**: Sections
- **L13040**: Related topics in other tabs
- **L13052**: How to read an entry
- **L13075**: The rules every API follows
- **L13105**: One name for one concept
- **L13139**: The example app
- **L13265**: 1. Values: the built-in types and their members
- **L13867**: 2. Failures: results, errors, statuses and deadlines
- **L14139**: 3. The common modules
- **L14445**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14708**: 5. Server functions, endpoints and raw routes
- **L15344**: 6. Sign-in, providers and cookies
- **L16314**: 7. Other services: `http` and npm packages
- **L16831**: 8. Data: the database, tags and freshness
- **L16896**: 9. Live values: reads, streams and their states
- **L16982**: 10. Actions, saves and streams
- **L17659**: 11. Forms, drafts and uploads
- **L18066**: 12. Components, state and the browser
- **L18297**: 13. Pages, navigation, the head, and files
- **L18762**: 14. Markup, built-in components, bindings and styling
- **L18974**: 15. The platform: new builds, offline, workers, web push and installing
- **L19504**: 16. Observability: logs, metrics, traces and browser logs
- **L19636**: 17. Configuration, setting by setting
- **L19936**: 18. Hosts, browsers, downloads and the wire
- **L20328**: 19. Tests
- **L20504**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20954**: The names table

## L22536: The graph
- **L22553**: Sections
- **L22591**: Related topics in other tabs
- **L22606**: 1. The idea on one page
- **L22826**: 2. Words
- **L22906**: 3. Inputs and keys
- **L23059**: 4. Pages: copies and the two answers
- **L23722**: 5. Copies over time: validity and freshness
- **L23879**: 6. Where code may run: places, client files and packages
- **L24041**: 7. Reaction speed: the one measure
- **L24119**: 8. Loading ahead
- **L24213**: 9. Trips
- **L24365**: 10. Privacy: nothing of one visitor reaches another
- **L24455**: 11. Failures: where they show
- **L24591**: 12. Streams, Stop and built-in components
- **L24687**: 13. Forms, passwords and drafts
- **L24804**: 14. Offline, the service worker, push, install and workers
- **L24935**: 15. Download size, browsers and dates
- **L25055**: 16. Errors: one rule
- **L25222**: 17. Lifecycles
- **L25364**: 18. Hover, laros inspect and the build report
- **L25524**: 19. Where the graph sits in the pipeline
- **L25548**: 20. Nodes and bodies
- **L25611**: 21. Links
- **L25647**: 22. Facts
- **L25952**: 23. What links become: the mechanism table
- **L26105**: 24. Server code: the schedule
- **L26203**: 25. Building it, and keeping it current
- **L26260**: 26. The items marked later

## L26454: Compiler
- **L26460**: Sections
- **L26485**: Related topics in other tabs
- **L26497**: 1. What this tab is
- **L26530**: 2. The pipeline
- **L26586**: 3. Five details
- **L26662**: 4. Error nodes
- **L26687**: 5. The graph, as a stage
- **L26708**: 6. What the compiler reads from outside
- **L26736**: 7. Lowering and the emitters: the two output forms
- **L27778**: 8. The language server
- **L27839**: 9. Incremental builds and the 50 ms target
- **L28613**: 10. The front end
- **L29583**: 11. Type checking
- **L30375**: 12. Diagnostics
- **L30859**: 13. The fact engine
- **L31856**: 14. Keys and the route graph
- **L32770**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33824**: 16. Styles and content
- **L34714**: 17. The server runtime: how a server builds and sends a page
- **L36061**: 18. The browser runtime, and the other modules
- **L37339**: 19. The tools built on the compiler
- **L38337**: 20. The parse-back check

## L39147: Runtime
- **L39165**: Sections
- **L39182**: Related topics in other tabs
- **L39198**: Tasks, lifetimes and modules
- **L39278**: Calls and the envelope
- **L39448**: The wire format
- **L39644**: Frames
- **L39810**: The browser runtime: attaching and updating
- **L39973**: Failures and retries
- **L40193**: Writes and idempotency
- **L40378**: The outbox
- **L40426**: Jobs
- **L40524**: Identity in the runtime
- **L40649**: The service worker and the device store
- **L40775**: The server process

## L40856: Security
- **L40862**: Sections
- **L40878**: Related topics in other tabs
- **L40891**: What it protects against
- **L40946**: Trust boundaries
- **L41000**: Providers
- **L41145**: Endpoints and authority
- **L41226**: Page gates
- **L41331**: Owners
- **L41418**: Sensitive data
- **L41504**: Requests from other sites
- **L41607**: Output and the Content Security Policy
- **L41705**: Outside services and webhooks
- **L41798**: What isn't covered yet

## L41852: Deployment
- **L41858**: Sections
- **L41872**: Related topics in other tabs
- **L41885**: What outlives a build
- **L41909**: Hosts and their places
- **L41982**: Place properties
- **L42027**: The manifest
- **L42231**: The compatibility window
- **L42459**: The update flow
- **L42466**: Stored data and time
- **L42485**: Build output
- **L42527**: The build report

## L42639: Technology we reuse
- **L42645**: What Laros builds
- **L42660**: Compiler and editor tools
- **L42690**: Build and server
- **L42706**: Browser runtime
- **L42724**: Data, jobs and storage
- **L42735**: Assets, content and translations
- **L42751**: Quality, testing and observability
- **L42764**: Browser features
- **L42783**: Standards
- **L42797**: Where each tool runs
- **L42819**: Hosts
- **L42825**: Rules for reused tools

## L42900: Roadmap and open questions
- **L42904**: Sections
- **L42915**: What ships when
- **L43011**: Known gaps
- **L43080**: Awaiting confirmation
- **L43100**: Open questions, in blocking order
- **L43122**: Known risks
- **L43195**: Settle while building
