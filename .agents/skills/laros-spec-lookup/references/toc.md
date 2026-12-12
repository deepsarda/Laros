# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42625 lines). Use exact line numbers with `read_file`.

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
- **L2615**: Data
- **L5468**: Delivery
- **L5976**: More features
- **L6563**: Shipping

## L7119: Language specification
- **L7127**: Sections
- **L7145**: Related topics in other tabs
- **L7160**: How to read this specification
- **L7254**: Lexical structure
- **L7768**: Types
- **L8885**: Declarations
- **L9443**: Expressions
- **L10021**: Statements
- **L10347**: Patterns
- **L10558**: Errors
- **L10751**: Markup
- **L11302**: Styles
- **L11527**: Effects and contexts
- **L11969**: Modules
- **L12386**: Attributes

## L12533: API reference
- **L12541**: Sections
- **L12571**: Related topics in other tabs
- **L12583**: How to read an entry
- **L12606**: The rules every API follows
- **L12636**: One name for one concept
- **L12670**: The example app
- **L12796**: 1. Values: the built-in types and their members
- **L13398**: 2. Failures: results, errors, statuses and deadlines
- **L13666**: 3. The common modules
- **L13928**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14191**: 5. Server functions, endpoints and raw routes
- **L14825**: 6. Sign-in, providers and cookies
- **L15795**: 7. Other services: `http` and npm packages
- **L16312**: 8. Data: the database, tags and freshness
- **L16377**: 9. Live values: reads, streams and their states
- **L16463**: 10. Actions, saves and streams
- **L17140**: 11. Forms, drafts and uploads
- **L17547**: 12. Components, state and the browser
- **L17778**: 13. Pages, navigation, the head, and files
- **L18243**: 14. Markup, built-in components, bindings and styling
- **L18455**: 15. The platform: new builds, offline, workers, web push and installing
- **L18985**: 16. Observability: logs, metrics, traces and browser logs
- **L19117**: 17. Configuration, setting by setting
- **L19417**: 18. Hosts, browsers, downloads and the wire
- **L19809**: 19. Tests
- **L19985**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20433**: The names table

## L22014: The graph
- **L22031**: Sections
- **L22069**: Related topics in other tabs
- **L22084**: 1. The idea on one page
- **L22304**: 2. Words
- **L22384**: 3. Inputs and keys
- **L22537**: 4. Pages: copies and the two answers
- **L23200**: 5. Copies over time: validity and freshness
- **L23357**: 6. Where code may run: places, client files and packages
- **L23519**: 7. Reaction speed: the one measure
- **L23597**: 8. Loading ahead
- **L23691**: 9. Trips
- **L23843**: 10. Privacy: nothing of one visitor reaches another
- **L23933**: 11. Failures: where they show
- **L24069**: 12. Streams, Stop and built-in components
- **L24162**: 13. Forms, passwords and drafts
- **L24279**: 14. Offline, the service worker, push, install and workers
- **L24410**: 15. Download size, browsers and dates
- **L24530**: 16. Errors: one rule
- **L24697**: 17. Lifecycles
- **L24839**: 18. Hover, laros inspect and the build report
- **L24999**: 19. Where the graph sits in the pipeline
- **L25023**: 20. Nodes and bodies
- **L25086**: 21. Links
- **L25122**: 22. Facts
- **L25427**: 23. What links become: the mechanism table
- **L25580**: 24. Server code: the schedule
- **L25678**: 25. Building it, and keeping it current
- **L25735**: 26. The items marked later

## L25929: Compiler
- **L25935**: Sections
- **L25960**: Related topics in other tabs
- **L25972**: 1. What this tab is
- **L26005**: 2. The pipeline
- **L26061**: 3. Five details
- **L26137**: 4. Error nodes
- **L26162**: 5. The graph, as a stage
- **L26183**: 6. What the compiler reads from outside
- **L26211**: 7. Lowering and the emitters: the two output forms
- **L27253**: 8. The language server
- **L27314**: 9. Incremental builds and the 50 ms target
- **L28087**: 10. The front end
- **L29008**: 11. Type checking
- **L29799**: 12. Diagnostics
- **L30270**: 13. The fact engine
- **L31267**: 14. Keys and the route graph
- **L32181**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33235**: 16. Styles and content
- **L34125**: 17. The server runtime: how a server builds and sends a page
- **L35472**: 18. The browser runtime, and the other modules
- **L36750**: 19. The tools built on the compiler
- **L37748**: 20. The parse-back check

## L38558: Runtime
- **L38576**: Sections
- **L38593**: Related topics in other tabs
- **L38609**: Tasks, lifetimes and modules
- **L38689**: Calls and the envelope
- **L38859**: The wire format
- **L39055**: Frames
- **L39221**: The browser runtime: attaching and updating
- **L39384**: Failures and retries
- **L39604**: Writes and idempotency
- **L39789**: The outbox
- **L39837**: Jobs
- **L39935**: Identity in the runtime
- **L40060**: The service worker and the device store
- **L40186**: The server process

## L40267: Security
- **L40273**: Sections
- **L40289**: Related topics in other tabs
- **L40302**: What it protects against
- **L40357**: Trust boundaries
- **L40411**: Providers
- **L40556**: Endpoints and authority
- **L40637**: Page gates
- **L40742**: Owners
- **L40829**: Sensitive data
- **L40915**: Requests from other sites
- **L41018**: Output and the Content Security Policy
- **L41116**: Outside services and webhooks
- **L41209**: What isn't covered yet

## L41263: Deployment
- **L41269**: Sections
- **L41283**: Related topics in other tabs
- **L41296**: What outlives a build
- **L41320**: Hosts and their places
- **L41393**: Place properties
- **L41438**: The manifest
- **L41642**: The compatibility window
- **L41870**: The update flow
- **L41877**: Stored data and time
- **L41896**: Build output
- **L41938**: The build report

## L42050: Technology we reuse
- **L42056**: What Laros builds
- **L42071**: Compiler and editor tools
- **L42102**: Build and server
- **L42118**: Browser runtime
- **L42136**: Data, jobs and storage
- **L42147**: Assets, content and translations
- **L42163**: Quality, testing and observability
- **L42176**: Browser features
- **L42195**: Standards
- **L42209**: Where each tool runs
- **L42231**: Hosts
- **L42237**: Rules for reused tools

## L42313: Roadmap and open questions
- **L42317**: Sections
- **L42328**: What ships when
- **L42424**: Known gaps
- **L42493**: Awaiting confirmation
- **L42513**: Open questions, in blocking order
- **L42535**: Known risks
- **L42608**: Settle while building
