# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43503 lines). Use exact line numbers with `read_file`.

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
- **L1545**: Pages
- **L2630**: Data
- **L5492**: Delivery
- **L6002**: More features
- **L6595**: Shipping

## L7151: Language specification
- **L7159**: Sections
- **L7177**: Related topics in other tabs
- **L7192**: How to read this specification
- **L7288**: Lexical structure
- **L7958**: Types
- **L9091**: Declarations
- **L9814**: Expressions
- **L10441**: Statements
- **L10809**: Patterns
- **L11029**: Errors
- **L11222**: Markup
- **L11885**: Styles
- **L12110**: Effects and contexts
- **L12552**: Modules
- **L13048**: Attributes

## L13195: API reference
- **L13203**: Sections
- **L13233**: Related topics in other tabs
- **L13245**: How to read an entry
- **L13268**: The rules every API follows
- **L13298**: One name for one concept
- **L13332**: The example app
- **L13458**: 1. Values: the built-in types and their members
- **L14062**: 2. Failures: results, errors, statuses and deadlines
- **L14334**: 3. The common modules
- **L14643**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14909**: 5. Server functions, endpoints and raw routes
- **L15545**: 6. Sign-in, providers and cookies
- **L16515**: 7. Other services: `http` and npm packages
- **L17054**: 8. Data: the database, tags and freshness
- **L17119**: 9. Live values: reads, streams and their states
- **L17205**: 10. Actions, saves and streams
- **L17882**: 11. Forms, drafts and uploads
- **L18289**: 12. Components, state and the browser
- **L18520**: 13. Pages, navigation, the head, and files
- **L18985**: 14. Markup, built-in components, bindings and styling
- **L19197**: 15. The platform: new builds, offline, workers, web push and installing
- **L19727**: 16. Observability: logs, metrics, traces and browser logs
- **L19859**: 17. Configuration, setting by setting
- **L20159**: 18. Hosts, browsers, downloads and the wire
- **L20551**: 19. Tests
- **L20727**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21192**: The names table

## L22778: The graph
- **L22795**: Sections
- **L22833**: Related topics in other tabs
- **L22848**: 1. The idea on one page
- **L23068**: 2. Words
- **L23148**: 3. Inputs and keys
- **L23301**: 4. Pages: copies and the two answers
- **L23964**: 5. Copies over time: validity and freshness
- **L24121**: 6. Where code may run: places, client files and packages
- **L24283**: 7. Reaction speed: the one measure
- **L24361**: 8. Loading ahead
- **L24455**: 9. Trips
- **L24607**: 10. Privacy: nothing of one visitor reaches another
- **L24697**: 11. Failures: where they show
- **L24833**: 12. Streams, Stop and built-in components
- **L24929**: 13. Forms, passwords and drafts
- **L25046**: 14. Offline, the service worker, push, install and workers
- **L25177**: 15. Download size, browsers and dates
- **L25297**: 16. Errors: one rule
- **L25464**: 17. Lifecycles
- **L25606**: 18. Hover, laros inspect and the build report
- **L25766**: 19. Where the graph sits in the pipeline
- **L25790**: 20. Nodes and bodies
- **L25853**: 21. Links
- **L25889**: 22. Facts
- **L26194**: 23. What links become: the mechanism table
- **L26347**: 24. Server code: the schedule
- **L26445**: 25. Building it, and keeping it current
- **L26502**: 26. The items marked later

## L26696: Compiler
- **L26702**: Sections
- **L26727**: Related topics in other tabs
- **L26739**: 1. What this tab is
- **L26772**: 2. The pipeline
- **L26828**: 3. Five details
- **L26904**: 4. Error nodes
- **L26929**: 5. The graph, as a stage
- **L26950**: 6. What the compiler reads from outside
- **L26980**: 7. Lowering and the emitters: the two output forms
- **L28022**: 8. The language server
- **L28083**: 9. Incremental builds and the 50 ms target
- **L28859**: 10. The front end
- **L29839**: 11. Type checking
- **L30631**: 12. Diagnostics
- **L31134**: 13. The fact engine
- **L32131**: 14. Keys and the route graph
- **L33045**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34099**: 16. Styles and content
- **L34989**: 17. The server runtime: how a server builds and sends a page
- **L36336**: 18. The browser runtime, and the other modules
- **L37615**: 19. The tools built on the compiler
- **L38613**: 20. The parse-back check

## L39438: Runtime
- **L39456**: Sections
- **L39473**: Related topics in other tabs
- **L39489**: Tasks, lifetimes and modules
- **L39569**: Calls and the envelope
- **L39739**: The wire format
- **L39935**: Frames
- **L40101**: The browser runtime: attaching and updating
- **L40264**: Failures and retries
- **L40484**: Writes and idempotency
- **L40669**: The outbox
- **L40717**: Jobs
- **L40815**: Identity in the runtime
- **L40940**: The service worker and the device store
- **L41066**: The server process

## L41147: Security
- **L41153**: Sections
- **L41169**: Related topics in other tabs
- **L41182**: What it protects against
- **L41237**: Trust boundaries
- **L41291**: Providers
- **L41436**: Endpoints and authority
- **L41517**: Page gates
- **L41622**: Owners
- **L41709**: Sensitive data
- **L41795**: Requests from other sites
- **L41898**: Output and the Content Security Policy
- **L41996**: Outside services and webhooks
- **L42089**: What isn't covered yet

## L42143: Deployment
- **L42149**: Sections
- **L42163**: Related topics in other tabs
- **L42176**: What outlives a build
- **L42200**: Hosts and their places
- **L42273**: Place properties
- **L42318**: The manifest
- **L42522**: The compatibility window
- **L42750**: The update flow
- **L42757**: Stored data and time
- **L42776**: Build output
- **L42818**: The build report

## L42930: Technology we reuse
- **L42936**: What Laros builds
- **L42951**: Compiler and editor tools
- **L42981**: Build and server
- **L42997**: Browser runtime
- **L43015**: Data, jobs and storage
- **L43026**: Assets, content and translations
- **L43042**: Quality, testing and observability
- **L43055**: Browser features
- **L43074**: Standards
- **L43088**: Where each tool runs
- **L43110**: Hosts
- **L43116**: Rules for reused tools

## L43191: Roadmap and open questions
- **L43195**: Sections
- **L43206**: What ships when
- **L43302**: Known gaps
- **L43371**: Awaiting confirmation
- **L43391**: Open questions, in blocking order
- **L43413**: Known risks
- **L43486**: Settle while building
