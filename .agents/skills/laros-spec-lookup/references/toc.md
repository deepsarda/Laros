# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43474 lines). Use exact line numbers with `read_file`.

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
- **L10441**: Statements
- **L10809**: Patterns
- **L11029**: Errors
- **L11222**: Markup
- **L11885**: Styles
- **L12110**: Effects and contexts
- **L12552**: Modules
- **L13048**: Attributes

## L13195: API reference
- **L13203**: Sections
- **L13233**: Related topics in other tabs
- **L13245**: How to read an entry
- **L13268**: The rules every API follows
- **L13298**: One name for one concept
- **L13332**: The example app
- **L13458**: 1. Values: the built-in types and their members
- **L14060**: 2. Failures: results, errors, statuses and deadlines
- **L14332**: 3. The common modules
- **L14641**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14907**: 5. Server functions, endpoints and raw routes
- **L15543**: 6. Sign-in, providers and cookies
- **L16513**: 7. Other services: `http` and npm packages
- **L17030**: 8. Data: the database, tags and freshness
- **L17095**: 9. Live values: reads, streams and their states
- **L17181**: 10. Actions, saves and streams
- **L17858**: 11. Forms, drafts and uploads
- **L18265**: 12. Components, state and the browser
- **L18496**: 13. Pages, navigation, the head, and files
- **L18961**: 14. Markup, built-in components, bindings and styling
- **L19173**: 15. The platform: new builds, offline, workers, web push and installing
- **L19703**: 16. Observability: logs, metrics, traces and browser logs
- **L19835**: 17. Configuration, setting by setting
- **L20135**: 18. Hosts, browsers, downloads and the wire
- **L20527**: 19. Tests
- **L20703**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21168**: The names table

## L22754: The graph
- **L22771**: Sections
- **L22809**: Related topics in other tabs
- **L22824**: 1. The idea on one page
- **L23044**: 2. Words
- **L23124**: 3. Inputs and keys
- **L23277**: 4. Pages: copies and the two answers
- **L23940**: 5. Copies over time: validity and freshness
- **L24097**: 6. Where code may run: places, client files and packages
- **L24259**: 7. Reaction speed: the one measure
- **L24337**: 8. Loading ahead
- **L24431**: 9. Trips
- **L24583**: 10. Privacy: nothing of one visitor reaches another
- **L24673**: 11. Failures: where they show
- **L24809**: 12. Streams, Stop and built-in components
- **L24905**: 13. Forms, passwords and drafts
- **L25022**: 14. Offline, the service worker, push, install and workers
- **L25153**: 15. Download size, browsers and dates
- **L25273**: 16. Errors: one rule
- **L25440**: 17. Lifecycles
- **L25582**: 18. Hover, laros inspect and the build report
- **L25742**: 19. Where the graph sits in the pipeline
- **L25766**: 20. Nodes and bodies
- **L25829**: 21. Links
- **L25865**: 22. Facts
- **L26170**: 23. What links become: the mechanism table
- **L26323**: 24. Server code: the schedule
- **L26421**: 25. Building it, and keeping it current
- **L26478**: 26. The items marked later

## L26672: Compiler
- **L26678**: Sections
- **L26703**: Related topics in other tabs
- **L26715**: 1. What this tab is
- **L26748**: 2. The pipeline
- **L26804**: 3. Five details
- **L26880**: 4. Error nodes
- **L26905**: 5. The graph, as a stage
- **L26926**: 6. What the compiler reads from outside
- **L26954**: 7. Lowering and the emitters: the two output forms
- **L27996**: 8. The language server
- **L28057**: 9. Incremental builds and the 50 ms target
- **L28833**: 10. The front end
- **L29813**: 11. Type checking
- **L30605**: 12. Diagnostics
- **L31108**: 13. The fact engine
- **L32105**: 14. Keys and the route graph
- **L33019**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34073**: 16. Styles and content
- **L34963**: 17. The server runtime: how a server builds and sends a page
- **L36310**: 18. The browser runtime, and the other modules
- **L37589**: 19. The tools built on the compiler
- **L38584**: 20. The parse-back check

## L39409: Runtime
- **L39427**: Sections
- **L39444**: Related topics in other tabs
- **L39460**: Tasks, lifetimes and modules
- **L39540**: Calls and the envelope
- **L39710**: The wire format
- **L39906**: Frames
- **L40072**: The browser runtime: attaching and updating
- **L40235**: Failures and retries
- **L40455**: Writes and idempotency
- **L40640**: The outbox
- **L40688**: Jobs
- **L40786**: Identity in the runtime
- **L40911**: The service worker and the device store
- **L41037**: The server process

## L41118: Security
- **L41124**: Sections
- **L41140**: Related topics in other tabs
- **L41153**: What it protects against
- **L41208**: Trust boundaries
- **L41262**: Providers
- **L41407**: Endpoints and authority
- **L41488**: Page gates
- **L41593**: Owners
- **L41680**: Sensitive data
- **L41766**: Requests from other sites
- **L41869**: Output and the Content Security Policy
- **L41967**: Outside services and webhooks
- **L42060**: What isn't covered yet

## L42114: Deployment
- **L42120**: Sections
- **L42134**: Related topics in other tabs
- **L42147**: What outlives a build
- **L42171**: Hosts and their places
- **L42244**: Place properties
- **L42289**: The manifest
- **L42493**: The compatibility window
- **L42721**: The update flow
- **L42728**: Stored data and time
- **L42747**: Build output
- **L42789**: The build report

## L42901: Technology we reuse
- **L42907**: What Laros builds
- **L42922**: Compiler and editor tools
- **L42952**: Build and server
- **L42968**: Browser runtime
- **L42986**: Data, jobs and storage
- **L42997**: Assets, content and translations
- **L43013**: Quality, testing and observability
- **L43026**: Browser features
- **L43045**: Standards
- **L43059**: Where each tool runs
- **L43081**: Hosts
- **L43087**: Rules for reused tools

## L43162: Roadmap and open questions
- **L43166**: Sections
- **L43177**: What ships when
- **L43273**: Known gaps
- **L43342**: Awaiting confirmation
- **L43362**: Open questions, in blocking order
- **L43384**: Known risks
- **L43457**: Settle while building
