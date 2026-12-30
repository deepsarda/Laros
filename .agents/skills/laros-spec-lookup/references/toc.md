# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43595 lines). Use exact line numbers with `read_file`.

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
- **L9840**: Expressions
- **L10471**: Statements
- **L10840**: Patterns
- **L11062**: Errors
- **L11256**: Markup
- **L11932**: Styles
- **L12157**: Effects and contexts
- **L12601**: Modules
- **L13069**: Attributes

## L13216: API reference
- **L13224**: Sections
- **L13254**: Related topics in other tabs
- **L13266**: How to read an entry
- **L13289**: The rules every API follows
- **L13319**: One name for one concept
- **L13353**: The example app
- **L13479**: 1. Values: the built-in types and their members
- **L14101**: 2. Failures: results, errors, statuses and deadlines
- **L14373**: 3. The common modules
- **L14683**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14952**: 5. Server functions, endpoints and raw routes
- **L15591**: 6. Sign-in, providers and cookies
- **L16561**: 7. Other services: `http` and npm packages
- **L17116**: 8. Data: the database, tags and freshness
- **L17181**: 9. Live values: reads, streams and their states
- **L17267**: 10. Actions, saves and streams
- **L17975**: 11. Forms, drafts and uploads
- **L18383**: 12. Components, state and the browser
- **L18614**: 13. Pages, navigation, the head, and files
- **L19090**: 14. Markup, built-in components, bindings and styling
- **L19304**: 15. The platform: new builds, offline, workers, web push and installing
- **L19844**: 16. Observability: logs, metrics, traces and browser logs
- **L19976**: 17. Configuration, setting by setting
- **L20294**: 18. Hosts, browsers, downloads and the wire
- **L20686**: 19. Tests
- **L20875**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21340**: The names table

## L22947: The graph
- **L22964**: Sections
- **L23002**: Related topics in other tabs
- **L23017**: 1. The idea on one page
- **L23237**: 2. Words
- **L23317**: 3. Inputs and keys
- **L23470**: 4. Pages: copies and the two answers
- **L24133**: 5. Copies over time: validity and freshness
- **L24290**: 6. Where code may run: places, client files and packages
- **L24452**: 7. Reaction speed: the one measure
- **L24530**: 8. Loading ahead
- **L24624**: 9. Trips
- **L24776**: 10. Privacy: nothing of one visitor reaches another
- **L24866**: 11. Failures: where they show
- **L25002**: 12. Streams, Stop and built-in components
- **L25098**: 13. Forms, passwords and drafts
- **L25215**: 14. Offline, the service worker, push, install and workers
- **L25346**: 15. Download size, browsers and dates
- **L25466**: 16. Errors: one rule
- **L25633**: 17. Lifecycles
- **L25775**: 18. Hover, laros inspect and the build report
- **L25935**: 19. Where the graph sits in the pipeline
- **L25959**: 20. Nodes and bodies
- **L26022**: 21. Links
- **L26058**: 22. Facts
- **L26363**: 23. What links become: the mechanism table
- **L26516**: 24. Server code: the schedule
- **L26614**: 25. Building it, and keeping it current
- **L26671**: 26. The items marked later

## L26865: Compiler
- **L26871**: Sections
- **L26896**: Related topics in other tabs
- **L26908**: 1. What this tab is
- **L26941**: 2. The pipeline
- **L26997**: 3. Five details
- **L27074**: 4. Error nodes
- **L27099**: 5. The graph, as a stage
- **L27120**: 6. What the compiler reads from outside
- **L27150**: 7. Lowering and the emitters: the two output forms
- **L28192**: 8. The language server
- **L28253**: 9. Incremental builds and the 50 ms target
- **L29028**: 10. The front end
- **L30010**: 11. Type checking
- **L30785**: 12. Diagnostics
- **L31286**: 13. The fact engine
- **L32283**: 14. Keys and the route graph
- **L33197**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34251**: 16. Styles and content
- **L35141**: 17. The server runtime: how a server builds and sends a page
- **L36488**: 18. The browser runtime, and the other modules
- **L37767**: 19. The tools built on the compiler
- **L38765**: 20. The parse-back check

## L39532: Runtime
- **L39550**: Sections
- **L39567**: Related topics in other tabs
- **L39583**: Tasks, lifetimes and modules
- **L39663**: Calls and the envelope
- **L39833**: The wire format
- **L40029**: Frames
- **L40195**: The browser runtime: attaching and updating
- **L40358**: Failures and retries
- **L40578**: Writes and idempotency
- **L40763**: The outbox
- **L40811**: Jobs
- **L40909**: Identity in the runtime
- **L41034**: The service worker and the device store
- **L41160**: The server process

## L41241: Security
- **L41247**: Sections
- **L41263**: Related topics in other tabs
- **L41276**: What it protects against
- **L41331**: Trust boundaries
- **L41385**: Providers
- **L41530**: Endpoints and authority
- **L41611**: Page gates
- **L41716**: Owners
- **L41803**: Sensitive data
- **L41889**: Requests from other sites
- **L41992**: Output and the Content Security Policy
- **L42090**: Outside services and webhooks
- **L42183**: What isn't covered yet

## L42237: Deployment
- **L42243**: Sections
- **L42257**: Related topics in other tabs
- **L42270**: What outlives a build
- **L42294**: Hosts and their places
- **L42367**: Place properties
- **L42412**: The manifest
- **L42616**: The compatibility window
- **L42844**: The update flow
- **L42851**: Stored data and time
- **L42870**: Build output
- **L42912**: The build report

## L43024: Technology we reuse
- **L43030**: What Laros builds
- **L43045**: Compiler and editor tools
- **L43074**: Build and server
- **L43090**: Browser runtime
- **L43108**: Data, jobs and storage
- **L43119**: Assets, content and translations
- **L43135**: Quality, testing and observability
- **L43148**: Browser features
- **L43167**: Standards
- **L43181**: Where each tool runs
- **L43203**: Hosts
- **L43209**: Rules for reused tools

## L43283: Roadmap and open questions
- **L43287**: Sections
- **L43298**: What ships when
- **L43394**: Known gaps
- **L43463**: Awaiting confirmation
- **L43483**: Open questions, in blocking order
- **L43505**: Known risks
- **L43578**: Settle while building
