# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43406 lines). Use exact line numbers with `read_file`.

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
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9087**: Declarations
- **L9806**: Expressions
- **L10417**: Statements
- **L10785**: Patterns
- **L10997**: Errors
- **L11190**: Markup
- **L11853**: Styles
- **L12078**: Effects and contexts
- **L12520**: Modules
- **L13016**: Attributes

## L13163: API reference
- **L13171**: Sections
- **L13201**: Related topics in other tabs
- **L13213**: How to read an entry
- **L13236**: The rules every API follows
- **L13266**: One name for one concept
- **L13300**: The example app
- **L13426**: 1. Values: the built-in types and their members
- **L14028**: 2. Failures: results, errors, statuses and deadlines
- **L14300**: 3. The common modules
- **L14608**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14874**: 5. Server functions, endpoints and raw routes
- **L15510**: 6. Sign-in, providers and cookies
- **L16480**: 7. Other services: `http` and npm packages
- **L16997**: 8. Data: the database, tags and freshness
- **L17062**: 9. Live values: reads, streams and their states
- **L17148**: 10. Actions, saves and streams
- **L17825**: 11. Forms, drafts and uploads
- **L18232**: 12. Components, state and the browser
- **L18463**: 13. Pages, navigation, the head, and files
- **L18928**: 14. Markup, built-in components, bindings and styling
- **L19140**: 15. The platform: new builds, offline, workers, web push and installing
- **L19670**: 16. Observability: logs, metrics, traces and browser logs
- **L19802**: 17. Configuration, setting by setting
- **L20102**: 18. Hosts, browsers, downloads and the wire
- **L20494**: 19. Tests
- **L20670**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21121**: The names table

## L22703: The graph
- **L22720**: Sections
- **L22758**: Related topics in other tabs
- **L22773**: 1. The idea on one page
- **L22993**: 2. Words
- **L23073**: 3. Inputs and keys
- **L23226**: 4. Pages: copies and the two answers
- **L23889**: 5. Copies over time: validity and freshness
- **L24046**: 6. Where code may run: places, client files and packages
- **L24208**: 7. Reaction speed: the one measure
- **L24286**: 8. Loading ahead
- **L24380**: 9. Trips
- **L24532**: 10. Privacy: nothing of one visitor reaches another
- **L24622**: 11. Failures: where they show
- **L24758**: 12. Streams, Stop and built-in components
- **L24854**: 13. Forms, passwords and drafts
- **L24971**: 14. Offline, the service worker, push, install and workers
- **L25102**: 15. Download size, browsers and dates
- **L25222**: 16. Errors: one rule
- **L25389**: 17. Lifecycles
- **L25531**: 18. Hover, laros inspect and the build report
- **L25691**: 19. Where the graph sits in the pipeline
- **L25715**: 20. Nodes and bodies
- **L25778**: 21. Links
- **L25814**: 22. Facts
- **L26119**: 23. What links become: the mechanism table
- **L26272**: 24. Server code: the schedule
- **L26370**: 25. Building it, and keeping it current
- **L26427**: 26. The items marked later

## L26621: Compiler
- **L26627**: Sections
- **L26652**: Related topics in other tabs
- **L26664**: 1. What this tab is
- **L26697**: 2. The pipeline
- **L26753**: 3. Five details
- **L26829**: 4. Error nodes
- **L26854**: 5. The graph, as a stage
- **L26875**: 6. What the compiler reads from outside
- **L26903**: 7. Lowering and the emitters: the two output forms
- **L27945**: 8. The language server
- **L28006**: 9. Incremental builds and the 50 ms target
- **L28782**: 10. The front end
- **L29761**: 11. Type checking
- **L30553**: 12. Diagnostics
- **L31056**: 13. The fact engine
- **L32053**: 14. Keys and the route graph
- **L32967**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34021**: 16. Styles and content
- **L34911**: 17. The server runtime: how a server builds and sends a page
- **L36258**: 18. The browser runtime, and the other modules
- **L37536**: 19. The tools built on the compiler
- **L38531**: 20. The parse-back check

## L39341: Runtime
- **L39359**: Sections
- **L39376**: Related topics in other tabs
- **L39392**: Tasks, lifetimes and modules
- **L39472**: Calls and the envelope
- **L39642**: The wire format
- **L39838**: Frames
- **L40004**: The browser runtime: attaching and updating
- **L40167**: Failures and retries
- **L40387**: Writes and idempotency
- **L40572**: The outbox
- **L40620**: Jobs
- **L40718**: Identity in the runtime
- **L40843**: The service worker and the device store
- **L40969**: The server process

## L41050: Security
- **L41056**: Sections
- **L41072**: Related topics in other tabs
- **L41085**: What it protects against
- **L41140**: Trust boundaries
- **L41194**: Providers
- **L41339**: Endpoints and authority
- **L41420**: Page gates
- **L41525**: Owners
- **L41612**: Sensitive data
- **L41698**: Requests from other sites
- **L41801**: Output and the Content Security Policy
- **L41899**: Outside services and webhooks
- **L41992**: What isn't covered yet

## L42046: Deployment
- **L42052**: Sections
- **L42066**: Related topics in other tabs
- **L42079**: What outlives a build
- **L42103**: Hosts and their places
- **L42176**: Place properties
- **L42221**: The manifest
- **L42425**: The compatibility window
- **L42653**: The update flow
- **L42660**: Stored data and time
- **L42679**: Build output
- **L42721**: The build report

## L42833: Technology we reuse
- **L42839**: What Laros builds
- **L42854**: Compiler and editor tools
- **L42884**: Build and server
- **L42900**: Browser runtime
- **L42918**: Data, jobs and storage
- **L42929**: Assets, content and translations
- **L42945**: Quality, testing and observability
- **L42958**: Browser features
- **L42977**: Standards
- **L42991**: Where each tool runs
- **L43013**: Hosts
- **L43019**: Rules for reused tools

## L43094: Roadmap and open questions
- **L43098**: Sections
- **L43109**: What ships when
- **L43205**: Known gaps
- **L43274**: Awaiting confirmation
- **L43294**: Open questions, in blocking order
- **L43316**: Known risks
- **L43389**: Settle while building
