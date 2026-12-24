# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43111 lines). Use exact line numbers with `read_file`.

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
- **L1540**: Pages
- **L2625**: Data
- **L5478**: Delivery
- **L5986**: More features
- **L6573**: Shipping

## L7129: Language specification
- **L7137**: Sections
- **L7155**: Related topics in other tabs
- **L7170**: How to read this specification
- **L7264**: Lexical structure
- **L7838**: Types
- **L8967**: Declarations
- **L9634**: Expressions
- **L10245**: Statements
- **L10612**: Patterns
- **L10823**: Errors
- **L11016**: Markup
- **L11630**: Styles
- **L11855**: Effects and contexts
- **L12297**: Modules
- **L12772**: Attributes

## L12919: API reference
- **L12927**: Sections
- **L12957**: Related topics in other tabs
- **L12969**: How to read an entry
- **L12992**: The rules every API follows
- **L13022**: One name for one concept
- **L13056**: The example app
- **L13182**: 1. Values: the built-in types and their members
- **L13784**: 2. Failures: results, errors, statuses and deadlines
- **L14056**: 3. The common modules
- **L14357**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14620**: 5. Server functions, endpoints and raw routes
- **L15255**: 6. Sign-in, providers and cookies
- **L16225**: 7. Other services: `http` and npm packages
- **L16742**: 8. Data: the database, tags and freshness
- **L16807**: 9. Live values: reads, streams and their states
- **L16893**: 10. Actions, saves and streams
- **L17570**: 11. Forms, drafts and uploads
- **L17977**: 12. Components, state and the browser
- **L18208**: 13. Pages, navigation, the head, and files
- **L18673**: 14. Markup, built-in components, bindings and styling
- **L18885**: 15. The platform: new builds, offline, workers, web push and installing
- **L19415**: 16. Observability: logs, metrics, traces and browser logs
- **L19547**: 17. Configuration, setting by setting
- **L19847**: 18. Hosts, browsers, downloads and the wire
- **L20239**: 19. Tests
- **L20415**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20863**: The names table

## L22445: The graph
- **L22462**: Sections
- **L22500**: Related topics in other tabs
- **L22515**: 1. The idea on one page
- **L22735**: 2. Words
- **L22815**: 3. Inputs and keys
- **L22968**: 4. Pages: copies and the two answers
- **L23631**: 5. Copies over time: validity and freshness
- **L23788**: 6. Where code may run: places, client files and packages
- **L23950**: 7. Reaction speed: the one measure
- **L24028**: 8. Loading ahead
- **L24122**: 9. Trips
- **L24274**: 10. Privacy: nothing of one visitor reaches another
- **L24364**: 11. Failures: where they show
- **L24500**: 12. Streams, Stop and built-in components
- **L24596**: 13. Forms, passwords and drafts
- **L24713**: 14. Offline, the service worker, push, install and workers
- **L24844**: 15. Download size, browsers and dates
- **L24964**: 16. Errors: one rule
- **L25131**: 17. Lifecycles
- **L25273**: 18. Hover, laros inspect and the build report
- **L25433**: 19. Where the graph sits in the pipeline
- **L25457**: 20. Nodes and bodies
- **L25520**: 21. Links
- **L25556**: 22. Facts
- **L25861**: 23. What links become: the mechanism table
- **L26014**: 24. Server code: the schedule
- **L26112**: 25. Building it, and keeping it current
- **L26169**: 26. The items marked later

## L26363: Compiler
- **L26369**: Sections
- **L26394**: Related topics in other tabs
- **L26406**: 1. What this tab is
- **L26439**: 2. The pipeline
- **L26495**: 3. Five details
- **L26571**: 4. Error nodes
- **L26596**: 5. The graph, as a stage
- **L26617**: 6. What the compiler reads from outside
- **L26645**: 7. Lowering and the emitters: the two output forms
- **L27687**: 8. The language server
- **L27748**: 9. Incremental builds and the 50 ms target
- **L28522**: 10. The front end
- **L29486**: 11. Type checking
- **L30278**: 12. Diagnostics
- **L30758**: 13. The fact engine
- **L31755**: 14. Keys and the route graph
- **L32669**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33723**: 16. Styles and content
- **L34613**: 17. The server runtime: how a server builds and sends a page
- **L35960**: 18. The browser runtime, and the other modules
- **L37238**: 19. The tools built on the compiler
- **L38236**: 20. The parse-back check

## L39046: Runtime
- **L39064**: Sections
- **L39081**: Related topics in other tabs
- **L39097**: Tasks, lifetimes and modules
- **L39177**: Calls and the envelope
- **L39347**: The wire format
- **L39543**: Frames
- **L39709**: The browser runtime: attaching and updating
- **L39872**: Failures and retries
- **L40092**: Writes and idempotency
- **L40277**: The outbox
- **L40325**: Jobs
- **L40423**: Identity in the runtime
- **L40548**: The service worker and the device store
- **L40674**: The server process

## L40755: Security
- **L40761**: Sections
- **L40777**: Related topics in other tabs
- **L40790**: What it protects against
- **L40845**: Trust boundaries
- **L40899**: Providers
- **L41044**: Endpoints and authority
- **L41125**: Page gates
- **L41230**: Owners
- **L41317**: Sensitive data
- **L41403**: Requests from other sites
- **L41506**: Output and the Content Security Policy
- **L41604**: Outside services and webhooks
- **L41697**: What isn't covered yet

## L41751: Deployment
- **L41757**: Sections
- **L41771**: Related topics in other tabs
- **L41784**: What outlives a build
- **L41808**: Hosts and their places
- **L41881**: Place properties
- **L41926**: The manifest
- **L42130**: The compatibility window
- **L42358**: The update flow
- **L42365**: Stored data and time
- **L42384**: Build output
- **L42426**: The build report

## L42538: Technology we reuse
- **L42544**: What Laros builds
- **L42559**: Compiler and editor tools
- **L42589**: Build and server
- **L42605**: Browser runtime
- **L42623**: Data, jobs and storage
- **L42634**: Assets, content and translations
- **L42650**: Quality, testing and observability
- **L42663**: Browser features
- **L42682**: Standards
- **L42696**: Where each tool runs
- **L42718**: Hosts
- **L42724**: Rules for reused tools

## L42799: Roadmap and open questions
- **L42803**: Sections
- **L42814**: What ships when
- **L42910**: Known gaps
- **L42979**: Awaiting confirmation
- **L42999**: Open questions, in blocking order
- **L43021**: Known risks
- **L43094**: Settle while building
