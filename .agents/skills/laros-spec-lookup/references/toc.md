# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43627 lines). Use exact line numbers with `read_file`.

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
- **L1557**: Pages
- **L2643**: Data
- **L5511**: Delivery
- **L6021**: More features
- **L6614**: Shipping

## L7170: Language specification
- **L7178**: Sections
- **L7196**: Related topics in other tabs
- **L7211**: How to read this specification
- **L7307**: Lexical structure
- **L7978**: Types
- **L9137**: Declarations
- **L9862**: Expressions
- **L10493**: Statements
- **L10862**: Patterns
- **L11084**: Errors
- **L11278**: Markup
- **L11957**: Styles
- **L12182**: Effects and contexts
- **L12626**: Modules
- **L13094**: Attributes

## L13241: API reference
- **L13249**: Sections
- **L13279**: Related topics in other tabs
- **L13291**: How to read an entry
- **L13314**: The rules every API follows
- **L13344**: One name for one concept
- **L13378**: The example app
- **L13504**: 1. Values: the built-in types and their members
- **L14126**: 2. Failures: results, errors, statuses and deadlines
- **L14399**: 3. The common modules
- **L14709**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14978**: 5. Server functions, endpoints and raw routes
- **L15617**: 6. Sign-in, providers and cookies
- **L16587**: 7. Other services: `http` and npm packages
- **L17144**: 8. Data: the database, tags and freshness
- **L17209**: 9. Live values: reads, streams and their states
- **L17295**: 10. Actions, saves and streams
- **L18003**: 11. Forms, drafts and uploads
- **L18411**: 12. Components, state and the browser
- **L18642**: 13. Pages, navigation, the head, and files
- **L19118**: 14. Markup, built-in components, bindings and styling
- **L19332**: 15. The platform: new builds, offline, workers, web push and installing
- **L19872**: 16. Observability: logs, metrics, traces and browser logs
- **L20004**: 17. Configuration, setting by setting
- **L20322**: 18. Hosts, browsers, downloads and the wire
- **L20714**: 19. Tests
- **L20903**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21368**: The names table

## L22975: The graph
- **L22992**: Sections
- **L23030**: Related topics in other tabs
- **L23045**: 1. The idea on one page
- **L23265**: 2. Words
- **L23345**: 3. Inputs and keys
- **L23498**: 4. Pages: copies and the two answers
- **L24161**: 5. Copies over time: validity and freshness
- **L24318**: 6. Where code may run: places, client files and packages
- **L24480**: 7. Reaction speed: the one measure
- **L24558**: 8. Loading ahead
- **L24652**: 9. Trips
- **L24804**: 10. Privacy: nothing of one visitor reaches another
- **L24894**: 11. Failures: where they show
- **L25030**: 12. Streams, Stop and built-in components
- **L25126**: 13. Forms, passwords and drafts
- **L25243**: 14. Offline, the service worker, push, install and workers
- **L25374**: 15. Download size, browsers and dates
- **L25494**: 16. Errors: one rule
- **L25661**: 17. Lifecycles
- **L25803**: 18. Hover, laros inspect and the build report
- **L25963**: 19. Where the graph sits in the pipeline
- **L25987**: 20. Nodes and bodies
- **L26050**: 21. Links
- **L26086**: 22. Facts
- **L26391**: 23. What links become: the mechanism table
- **L26544**: 24. Server code: the schedule
- **L26642**: 25. Building it, and keeping it current
- **L26699**: 26. The items marked later

## L26893: Compiler
- **L26899**: Sections
- **L26924**: Related topics in other tabs
- **L26936**: 1. What this tab is
- **L26969**: 2. The pipeline
- **L27025**: 3. Five details
- **L27102**: 4. Error nodes
- **L27127**: 5. The graph, as a stage
- **L27148**: 6. What the compiler reads from outside
- **L27178**: 7. Lowering and the emitters: the two output forms
- **L28221**: 8. The language server
- **L28282**: 9. Incremental builds and the 50 ms target
- **L29057**: 10. The front end
- **L30039**: 11. Type checking
- **L30817**: 12. Diagnostics
- **L31318**: 13. The fact engine
- **L32315**: 14. Keys and the route graph
- **L33229**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34283**: 16. Styles and content
- **L35173**: 17. The server runtime: how a server builds and sends a page
- **L36520**: 18. The browser runtime, and the other modules
- **L37799**: 19. The tools built on the compiler
- **L38797**: 20. The parse-back check

## L39564: Runtime
- **L39582**: Sections
- **L39599**: Related topics in other tabs
- **L39615**: Tasks, lifetimes and modules
- **L39695**: Calls and the envelope
- **L39865**: The wire format
- **L40061**: Frames
- **L40227**: The browser runtime: attaching and updating
- **L40390**: Failures and retries
- **L40610**: Writes and idempotency
- **L40795**: The outbox
- **L40843**: Jobs
- **L40941**: Identity in the runtime
- **L41066**: The service worker and the device store
- **L41192**: The server process

## L41273: Security
- **L41279**: Sections
- **L41295**: Related topics in other tabs
- **L41308**: What it protects against
- **L41363**: Trust boundaries
- **L41417**: Providers
- **L41562**: Endpoints and authority
- **L41643**: Page gates
- **L41748**: Owners
- **L41835**: Sensitive data
- **L41921**: Requests from other sites
- **L42024**: Output and the Content Security Policy
- **L42122**: Outside services and webhooks
- **L42215**: What isn't covered yet

## L42269: Deployment
- **L42275**: Sections
- **L42289**: Related topics in other tabs
- **L42302**: What outlives a build
- **L42326**: Hosts and their places
- **L42399**: Place properties
- **L42444**: The manifest
- **L42648**: The compatibility window
- **L42876**: The update flow
- **L42883**: Stored data and time
- **L42902**: Build output
- **L42944**: The build report

## L43056: Technology we reuse
- **L43062**: What Laros builds
- **L43077**: Compiler and editor tools
- **L43106**: Build and server
- **L43122**: Browser runtime
- **L43140**: Data, jobs and storage
- **L43151**: Assets, content and translations
- **L43167**: Quality, testing and observability
- **L43180**: Browser features
- **L43199**: Standards
- **L43213**: Where each tool runs
- **L43235**: Hosts
- **L43241**: Rules for reused tools

## L43315: Roadmap and open questions
- **L43319**: Sections
- **L43330**: What ships when
- **L43426**: Known gaps
- **L43495**: Awaiting confirmation
- **L43515**: Open questions, in blocking order
- **L43537**: Known risks
- **L43610**: Settle while building
