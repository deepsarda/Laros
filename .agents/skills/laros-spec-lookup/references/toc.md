# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43326 lines). Use exact line numbers with `read_file`.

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
- **L7269**: Lexical structure
- **L7936**: Types
- **L9067**: Declarations
- **L9783**: Expressions
- **L10393**: Statements
- **L10758**: Patterns
- **L10970**: Errors
- **L11163**: Markup
- **L11802**: Styles
- **L12027**: Effects and contexts
- **L12469**: Modules
- **L12964**: Attributes

## L13111: API reference
- **L13119**: Sections
- **L13149**: Related topics in other tabs
- **L13161**: How to read an entry
- **L13184**: The rules every API follows
- **L13214**: One name for one concept
- **L13248**: The example app
- **L13374**: 1. Values: the built-in types and their members
- **L13976**: 2. Failures: results, errors, statuses and deadlines
- **L14248**: 3. The common modules
- **L14556**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14819**: 5. Server functions, endpoints and raw routes
- **L15455**: 6. Sign-in, providers and cookies
- **L16425**: 7. Other services: `http` and npm packages
- **L16942**: 8. Data: the database, tags and freshness
- **L17007**: 9. Live values: reads, streams and their states
- **L17093**: 10. Actions, saves and streams
- **L17770**: 11. Forms, drafts and uploads
- **L18177**: 12. Components, state and the browser
- **L18408**: 13. Pages, navigation, the head, and files
- **L18873**: 14. Markup, built-in components, bindings and styling
- **L19085**: 15. The platform: new builds, offline, workers, web push and installing
- **L19615**: 16. Observability: logs, metrics, traces and browser logs
- **L19747**: 17. Configuration, setting by setting
- **L20047**: 18. Hosts, browsers, downloads and the wire
- **L20439**: 19. Tests
- **L20615**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21066**: The names table

## L22648: The graph
- **L22665**: Sections
- **L22703**: Related topics in other tabs
- **L22718**: 1. The idea on one page
- **L22938**: 2. Words
- **L23018**: 3. Inputs and keys
- **L23171**: 4. Pages: copies and the two answers
- **L23834**: 5. Copies over time: validity and freshness
- **L23991**: 6. Where code may run: places, client files and packages
- **L24153**: 7. Reaction speed: the one measure
- **L24231**: 8. Loading ahead
- **L24325**: 9. Trips
- **L24477**: 10. Privacy: nothing of one visitor reaches another
- **L24567**: 11. Failures: where they show
- **L24703**: 12. Streams, Stop and built-in components
- **L24799**: 13. Forms, passwords and drafts
- **L24916**: 14. Offline, the service worker, push, install and workers
- **L25047**: 15. Download size, browsers and dates
- **L25167**: 16. Errors: one rule
- **L25334**: 17. Lifecycles
- **L25476**: 18. Hover, laros inspect and the build report
- **L25636**: 19. Where the graph sits in the pipeline
- **L25660**: 20. Nodes and bodies
- **L25723**: 21. Links
- **L25759**: 22. Facts
- **L26064**: 23. What links become: the mechanism table
- **L26217**: 24. Server code: the schedule
- **L26315**: 25. Building it, and keeping it current
- **L26372**: 26. The items marked later

## L26566: Compiler
- **L26572**: Sections
- **L26597**: Related topics in other tabs
- **L26609**: 1. What this tab is
- **L26642**: 2. The pipeline
- **L26698**: 3. Five details
- **L26774**: 4. Error nodes
- **L26799**: 5. The graph, as a stage
- **L26820**: 6. What the compiler reads from outside
- **L26848**: 7. Lowering and the emitters: the two output forms
- **L27890**: 8. The language server
- **L27951**: 9. Incremental builds and the 50 ms target
- **L28725**: 10. The front end
- **L29696**: 11. Type checking
- **L30488**: 12. Diagnostics
- **L30973**: 13. The fact engine
- **L31970**: 14. Keys and the route graph
- **L32884**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33938**: 16. Styles and content
- **L34828**: 17. The server runtime: how a server builds and sends a page
- **L36175**: 18. The browser runtime, and the other modules
- **L37453**: 19. The tools built on the compiler
- **L38451**: 20. The parse-back check

## L39261: Runtime
- **L39279**: Sections
- **L39296**: Related topics in other tabs
- **L39312**: Tasks, lifetimes and modules
- **L39392**: Calls and the envelope
- **L39562**: The wire format
- **L39758**: Frames
- **L39924**: The browser runtime: attaching and updating
- **L40087**: Failures and retries
- **L40307**: Writes and idempotency
- **L40492**: The outbox
- **L40540**: Jobs
- **L40638**: Identity in the runtime
- **L40763**: The service worker and the device store
- **L40889**: The server process

## L40970: Security
- **L40976**: Sections
- **L40992**: Related topics in other tabs
- **L41005**: What it protects against
- **L41060**: Trust boundaries
- **L41114**: Providers
- **L41259**: Endpoints and authority
- **L41340**: Page gates
- **L41445**: Owners
- **L41532**: Sensitive data
- **L41618**: Requests from other sites
- **L41721**: Output and the Content Security Policy
- **L41819**: Outside services and webhooks
- **L41912**: What isn't covered yet

## L41966: Deployment
- **L41972**: Sections
- **L41986**: Related topics in other tabs
- **L41999**: What outlives a build
- **L42023**: Hosts and their places
- **L42096**: Place properties
- **L42141**: The manifest
- **L42345**: The compatibility window
- **L42573**: The update flow
- **L42580**: Stored data and time
- **L42599**: Build output
- **L42641**: The build report

## L42753: Technology we reuse
- **L42759**: What Laros builds
- **L42774**: Compiler and editor tools
- **L42804**: Build and server
- **L42820**: Browser runtime
- **L42838**: Data, jobs and storage
- **L42849**: Assets, content and translations
- **L42865**: Quality, testing and observability
- **L42878**: Browser features
- **L42897**: Standards
- **L42911**: Where each tool runs
- **L42933**: Hosts
- **L42939**: Rules for reused tools

## L43014: Roadmap and open questions
- **L43018**: Sections
- **L43029**: What ships when
- **L43125**: Known gaps
- **L43194**: Awaiting confirmation
- **L43214**: Open questions, in blocking order
- **L43236**: Known risks
- **L43309**: Settle while building
