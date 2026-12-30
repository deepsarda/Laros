# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43654 lines). Use exact line numbers with `read_file`.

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
- **L1572**: Pages
- **L2658**: Data
- **L5526**: Delivery
- **L6036**: More features
- **L6629**: Shipping

## L7185: Language specification
- **L7193**: Sections
- **L7211**: Related topics in other tabs
- **L7226**: How to read this specification
- **L7322**: Lexical structure
- **L7993**: Types
- **L9152**: Declarations
- **L9877**: Expressions
- **L10517**: Statements
- **L10886**: Patterns
- **L11109**: Errors
- **L11303**: Markup
- **L11982**: Styles
- **L12207**: Effects and contexts
- **L12651**: Modules
- **L13119**: Attributes

## L13266: API reference
- **L13274**: Sections
- **L13304**: Related topics in other tabs
- **L13316**: How to read an entry
- **L13339**: The rules every API follows
- **L13369**: One name for one concept
- **L13403**: The example app
- **L13529**: 1. Values: the built-in types and their members
- **L14151**: 2. Failures: results, errors, statuses and deadlines
- **L14424**: 3. The common modules
- **L14734**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15003**: 5. Server functions, endpoints and raw routes
- **L15642**: 6. Sign-in, providers and cookies
- **L16612**: 7. Other services: `http` and npm packages
- **L17169**: 8. Data: the database, tags and freshness
- **L17234**: 9. Live values: reads, streams and their states
- **L17320**: 10. Actions, saves and streams
- **L18028**: 11. Forms, drafts and uploads
- **L18436**: 12. Components, state and the browser
- **L18667**: 13. Pages, navigation, the head, and files
- **L19143**: 14. Markup, built-in components, bindings and styling
- **L19357**: 15. The platform: new builds, offline, workers, web push and installing
- **L19897**: 16. Observability: logs, metrics, traces and browser logs
- **L20029**: 17. Configuration, setting by setting
- **L20347**: 18. Hosts, browsers, downloads and the wire
- **L20739**: 19. Tests
- **L20928**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21393**: The names table

## L22999: The graph
- **L23016**: Sections
- **L23054**: Related topics in other tabs
- **L23069**: 1. The idea on one page
- **L23289**: 2. Words
- **L23369**: 3. Inputs and keys
- **L23522**: 4. Pages: copies and the two answers
- **L24185**: 5. Copies over time: validity and freshness
- **L24342**: 6. Where code may run: places, client files and packages
- **L24504**: 7. Reaction speed: the one measure
- **L24582**: 8. Loading ahead
- **L24676**: 9. Trips
- **L24828**: 10. Privacy: nothing of one visitor reaches another
- **L24918**: 11. Failures: where they show
- **L25054**: 12. Streams, Stop and built-in components
- **L25150**: 13. Forms, passwords and drafts
- **L25267**: 14. Offline, the service worker, push, install and workers
- **L25398**: 15. Download size, browsers and dates
- **L25518**: 16. Errors: one rule
- **L25685**: 17. Lifecycles
- **L25827**: 18. Hover, laros inspect and the build report
- **L25987**: 19. Where the graph sits in the pipeline
- **L26011**: 20. Nodes and bodies
- **L26074**: 21. Links
- **L26110**: 22. Facts
- **L26415**: 23. What links become: the mechanism table
- **L26568**: 24. Server code: the schedule
- **L26666**: 25. Building it, and keeping it current
- **L26723**: 26. The items marked later

## L26917: Compiler
- **L26923**: Sections
- **L26948**: Related topics in other tabs
- **L26960**: 1. What this tab is
- **L26993**: 2. The pipeline
- **L27049**: 3. Five details
- **L27126**: 4. Error nodes
- **L27151**: 5. The graph, as a stage
- **L27172**: 6. What the compiler reads from outside
- **L27202**: 7. Lowering and the emitters: the two output forms
- **L28245**: 8. The language server
- **L28306**: 9. Incremental builds and the 50 ms target
- **L29081**: 10. The front end
- **L30063**: 11. Type checking
- **L30844**: 12. Diagnostics
- **L31345**: 13. The fact engine
- **L32342**: 14. Keys and the route graph
- **L33256**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34310**: 16. Styles and content
- **L35200**: 17. The server runtime: how a server builds and sends a page
- **L36547**: 18. The browser runtime, and the other modules
- **L37826**: 19. The tools built on the compiler
- **L38824**: 20. The parse-back check

## L39591: Runtime
- **L39609**: Sections
- **L39626**: Related topics in other tabs
- **L39642**: Tasks, lifetimes and modules
- **L39722**: Calls and the envelope
- **L39892**: The wire format
- **L40088**: Frames
- **L40254**: The browser runtime: attaching and updating
- **L40417**: Failures and retries
- **L40637**: Writes and idempotency
- **L40822**: The outbox
- **L40870**: Jobs
- **L40968**: Identity in the runtime
- **L41093**: The service worker and the device store
- **L41219**: The server process

## L41300: Security
- **L41306**: Sections
- **L41322**: Related topics in other tabs
- **L41335**: What it protects against
- **L41390**: Trust boundaries
- **L41444**: Providers
- **L41589**: Endpoints and authority
- **L41670**: Page gates
- **L41775**: Owners
- **L41862**: Sensitive data
- **L41948**: Requests from other sites
- **L42051**: Output and the Content Security Policy
- **L42149**: Outside services and webhooks
- **L42242**: What isn't covered yet

## L42296: Deployment
- **L42302**: Sections
- **L42316**: Related topics in other tabs
- **L42329**: What outlives a build
- **L42353**: Hosts and their places
- **L42426**: Place properties
- **L42471**: The manifest
- **L42675**: The compatibility window
- **L42903**: The update flow
- **L42910**: Stored data and time
- **L42929**: Build output
- **L42971**: The build report

## L43083: Technology we reuse
- **L43089**: What Laros builds
- **L43104**: Compiler and editor tools
- **L43133**: Build and server
- **L43149**: Browser runtime
- **L43167**: Data, jobs and storage
- **L43178**: Assets, content and translations
- **L43194**: Quality, testing and observability
- **L43207**: Browser features
- **L43226**: Standards
- **L43240**: Where each tool runs
- **L43262**: Hosts
- **L43268**: Rules for reused tools

## L43342: Roadmap and open questions
- **L43346**: Sections
- **L43357**: What ships when
- **L43453**: Known gaps
- **L43522**: Awaiting confirmation
- **L43542**: Open questions, in blocking order
- **L43564**: Known risks
- **L43637**: Settle while building
