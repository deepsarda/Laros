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
- **L10442**: Statements
- **L10810**: Patterns
- **L11032**: Errors
- **L11225**: Markup
- **L11889**: Styles
- **L12114**: Effects and contexts
- **L12556**: Modules
- **L13053**: Attributes

## L13200: API reference
- **L13208**: Sections
- **L13238**: Related topics in other tabs
- **L13250**: How to read an entry
- **L13273**: The rules every API follows
- **L13303**: One name for one concept
- **L13337**: The example app
- **L13463**: 1. Values: the built-in types and their members
- **L14075**: 2. Failures: results, errors, statuses and deadlines
- **L14347**: 3. The common modules
- **L14656**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14922**: 5. Server functions, endpoints and raw routes
- **L15558**: 6. Sign-in, providers and cookies
- **L16528**: 7. Other services: `http` and npm packages
- **L17069**: 8. Data: the database, tags and freshness
- **L17134**: 9. Live values: reads, streams and their states
- **L17220**: 10. Actions, saves and streams
- **L17925**: 11. Forms, drafts and uploads
- **L18332**: 12. Components, state and the browser
- **L18563**: 13. Pages, navigation, the head, and files
- **L19028**: 14. Markup, built-in components, bindings and styling
- **L19242**: 15. The platform: new builds, offline, workers, web push and installing
- **L19782**: 16. Observability: logs, metrics, traces and browser logs
- **L19914**: 17. Configuration, setting by setting
- **L20232**: 18. Hosts, browsers, downloads and the wire
- **L20624**: 19. Tests
- **L20813**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21278**: The names table

## L22882: The graph
- **L22899**: Sections
- **L22937**: Related topics in other tabs
- **L22952**: 1. The idea on one page
- **L23172**: 2. Words
- **L23252**: 3. Inputs and keys
- **L23405**: 4. Pages: copies and the two answers
- **L24068**: 5. Copies over time: validity and freshness
- **L24225**: 6. Where code may run: places, client files and packages
- **L24387**: 7. Reaction speed: the one measure
- **L24465**: 8. Loading ahead
- **L24559**: 9. Trips
- **L24711**: 10. Privacy: nothing of one visitor reaches another
- **L24801**: 11. Failures: where they show
- **L24937**: 12. Streams, Stop and built-in components
- **L25033**: 13. Forms, passwords and drafts
- **L25150**: 14. Offline, the service worker, push, install and workers
- **L25281**: 15. Download size, browsers and dates
- **L25401**: 16. Errors: one rule
- **L25568**: 17. Lifecycles
- **L25710**: 18. Hover, laros inspect and the build report
- **L25870**: 19. Where the graph sits in the pipeline
- **L25894**: 20. Nodes and bodies
- **L25957**: 21. Links
- **L25993**: 22. Facts
- **L26298**: 23. What links become: the mechanism table
- **L26451**: 24. Server code: the schedule
- **L26549**: 25. Building it, and keeping it current
- **L26606**: 26. The items marked later

## L26800: Compiler
- **L26806**: Sections
- **L26831**: Related topics in other tabs
- **L26843**: 1. What this tab is
- **L26876**: 2. The pipeline
- **L26932**: 3. Five details
- **L27008**: 4. Error nodes
- **L27033**: 5. The graph, as a stage
- **L27054**: 6. What the compiler reads from outside
- **L27084**: 7. Lowering and the emitters: the two output forms
- **L28126**: 8. The language server
- **L28187**: 9. Incremental builds and the 50 ms target
- **L28963**: 10. The front end
- **L29943**: 11. Type checking
- **L30740**: 12. Diagnostics
- **L31243**: 13. The fact engine
- **L32240**: 14. Keys and the route graph
- **L33154**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34208**: 16. Styles and content
- **L35098**: 17. The server runtime: how a server builds and sends a page
- **L36445**: 18. The browser runtime, and the other modules
- **L37724**: 19. The tools built on the compiler
- **L38722**: 20. The parse-back check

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
