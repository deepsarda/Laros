# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43124 lines). Use exact line numbers with `read_file`.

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
- **L11633**: Styles
- **L11858**: Effects and contexts
- **L12300**: Modules
- **L12776**: Attributes

## L12923: API reference
- **L12931**: Sections
- **L12961**: Related topics in other tabs
- **L12973**: How to read an entry
- **L12996**: The rules every API follows
- **L13026**: One name for one concept
- **L13060**: The example app
- **L13186**: 1. Values: the built-in types and their members
- **L13788**: 2. Failures: results, errors, statuses and deadlines
- **L14060**: 3. The common modules
- **L14366**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14629**: 5. Server functions, endpoints and raw routes
- **L15264**: 6. Sign-in, providers and cookies
- **L16234**: 7. Other services: `http` and npm packages
- **L16751**: 8. Data: the database, tags and freshness
- **L16816**: 9. Live values: reads, streams and their states
- **L16902**: 10. Actions, saves and streams
- **L17579**: 11. Forms, drafts and uploads
- **L17986**: 12. Components, state and the browser
- **L18217**: 13. Pages, navigation, the head, and files
- **L18682**: 14. Markup, built-in components, bindings and styling
- **L18894**: 15. The platform: new builds, offline, workers, web push and installing
- **L19424**: 16. Observability: logs, metrics, traces and browser logs
- **L19556**: 17. Configuration, setting by setting
- **L19856**: 18. Hosts, browsers, downloads and the wire
- **L20248**: 19. Tests
- **L20424**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20874**: The names table

## L22456: The graph
- **L22473**: Sections
- **L22511**: Related topics in other tabs
- **L22526**: 1. The idea on one page
- **L22746**: 2. Words
- **L22826**: 3. Inputs and keys
- **L22979**: 4. Pages: copies and the two answers
- **L23642**: 5. Copies over time: validity and freshness
- **L23799**: 6. Where code may run: places, client files and packages
- **L23961**: 7. Reaction speed: the one measure
- **L24039**: 8. Loading ahead
- **L24133**: 9. Trips
- **L24285**: 10. Privacy: nothing of one visitor reaches another
- **L24375**: 11. Failures: where they show
- **L24511**: 12. Streams, Stop and built-in components
- **L24607**: 13. Forms, passwords and drafts
- **L24724**: 14. Offline, the service worker, push, install and workers
- **L24855**: 15. Download size, browsers and dates
- **L24975**: 16. Errors: one rule
- **L25142**: 17. Lifecycles
- **L25284**: 18. Hover, laros inspect and the build report
- **L25444**: 19. Where the graph sits in the pipeline
- **L25468**: 20. Nodes and bodies
- **L25531**: 21. Links
- **L25567**: 22. Facts
- **L25872**: 23. What links become: the mechanism table
- **L26025**: 24. Server code: the schedule
- **L26123**: 25. Building it, and keeping it current
- **L26180**: 26. The items marked later

## L26374: Compiler
- **L26380**: Sections
- **L26405**: Related topics in other tabs
- **L26417**: 1. What this tab is
- **L26450**: 2. The pipeline
- **L26506**: 3. Five details
- **L26582**: 4. Error nodes
- **L26607**: 5. The graph, as a stage
- **L26628**: 6. What the compiler reads from outside
- **L26656**: 7. Lowering and the emitters: the two output forms
- **L27698**: 8. The language server
- **L27759**: 9. Incremental builds and the 50 ms target
- **L28533**: 10. The front end
- **L29497**: 11. Type checking
- **L30289**: 12. Diagnostics
- **L30771**: 13. The fact engine
- **L31768**: 14. Keys and the route graph
- **L32682**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33736**: 16. Styles and content
- **L34626**: 17. The server runtime: how a server builds and sends a page
- **L35973**: 18. The browser runtime, and the other modules
- **L37251**: 19. The tools built on the compiler
- **L38249**: 20. The parse-back check

## L39059: Runtime
- **L39077**: Sections
- **L39094**: Related topics in other tabs
- **L39110**: Tasks, lifetimes and modules
- **L39190**: Calls and the envelope
- **L39360**: The wire format
- **L39556**: Frames
- **L39722**: The browser runtime: attaching and updating
- **L39885**: Failures and retries
- **L40105**: Writes and idempotency
- **L40290**: The outbox
- **L40338**: Jobs
- **L40436**: Identity in the runtime
- **L40561**: The service worker and the device store
- **L40687**: The server process

## L40768: Security
- **L40774**: Sections
- **L40790**: Related topics in other tabs
- **L40803**: What it protects against
- **L40858**: Trust boundaries
- **L40912**: Providers
- **L41057**: Endpoints and authority
- **L41138**: Page gates
- **L41243**: Owners
- **L41330**: Sensitive data
- **L41416**: Requests from other sites
- **L41519**: Output and the Content Security Policy
- **L41617**: Outside services and webhooks
- **L41710**: What isn't covered yet

## L41764: Deployment
- **L41770**: Sections
- **L41784**: Related topics in other tabs
- **L41797**: What outlives a build
- **L41821**: Hosts and their places
- **L41894**: Place properties
- **L41939**: The manifest
- **L42143**: The compatibility window
- **L42371**: The update flow
- **L42378**: Stored data and time
- **L42397**: Build output
- **L42439**: The build report

## L42551: Technology we reuse
- **L42557**: What Laros builds
- **L42572**: Compiler and editor tools
- **L42602**: Build and server
- **L42618**: Browser runtime
- **L42636**: Data, jobs and storage
- **L42647**: Assets, content and translations
- **L42663**: Quality, testing and observability
- **L42676**: Browser features
- **L42695**: Standards
- **L42709**: Where each tool runs
- **L42731**: Hosts
- **L42737**: Rules for reused tools

## L42812: Roadmap and open questions
- **L42816**: Sections
- **L42827**: What ships when
- **L42923**: Known gaps
- **L42992**: Awaiting confirmation
- **L43012**: Open questions, in blocking order
- **L43034**: Known risks
- **L43107**: Settle while building
