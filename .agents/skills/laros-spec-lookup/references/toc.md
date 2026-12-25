# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43138 lines). Use exact line numbers with `read_file`.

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
- **L7840**: Types
- **L8969**: Declarations
- **L9637**: Expressions
- **L10248**: Statements
- **L10615**: Patterns
- **L10826**: Errors
- **L11019**: Markup
- **L11646**: Styles
- **L11871**: Effects and contexts
- **L12313**: Modules
- **L12789**: Attributes

## L12936: API reference
- **L12944**: Sections
- **L12974**: Related topics in other tabs
- **L12986**: How to read an entry
- **L13009**: The rules every API follows
- **L13039**: One name for one concept
- **L13073**: The example app
- **L13199**: 1. Values: the built-in types and their members
- **L13801**: 2. Failures: results, errors, statuses and deadlines
- **L14073**: 3. The common modules
- **L14379**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14642**: 5. Server functions, endpoints and raw routes
- **L15277**: 6. Sign-in, providers and cookies
- **L16247**: 7. Other services: `http` and npm packages
- **L16764**: 8. Data: the database, tags and freshness
- **L16829**: 9. Live values: reads, streams and their states
- **L16915**: 10. Actions, saves and streams
- **L17592**: 11. Forms, drafts and uploads
- **L17999**: 12. Components, state and the browser
- **L18230**: 13. Pages, navigation, the head, and files
- **L18695**: 14. Markup, built-in components, bindings and styling
- **L18907**: 15. The platform: new builds, offline, workers, web push and installing
- **L19437**: 16. Observability: logs, metrics, traces and browser logs
- **L19569**: 17. Configuration, setting by setting
- **L19869**: 18. Hosts, browsers, downloads and the wire
- **L20261**: 19. Tests
- **L20437**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20887**: The names table

## L22469: The graph
- **L22486**: Sections
- **L22524**: Related topics in other tabs
- **L22539**: 1. The idea on one page
- **L22759**: 2. Words
- **L22839**: 3. Inputs and keys
- **L22992**: 4. Pages: copies and the two answers
- **L23655**: 5. Copies over time: validity and freshness
- **L23812**: 6. Where code may run: places, client files and packages
- **L23974**: 7. Reaction speed: the one measure
- **L24052**: 8. Loading ahead
- **L24146**: 9. Trips
- **L24298**: 10. Privacy: nothing of one visitor reaches another
- **L24388**: 11. Failures: where they show
- **L24524**: 12. Streams, Stop and built-in components
- **L24620**: 13. Forms, passwords and drafts
- **L24737**: 14. Offline, the service worker, push, install and workers
- **L24868**: 15. Download size, browsers and dates
- **L24988**: 16. Errors: one rule
- **L25155**: 17. Lifecycles
- **L25297**: 18. Hover, laros inspect and the build report
- **L25457**: 19. Where the graph sits in the pipeline
- **L25481**: 20. Nodes and bodies
- **L25544**: 21. Links
- **L25580**: 22. Facts
- **L25885**: 23. What links become: the mechanism table
- **L26038**: 24. Server code: the schedule
- **L26136**: 25. Building it, and keeping it current
- **L26193**: 26. The items marked later

## L26387: Compiler
- **L26393**: Sections
- **L26418**: Related topics in other tabs
- **L26430**: 1. What this tab is
- **L26463**: 2. The pipeline
- **L26519**: 3. Five details
- **L26595**: 4. Error nodes
- **L26620**: 5. The graph, as a stage
- **L26641**: 6. What the compiler reads from outside
- **L26669**: 7. Lowering and the emitters: the two output forms
- **L27711**: 8. The language server
- **L27772**: 9. Incremental builds and the 50 ms target
- **L28546**: 10. The front end
- **L29511**: 11. Type checking
- **L30303**: 12. Diagnostics
- **L30785**: 13. The fact engine
- **L31782**: 14. Keys and the route graph
- **L32696**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33750**: 16. Styles and content
- **L34640**: 17. The server runtime: how a server builds and sends a page
- **L35987**: 18. The browser runtime, and the other modules
- **L37265**: 19. The tools built on the compiler
- **L38263**: 20. The parse-back check

## L39073: Runtime
- **L39091**: Sections
- **L39108**: Related topics in other tabs
- **L39124**: Tasks, lifetimes and modules
- **L39204**: Calls and the envelope
- **L39374**: The wire format
- **L39570**: Frames
- **L39736**: The browser runtime: attaching and updating
- **L39899**: Failures and retries
- **L40119**: Writes and idempotency
- **L40304**: The outbox
- **L40352**: Jobs
- **L40450**: Identity in the runtime
- **L40575**: The service worker and the device store
- **L40701**: The server process

## L40782: Security
- **L40788**: Sections
- **L40804**: Related topics in other tabs
- **L40817**: What it protects against
- **L40872**: Trust boundaries
- **L40926**: Providers
- **L41071**: Endpoints and authority
- **L41152**: Page gates
- **L41257**: Owners
- **L41344**: Sensitive data
- **L41430**: Requests from other sites
- **L41533**: Output and the Content Security Policy
- **L41631**: Outside services and webhooks
- **L41724**: What isn't covered yet

## L41778: Deployment
- **L41784**: Sections
- **L41798**: Related topics in other tabs
- **L41811**: What outlives a build
- **L41835**: Hosts and their places
- **L41908**: Place properties
- **L41953**: The manifest
- **L42157**: The compatibility window
- **L42385**: The update flow
- **L42392**: Stored data and time
- **L42411**: Build output
- **L42453**: The build report

## L42565: Technology we reuse
- **L42571**: What Laros builds
- **L42586**: Compiler and editor tools
- **L42616**: Build and server
- **L42632**: Browser runtime
- **L42650**: Data, jobs and storage
- **L42661**: Assets, content and translations
- **L42677**: Quality, testing and observability
- **L42690**: Browser features
- **L42709**: Standards
- **L42723**: Where each tool runs
- **L42745**: Hosts
- **L42751**: Rules for reused tools

## L42826: Roadmap and open questions
- **L42830**: Sections
- **L42841**: What ships when
- **L42937**: Known gaps
- **L43006**: Awaiting confirmation
- **L43026**: Open questions, in blocking order
- **L43048**: Known risks
- **L43121**: Settle while building
