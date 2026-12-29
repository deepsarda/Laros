# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43453 lines). Use exact line numbers with `read_file`.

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
- **L9813**: Expressions
- **L10440**: Statements
- **L10808**: Patterns
- **L11022**: Errors
- **L11215**: Markup
- **L11878**: Styles
- **L12103**: Effects and contexts
- **L12545**: Modules
- **L13041**: Attributes

## L13188: API reference
- **L13196**: Sections
- **L13226**: Related topics in other tabs
- **L13238**: How to read an entry
- **L13261**: The rules every API follows
- **L13291**: One name for one concept
- **L13325**: The example app
- **L13451**: 1. Values: the built-in types and their members
- **L14053**: 2. Failures: results, errors, statuses and deadlines
- **L14325**: 3. The common modules
- **L14634**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14900**: 5. Server functions, endpoints and raw routes
- **L15536**: 6. Sign-in, providers and cookies
- **L16506**: 7. Other services: `http` and npm packages
- **L17023**: 8. Data: the database, tags and freshness
- **L17088**: 9. Live values: reads, streams and their states
- **L17174**: 10. Actions, saves and streams
- **L17851**: 11. Forms, drafts and uploads
- **L18258**: 12. Components, state and the browser
- **L18489**: 13. Pages, navigation, the head, and files
- **L18954**: 14. Markup, built-in components, bindings and styling
- **L19166**: 15. The platform: new builds, offline, workers, web push and installing
- **L19696**: 16. Observability: logs, metrics, traces and browser logs
- **L19828**: 17. Configuration, setting by setting
- **L20128**: 18. Hosts, browsers, downloads and the wire
- **L20520**: 19. Tests
- **L20696**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21147**: The names table

## L22733: The graph
- **L22750**: Sections
- **L22788**: Related topics in other tabs
- **L22803**: 1. The idea on one page
- **L23023**: 2. Words
- **L23103**: 3. Inputs and keys
- **L23256**: 4. Pages: copies and the two answers
- **L23919**: 5. Copies over time: validity and freshness
- **L24076**: 6. Where code may run: places, client files and packages
- **L24238**: 7. Reaction speed: the one measure
- **L24316**: 8. Loading ahead
- **L24410**: 9. Trips
- **L24562**: 10. Privacy: nothing of one visitor reaches another
- **L24652**: 11. Failures: where they show
- **L24788**: 12. Streams, Stop and built-in components
- **L24884**: 13. Forms, passwords and drafts
- **L25001**: 14. Offline, the service worker, push, install and workers
- **L25132**: 15. Download size, browsers and dates
- **L25252**: 16. Errors: one rule
- **L25419**: 17. Lifecycles
- **L25561**: 18. Hover, laros inspect and the build report
- **L25721**: 19. Where the graph sits in the pipeline
- **L25745**: 20. Nodes and bodies
- **L25808**: 21. Links
- **L25844**: 22. Facts
- **L26149**: 23. What links become: the mechanism table
- **L26302**: 24. Server code: the schedule
- **L26400**: 25. Building it, and keeping it current
- **L26457**: 26. The items marked later

## L26651: Compiler
- **L26657**: Sections
- **L26682**: Related topics in other tabs
- **L26694**: 1. What this tab is
- **L26727**: 2. The pipeline
- **L26783**: 3. Five details
- **L26859**: 4. Error nodes
- **L26884**: 5. The graph, as a stage
- **L26905**: 6. What the compiler reads from outside
- **L26933**: 7. Lowering and the emitters: the two output forms
- **L27975**: 8. The language server
- **L28036**: 9. Incremental builds and the 50 ms target
- **L28812**: 10. The front end
- **L29792**: 11. Type checking
- **L30584**: 12. Diagnostics
- **L31087**: 13. The fact engine
- **L32084**: 14. Keys and the route graph
- **L32998**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34052**: 16. Styles and content
- **L34942**: 17. The server runtime: how a server builds and sends a page
- **L36289**: 18. The browser runtime, and the other modules
- **L37568**: 19. The tools built on the compiler
- **L38563**: 20. The parse-back check

## L39388: Runtime
- **L39406**: Sections
- **L39423**: Related topics in other tabs
- **L39439**: Tasks, lifetimes and modules
- **L39519**: Calls and the envelope
- **L39689**: The wire format
- **L39885**: Frames
- **L40051**: The browser runtime: attaching and updating
- **L40214**: Failures and retries
- **L40434**: Writes and idempotency
- **L40619**: The outbox
- **L40667**: Jobs
- **L40765**: Identity in the runtime
- **L40890**: The service worker and the device store
- **L41016**: The server process

## L41097: Security
- **L41103**: Sections
- **L41119**: Related topics in other tabs
- **L41132**: What it protects against
- **L41187**: Trust boundaries
- **L41241**: Providers
- **L41386**: Endpoints and authority
- **L41467**: Page gates
- **L41572**: Owners
- **L41659**: Sensitive data
- **L41745**: Requests from other sites
- **L41848**: Output and the Content Security Policy
- **L41946**: Outside services and webhooks
- **L42039**: What isn't covered yet

## L42093: Deployment
- **L42099**: Sections
- **L42113**: Related topics in other tabs
- **L42126**: What outlives a build
- **L42150**: Hosts and their places
- **L42223**: Place properties
- **L42268**: The manifest
- **L42472**: The compatibility window
- **L42700**: The update flow
- **L42707**: Stored data and time
- **L42726**: Build output
- **L42768**: The build report

## L42880: Technology we reuse
- **L42886**: What Laros builds
- **L42901**: Compiler and editor tools
- **L42931**: Build and server
- **L42947**: Browser runtime
- **L42965**: Data, jobs and storage
- **L42976**: Assets, content and translations
- **L42992**: Quality, testing and observability
- **L43005**: Browser features
- **L43024**: Standards
- **L43038**: Where each tool runs
- **L43060**: Hosts
- **L43066**: Rules for reused tools

## L43141: Roadmap and open questions
- **L43145**: Sections
- **L43156**: What ships when
- **L43252**: Known gaps
- **L43321**: Awaiting confirmation
- **L43341**: Open questions, in blocking order
- **L43363**: Known risks
- **L43436**: Settle while building
