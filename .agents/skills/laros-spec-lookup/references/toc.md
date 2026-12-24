# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43009 lines). Use exact line numbers with `read_file`.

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
- **L7813**: Types
- **L8941**: Declarations
- **L9606**: Expressions
- **L10216**: Statements
- **L10581**: Patterns
- **L10792**: Errors
- **L10985**: Markup
- **L11591**: Styles
- **L11816**: Effects and contexts
- **L12258**: Modules
- **L12697**: Attributes

## L12844: API reference
- **L12852**: Sections
- **L12882**: Related topics in other tabs
- **L12894**: How to read an entry
- **L12917**: The rules every API follows
- **L12947**: One name for one concept
- **L12981**: The example app
- **L13107**: 1. Values: the built-in types and their members
- **L13709**: 2. Failures: results, errors, statuses and deadlines
- **L13981**: 3. The common modules
- **L14265**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14528**: 5. Server functions, endpoints and raw routes
- **L15162**: 6. Sign-in, providers and cookies
- **L16132**: 7. Other services: `http` and npm packages
- **L16649**: 8. Data: the database, tags and freshness
- **L16714**: 9. Live values: reads, streams and their states
- **L16800**: 10. Actions, saves and streams
- **L17477**: 11. Forms, drafts and uploads
- **L17884**: 12. Components, state and the browser
- **L18115**: 13. Pages, navigation, the head, and files
- **L18580**: 14. Markup, built-in components, bindings and styling
- **L18792**: 15. The platform: new builds, offline, workers, web push and installing
- **L19322**: 16. Observability: logs, metrics, traces and browser logs
- **L19454**: 17. Configuration, setting by setting
- **L19754**: 18. Hosts, browsers, downloads and the wire
- **L20146**: 19. Tests
- **L20322**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20770**: The names table

## L22352: The graph
- **L22369**: Sections
- **L22407**: Related topics in other tabs
- **L22422**: 1. The idea on one page
- **L22642**: 2. Words
- **L22722**: 3. Inputs and keys
- **L22875**: 4. Pages: copies and the two answers
- **L23538**: 5. Copies over time: validity and freshness
- **L23695**: 6. Where code may run: places, client files and packages
- **L23857**: 7. Reaction speed: the one measure
- **L23935**: 8. Loading ahead
- **L24029**: 9. Trips
- **L24181**: 10. Privacy: nothing of one visitor reaches another
- **L24271**: 11. Failures: where they show
- **L24407**: 12. Streams, Stop and built-in components
- **L24503**: 13. Forms, passwords and drafts
- **L24620**: 14. Offline, the service worker, push, install and workers
- **L24751**: 15. Download size, browsers and dates
- **L24871**: 16. Errors: one rule
- **L25038**: 17. Lifecycles
- **L25180**: 18. Hover, laros inspect and the build report
- **L25340**: 19. Where the graph sits in the pipeline
- **L25364**: 20. Nodes and bodies
- **L25427**: 21. Links
- **L25463**: 22. Facts
- **L25768**: 23. What links become: the mechanism table
- **L25921**: 24. Server code: the schedule
- **L26019**: 25. Building it, and keeping it current
- **L26076**: 26. The items marked later

## L26270: Compiler
- **L26276**: Sections
- **L26301**: Related topics in other tabs
- **L26313**: 1. What this tab is
- **L26346**: 2. The pipeline
- **L26402**: 3. Five details
- **L26478**: 4. Error nodes
- **L26503**: 5. The graph, as a stage
- **L26524**: 6. What the compiler reads from outside
- **L26552**: 7. Lowering and the emitters: the two output forms
- **L27594**: 8. The language server
- **L27655**: 9. Incremental builds and the 50 ms target
- **L28429**: 10. The front end
- **L29387**: 11. Type checking
- **L30178**: 12. Diagnostics
- **L30656**: 13. The fact engine
- **L31653**: 14. Keys and the route graph
- **L32567**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33621**: 16. Styles and content
- **L34511**: 17. The server runtime: how a server builds and sends a page
- **L35858**: 18. The browser runtime, and the other modules
- **L37136**: 19. The tools built on the compiler
- **L38134**: 20. The parse-back check

## L38944: Runtime
- **L38962**: Sections
- **L38979**: Related topics in other tabs
- **L38995**: Tasks, lifetimes and modules
- **L39075**: Calls and the envelope
- **L39245**: The wire format
- **L39441**: Frames
- **L39607**: The browser runtime: attaching and updating
- **L39770**: Failures and retries
- **L39990**: Writes and idempotency
- **L40175**: The outbox
- **L40223**: Jobs
- **L40321**: Identity in the runtime
- **L40446**: The service worker and the device store
- **L40572**: The server process

## L40653: Security
- **L40659**: Sections
- **L40675**: Related topics in other tabs
- **L40688**: What it protects against
- **L40743**: Trust boundaries
- **L40797**: Providers
- **L40942**: Endpoints and authority
- **L41023**: Page gates
- **L41128**: Owners
- **L41215**: Sensitive data
- **L41301**: Requests from other sites
- **L41404**: Output and the Content Security Policy
- **L41502**: Outside services and webhooks
- **L41595**: What isn't covered yet

## L41649: Deployment
- **L41655**: Sections
- **L41669**: Related topics in other tabs
- **L41682**: What outlives a build
- **L41706**: Hosts and their places
- **L41779**: Place properties
- **L41824**: The manifest
- **L42028**: The compatibility window
- **L42256**: The update flow
- **L42263**: Stored data and time
- **L42282**: Build output
- **L42324**: The build report

## L42436: Technology we reuse
- **L42442**: What Laros builds
- **L42457**: Compiler and editor tools
- **L42487**: Build and server
- **L42503**: Browser runtime
- **L42521**: Data, jobs and storage
- **L42532**: Assets, content and translations
- **L42548**: Quality, testing and observability
- **L42561**: Browser features
- **L42580**: Standards
- **L42594**: Where each tool runs
- **L42616**: Hosts
- **L42622**: Rules for reused tools

## L42697: Roadmap and open questions
- **L42701**: Sections
- **L42712**: What ships when
- **L42808**: Known gaps
- **L42877**: Awaiting confirmation
- **L42897**: Open questions, in blocking order
- **L42919**: Known risks
- **L42992**: Settle while building
