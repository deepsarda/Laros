# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43536 lines). Use exact line numbers with `read_file`.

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
- **L13052**: Attributes

## L13199: API reference
- **L13207**: Sections
- **L13237**: Related topics in other tabs
- **L13249**: How to read an entry
- **L13272**: The rules every API follows
- **L13302**: One name for one concept
- **L13336**: The example app
- **L13462**: 1. Values: the built-in types and their members
- **L14066**: 2. Failures: results, errors, statuses and deadlines
- **L14338**: 3. The common modules
- **L14647**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14913**: 5. Server functions, endpoints and raw routes
- **L15549**: 6. Sign-in, providers and cookies
- **L16519**: 7. Other services: `http` and npm packages
- **L17058**: 8. Data: the database, tags and freshness
- **L17123**: 9. Live values: reads, streams and their states
- **L17209**: 10. Actions, saves and streams
- **L17902**: 11. Forms, drafts and uploads
- **L18309**: 12. Components, state and the browser
- **L18540**: 13. Pages, navigation, the head, and files
- **L19005**: 14. Markup, built-in components, bindings and styling
- **L19219**: 15. The platform: new builds, offline, workers, web push and installing
- **L19749**: 16. Observability: logs, metrics, traces and browser logs
- **L19881**: 17. Configuration, setting by setting
- **L20195**: 18. Hosts, browsers, downloads and the wire
- **L20587**: 19. Tests
- **L20763**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21228**: The names table

## L22824: The graph
- **L22841**: Sections
- **L22879**: Related topics in other tabs
- **L22894**: 1. The idea on one page
- **L23114**: 2. Words
- **L23194**: 3. Inputs and keys
- **L23347**: 4. Pages: copies and the two answers
- **L24010**: 5. Copies over time: validity and freshness
- **L24167**: 6. Where code may run: places, client files and packages
- **L24329**: 7. Reaction speed: the one measure
- **L24407**: 8. Loading ahead
- **L24501**: 9. Trips
- **L24653**: 10. Privacy: nothing of one visitor reaches another
- **L24743**: 11. Failures: where they show
- **L24879**: 12. Streams, Stop and built-in components
- **L24975**: 13. Forms, passwords and drafts
- **L25092**: 14. Offline, the service worker, push, install and workers
- **L25223**: 15. Download size, browsers and dates
- **L25343**: 16. Errors: one rule
- **L25510**: 17. Lifecycles
- **L25652**: 18. Hover, laros inspect and the build report
- **L25812**: 19. Where the graph sits in the pipeline
- **L25836**: 20. Nodes and bodies
- **L25899**: 21. Links
- **L25935**: 22. Facts
- **L26240**: 23. What links become: the mechanism table
- **L26393**: 24. Server code: the schedule
- **L26491**: 25. Building it, and keeping it current
- **L26548**: 26. The items marked later

## L26742: Compiler
- **L26748**: Sections
- **L26773**: Related topics in other tabs
- **L26785**: 1. What this tab is
- **L26818**: 2. The pipeline
- **L26874**: 3. Five details
- **L26950**: 4. Error nodes
- **L26975**: 5. The graph, as a stage
- **L26996**: 6. What the compiler reads from outside
- **L27026**: 7. Lowering and the emitters: the two output forms
- **L28068**: 8. The language server
- **L28129**: 9. Incremental builds and the 50 ms target
- **L28905**: 10. The front end
- **L29885**: 11. Type checking
- **L30681**: 12. Diagnostics
- **L31184**: 13. The fact engine
- **L32181**: 14. Keys and the route graph
- **L33095**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34149**: 16. Styles and content
- **L35039**: 17. The server runtime: how a server builds and sends a page
- **L36386**: 18. The browser runtime, and the other modules
- **L37665**: 19. The tools built on the compiler
- **L38663**: 20. The parse-back check

## L39473: Runtime
- **L39491**: Sections
- **L39508**: Related topics in other tabs
- **L39524**: Tasks, lifetimes and modules
- **L39604**: Calls and the envelope
- **L39774**: The wire format
- **L39970**: Frames
- **L40136**: The browser runtime: attaching and updating
- **L40299**: Failures and retries
- **L40519**: Writes and idempotency
- **L40704**: The outbox
- **L40752**: Jobs
- **L40850**: Identity in the runtime
- **L40975**: The service worker and the device store
- **L41101**: The server process

## L41182: Security
- **L41188**: Sections
- **L41204**: Related topics in other tabs
- **L41217**: What it protects against
- **L41272**: Trust boundaries
- **L41326**: Providers
- **L41471**: Endpoints and authority
- **L41552**: Page gates
- **L41657**: Owners
- **L41744**: Sensitive data
- **L41830**: Requests from other sites
- **L41933**: Output and the Content Security Policy
- **L42031**: Outside services and webhooks
- **L42124**: What isn't covered yet

## L42178: Deployment
- **L42184**: Sections
- **L42198**: Related topics in other tabs
- **L42211**: What outlives a build
- **L42235**: Hosts and their places
- **L42308**: Place properties
- **L42353**: The manifest
- **L42557**: The compatibility window
- **L42785**: The update flow
- **L42792**: Stored data and time
- **L42811**: Build output
- **L42853**: The build report

## L42965: Technology we reuse
- **L42971**: What Laros builds
- **L42986**: Compiler and editor tools
- **L43015**: Build and server
- **L43031**: Browser runtime
- **L43049**: Data, jobs and storage
- **L43060**: Assets, content and translations
- **L43076**: Quality, testing and observability
- **L43089**: Browser features
- **L43108**: Standards
- **L43122**: Where each tool runs
- **L43144**: Hosts
- **L43150**: Rules for reused tools

## L43224: Roadmap and open questions
- **L43228**: Sections
- **L43239**: What ships when
- **L43335**: Known gaps
- **L43404**: Awaiting confirmation
- **L43424**: Open questions, in blocking order
- **L43446**: Known risks
- **L43519**: Settle while building
