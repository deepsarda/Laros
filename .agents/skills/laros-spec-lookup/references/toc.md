# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42990 lines). Use exact line numbers with `read_file`.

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
- **L7807**: Types
- **L8935**: Declarations
- **L9594**: Expressions
- **L10204**: Statements
- **L10566**: Patterns
- **L10777**: Errors
- **L10970**: Markup
- **L11576**: Styles
- **L11801**: Effects and contexts
- **L12243**: Modules
- **L12681**: Attributes

## L12828: API reference
- **L12836**: Sections
- **L12866**: Related topics in other tabs
- **L12878**: How to read an entry
- **L12901**: The rules every API follows
- **L12931**: One name for one concept
- **L12965**: The example app
- **L13091**: 1. Values: the built-in types and their members
- **L13693**: 2. Failures: results, errors, statuses and deadlines
- **L13965**: 3. The common modules
- **L14246**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14509**: 5. Server functions, endpoints and raw routes
- **L15143**: 6. Sign-in, providers and cookies
- **L16113**: 7. Other services: `http` and npm packages
- **L16630**: 8. Data: the database, tags and freshness
- **L16695**: 9. Live values: reads, streams and their states
- **L16781**: 10. Actions, saves and streams
- **L17458**: 11. Forms, drafts and uploads
- **L17865**: 12. Components, state and the browser
- **L18096**: 13. Pages, navigation, the head, and files
- **L18561**: 14. Markup, built-in components, bindings and styling
- **L18773**: 15. The platform: new builds, offline, workers, web push and installing
- **L19303**: 16. Observability: logs, metrics, traces and browser logs
- **L19435**: 17. Configuration, setting by setting
- **L19735**: 18. Hosts, browsers, downloads and the wire
- **L20127**: 19. Tests
- **L20303**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20751**: The names table

## L22333: The graph
- **L22350**: Sections
- **L22388**: Related topics in other tabs
- **L22403**: 1. The idea on one page
- **L22623**: 2. Words
- **L22703**: 3. Inputs and keys
- **L22856**: 4. Pages: copies and the two answers
- **L23519**: 5. Copies over time: validity and freshness
- **L23676**: 6. Where code may run: places, client files and packages
- **L23838**: 7. Reaction speed: the one measure
- **L23916**: 8. Loading ahead
- **L24010**: 9. Trips
- **L24162**: 10. Privacy: nothing of one visitor reaches another
- **L24252**: 11. Failures: where they show
- **L24388**: 12. Streams, Stop and built-in components
- **L24484**: 13. Forms, passwords and drafts
- **L24601**: 14. Offline, the service worker, push, install and workers
- **L24732**: 15. Download size, browsers and dates
- **L24852**: 16. Errors: one rule
- **L25019**: 17. Lifecycles
- **L25161**: 18. Hover, laros inspect and the build report
- **L25321**: 19. Where the graph sits in the pipeline
- **L25345**: 20. Nodes and bodies
- **L25408**: 21. Links
- **L25444**: 22. Facts
- **L25749**: 23. What links become: the mechanism table
- **L25902**: 24. Server code: the schedule
- **L26000**: 25. Building it, and keeping it current
- **L26057**: 26. The items marked later

## L26251: Compiler
- **L26257**: Sections
- **L26282**: Related topics in other tabs
- **L26294**: 1. What this tab is
- **L26327**: 2. The pipeline
- **L26383**: 3. Five details
- **L26459**: 4. Error nodes
- **L26484**: 5. The graph, as a stage
- **L26505**: 6. What the compiler reads from outside
- **L26533**: 7. Lowering and the emitters: the two output forms
- **L27575**: 8. The language server
- **L27636**: 9. Incremental builds and the 50 ms target
- **L28410**: 10. The front end
- **L29368**: 11. Type checking
- **L30159**: 12. Diagnostics
- **L30637**: 13. The fact engine
- **L31634**: 14. Keys and the route graph
- **L32548**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33602**: 16. Styles and content
- **L34492**: 17. The server runtime: how a server builds and sends a page
- **L35839**: 18. The browser runtime, and the other modules
- **L37117**: 19. The tools built on the compiler
- **L38115**: 20. The parse-back check

## L38925: Runtime
- **L38943**: Sections
- **L38960**: Related topics in other tabs
- **L38976**: Tasks, lifetimes and modules
- **L39056**: Calls and the envelope
- **L39226**: The wire format
- **L39422**: Frames
- **L39588**: The browser runtime: attaching and updating
- **L39751**: Failures and retries
- **L39971**: Writes and idempotency
- **L40156**: The outbox
- **L40204**: Jobs
- **L40302**: Identity in the runtime
- **L40427**: The service worker and the device store
- **L40553**: The server process

## L40634: Security
- **L40640**: Sections
- **L40656**: Related topics in other tabs
- **L40669**: What it protects against
- **L40724**: Trust boundaries
- **L40778**: Providers
- **L40923**: Endpoints and authority
- **L41004**: Page gates
- **L41109**: Owners
- **L41196**: Sensitive data
- **L41282**: Requests from other sites
- **L41385**: Output and the Content Security Policy
- **L41483**: Outside services and webhooks
- **L41576**: What isn't covered yet

## L41630: Deployment
- **L41636**: Sections
- **L41650**: Related topics in other tabs
- **L41663**: What outlives a build
- **L41687**: Hosts and their places
- **L41760**: Place properties
- **L41805**: The manifest
- **L42009**: The compatibility window
- **L42237**: The update flow
- **L42244**: Stored data and time
- **L42263**: Build output
- **L42305**: The build report

## L42417: Technology we reuse
- **L42423**: What Laros builds
- **L42438**: Compiler and editor tools
- **L42468**: Build and server
- **L42484**: Browser runtime
- **L42502**: Data, jobs and storage
- **L42513**: Assets, content and translations
- **L42529**: Quality, testing and observability
- **L42542**: Browser features
- **L42561**: Standards
- **L42575**: Where each tool runs
- **L42597**: Hosts
- **L42603**: Rules for reused tools

## L42678: Roadmap and open questions
- **L42682**: Sections
- **L42693**: What ships when
- **L42789**: Known gaps
- **L42858**: Awaiting confirmation
- **L42878**: Open questions, in blocking order
- **L42900**: Known risks
- **L42973**: Settle while building
