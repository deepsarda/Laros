# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43241 lines). Use exact line numbers with `read_file`.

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
- **L1543**: Pages
- **L2628**: Data
- **L5481**: Delivery
- **L5989**: More features
- **L6576**: Shipping

## L7132: Language specification
- **L7140**: Sections
- **L7158**: Related topics in other tabs
- **L7173**: How to read this specification
- **L7267**: Lexical structure
- **L7882**: Types
- **L9012**: Declarations
- **L9705**: Expressions
- **L10316**: Statements
- **L10683**: Patterns
- **L10895**: Errors
- **L11088**: Markup
- **L11727**: Styles
- **L11952**: Effects and contexts
- **L12394**: Modules
- **L12882**: Attributes

## L13029: API reference
- **L13037**: Sections
- **L13067**: Related topics in other tabs
- **L13079**: How to read an entry
- **L13102**: The rules every API follows
- **L13132**: One name for one concept
- **L13166**: The example app
- **L13292**: 1. Values: the built-in types and their members
- **L13894**: 2. Failures: results, errors, statuses and deadlines
- **L14166**: 3. The common modules
- **L14472**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14735**: 5. Server functions, endpoints and raw routes
- **L15371**: 6. Sign-in, providers and cookies
- **L16341**: 7. Other services: `http` and npm packages
- **L16858**: 8. Data: the database, tags and freshness
- **L16923**: 9. Live values: reads, streams and their states
- **L17009**: 10. Actions, saves and streams
- **L17686**: 11. Forms, drafts and uploads
- **L18093**: 12. Components, state and the browser
- **L18324**: 13. Pages, navigation, the head, and files
- **L18789**: 14. Markup, built-in components, bindings and styling
- **L19001**: 15. The platform: new builds, offline, workers, web push and installing
- **L19531**: 16. Observability: logs, metrics, traces and browser logs
- **L19663**: 17. Configuration, setting by setting
- **L19963**: 18. Hosts, browsers, downloads and the wire
- **L20355**: 19. Tests
- **L20531**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20982**: The names table

## L22564: The graph
- **L22581**: Sections
- **L22619**: Related topics in other tabs
- **L22634**: 1. The idea on one page
- **L22854**: 2. Words
- **L22934**: 3. Inputs and keys
- **L23087**: 4. Pages: copies and the two answers
- **L23750**: 5. Copies over time: validity and freshness
- **L23907**: 6. Where code may run: places, client files and packages
- **L24069**: 7. Reaction speed: the one measure
- **L24147**: 8. Loading ahead
- **L24241**: 9. Trips
- **L24393**: 10. Privacy: nothing of one visitor reaches another
- **L24483**: 11. Failures: where they show
- **L24619**: 12. Streams, Stop and built-in components
- **L24715**: 13. Forms, passwords and drafts
- **L24832**: 14. Offline, the service worker, push, install and workers
- **L24963**: 15. Download size, browsers and dates
- **L25083**: 16. Errors: one rule
- **L25250**: 17. Lifecycles
- **L25392**: 18. Hover, laros inspect and the build report
- **L25552**: 19. Where the graph sits in the pipeline
- **L25576**: 20. Nodes and bodies
- **L25639**: 21. Links
- **L25675**: 22. Facts
- **L25980**: 23. What links become: the mechanism table
- **L26133**: 24. Server code: the schedule
- **L26231**: 25. Building it, and keeping it current
- **L26288**: 26. The items marked later

## L26482: Compiler
- **L26488**: Sections
- **L26513**: Related topics in other tabs
- **L26525**: 1. What this tab is
- **L26558**: 2. The pipeline
- **L26614**: 3. Five details
- **L26690**: 4. Error nodes
- **L26715**: 5. The graph, as a stage
- **L26736**: 6. What the compiler reads from outside
- **L26764**: 7. Lowering and the emitters: the two output forms
- **L27806**: 8. The language server
- **L27867**: 9. Incremental builds and the 50 ms target
- **L28641**: 10. The front end
- **L29611**: 11. Type checking
- **L30403**: 12. Diagnostics
- **L30888**: 13. The fact engine
- **L31885**: 14. Keys and the route graph
- **L32799**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33853**: 16. Styles and content
- **L34743**: 17. The server runtime: how a server builds and sends a page
- **L36090**: 18. The browser runtime, and the other modules
- **L37368**: 19. The tools built on the compiler
- **L38366**: 20. The parse-back check

## L39176: Runtime
- **L39194**: Sections
- **L39211**: Related topics in other tabs
- **L39227**: Tasks, lifetimes and modules
- **L39307**: Calls and the envelope
- **L39477**: The wire format
- **L39673**: Frames
- **L39839**: The browser runtime: attaching and updating
- **L40002**: Failures and retries
- **L40222**: Writes and idempotency
- **L40407**: The outbox
- **L40455**: Jobs
- **L40553**: Identity in the runtime
- **L40678**: The service worker and the device store
- **L40804**: The server process

## L40885: Security
- **L40891**: Sections
- **L40907**: Related topics in other tabs
- **L40920**: What it protects against
- **L40975**: Trust boundaries
- **L41029**: Providers
- **L41174**: Endpoints and authority
- **L41255**: Page gates
- **L41360**: Owners
- **L41447**: Sensitive data
- **L41533**: Requests from other sites
- **L41636**: Output and the Content Security Policy
- **L41734**: Outside services and webhooks
- **L41827**: What isn't covered yet

## L41881: Deployment
- **L41887**: Sections
- **L41901**: Related topics in other tabs
- **L41914**: What outlives a build
- **L41938**: Hosts and their places
- **L42011**: Place properties
- **L42056**: The manifest
- **L42260**: The compatibility window
- **L42488**: The update flow
- **L42495**: Stored data and time
- **L42514**: Build output
- **L42556**: The build report

## L42668: Technology we reuse
- **L42674**: What Laros builds
- **L42689**: Compiler and editor tools
- **L42719**: Build and server
- **L42735**: Browser runtime
- **L42753**: Data, jobs and storage
- **L42764**: Assets, content and translations
- **L42780**: Quality, testing and observability
- **L42793**: Browser features
- **L42812**: Standards
- **L42826**: Where each tool runs
- **L42848**: Hosts
- **L42854**: Rules for reused tools

## L42929: Roadmap and open questions
- **L42933**: Sections
- **L42944**: What ships when
- **L43040**: Known gaps
- **L43109**: Awaiting confirmation
- **L43129**: Open questions, in blocking order
- **L43151**: Known risks
- **L43224**: Settle while building
