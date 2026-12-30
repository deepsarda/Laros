# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43597 lines). Use exact line numbers with `read_file`.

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
- **L1554**: Pages
- **L2640**: Data
- **L5508**: Delivery
- **L6018**: More features
- **L6611**: Shipping

## L7167: Language specification
- **L7175**: Sections
- **L7193**: Related topics in other tabs
- **L7208**: How to read this specification
- **L7304**: Lexical structure
- **L7975**: Types
- **L9115**: Declarations
- **L9840**: Expressions
- **L10471**: Statements
- **L10840**: Patterns
- **L11062**: Errors
- **L11256**: Markup
- **L11932**: Styles
- **L12157**: Effects and contexts
- **L12601**: Modules
- **L13069**: Attributes

## L13216: API reference
- **L13224**: Sections
- **L13254**: Related topics in other tabs
- **L13266**: How to read an entry
- **L13289**: The rules every API follows
- **L13319**: One name for one concept
- **L13353**: The example app
- **L13479**: 1. Values: the built-in types and their members
- **L14101**: 2. Failures: results, errors, statuses and deadlines
- **L14373**: 3. The common modules
- **L14683**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14952**: 5. Server functions, endpoints and raw routes
- **L15591**: 6. Sign-in, providers and cookies
- **L16561**: 7. Other services: `http` and npm packages
- **L17118**: 8. Data: the database, tags and freshness
- **L17183**: 9. Live values: reads, streams and their states
- **L17269**: 10. Actions, saves and streams
- **L17977**: 11. Forms, drafts and uploads
- **L18385**: 12. Components, state and the browser
- **L18616**: 13. Pages, navigation, the head, and files
- **L19092**: 14. Markup, built-in components, bindings and styling
- **L19306**: 15. The platform: new builds, offline, workers, web push and installing
- **L19846**: 16. Observability: logs, metrics, traces and browser logs
- **L19978**: 17. Configuration, setting by setting
- **L20296**: 18. Hosts, browsers, downloads and the wire
- **L20688**: 19. Tests
- **L20877**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21342**: The names table

## L22949: The graph
- **L22966**: Sections
- **L23004**: Related topics in other tabs
- **L23019**: 1. The idea on one page
- **L23239**: 2. Words
- **L23319**: 3. Inputs and keys
- **L23472**: 4. Pages: copies and the two answers
- **L24135**: 5. Copies over time: validity and freshness
- **L24292**: 6. Where code may run: places, client files and packages
- **L24454**: 7. Reaction speed: the one measure
- **L24532**: 8. Loading ahead
- **L24626**: 9. Trips
- **L24778**: 10. Privacy: nothing of one visitor reaches another
- **L24868**: 11. Failures: where they show
- **L25004**: 12. Streams, Stop and built-in components
- **L25100**: 13. Forms, passwords and drafts
- **L25217**: 14. Offline, the service worker, push, install and workers
- **L25348**: 15. Download size, browsers and dates
- **L25468**: 16. Errors: one rule
- **L25635**: 17. Lifecycles
- **L25777**: 18. Hover, laros inspect and the build report
- **L25937**: 19. Where the graph sits in the pipeline
- **L25961**: 20. Nodes and bodies
- **L26024**: 21. Links
- **L26060**: 22. Facts
- **L26365**: 23. What links become: the mechanism table
- **L26518**: 24. Server code: the schedule
- **L26616**: 25. Building it, and keeping it current
- **L26673**: 26. The items marked later

## L26867: Compiler
- **L26873**: Sections
- **L26898**: Related topics in other tabs
- **L26910**: 1. What this tab is
- **L26943**: 2. The pipeline
- **L26999**: 3. Five details
- **L27076**: 4. Error nodes
- **L27101**: 5. The graph, as a stage
- **L27122**: 6. What the compiler reads from outside
- **L27152**: 7. Lowering and the emitters: the two output forms
- **L28194**: 8. The language server
- **L28255**: 9. Incremental builds and the 50 ms target
- **L29030**: 10. The front end
- **L30012**: 11. Type checking
- **L30787**: 12. Diagnostics
- **L31288**: 13. The fact engine
- **L32285**: 14. Keys and the route graph
- **L33199**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34253**: 16. Styles and content
- **L35143**: 17. The server runtime: how a server builds and sends a page
- **L36490**: 18. The browser runtime, and the other modules
- **L37769**: 19. The tools built on the compiler
- **L38767**: 20. The parse-back check

## L39534: Runtime
- **L39552**: Sections
- **L39569**: Related topics in other tabs
- **L39585**: Tasks, lifetimes and modules
- **L39665**: Calls and the envelope
- **L39835**: The wire format
- **L40031**: Frames
- **L40197**: The browser runtime: attaching and updating
- **L40360**: Failures and retries
- **L40580**: Writes and idempotency
- **L40765**: The outbox
- **L40813**: Jobs
- **L40911**: Identity in the runtime
- **L41036**: The service worker and the device store
- **L41162**: The server process

## L41243: Security
- **L41249**: Sections
- **L41265**: Related topics in other tabs
- **L41278**: What it protects against
- **L41333**: Trust boundaries
- **L41387**: Providers
- **L41532**: Endpoints and authority
- **L41613**: Page gates
- **L41718**: Owners
- **L41805**: Sensitive data
- **L41891**: Requests from other sites
- **L41994**: Output and the Content Security Policy
- **L42092**: Outside services and webhooks
- **L42185**: What isn't covered yet

## L42239: Deployment
- **L42245**: Sections
- **L42259**: Related topics in other tabs
- **L42272**: What outlives a build
- **L42296**: Hosts and their places
- **L42369**: Place properties
- **L42414**: The manifest
- **L42618**: The compatibility window
- **L42846**: The update flow
- **L42853**: Stored data and time
- **L42872**: Build output
- **L42914**: The build report

## L43026: Technology we reuse
- **L43032**: What Laros builds
- **L43047**: Compiler and editor tools
- **L43076**: Build and server
- **L43092**: Browser runtime
- **L43110**: Data, jobs and storage
- **L43121**: Assets, content and translations
- **L43137**: Quality, testing and observability
- **L43150**: Browser features
- **L43169**: Standards
- **L43183**: Where each tool runs
- **L43205**: Hosts
- **L43211**: Rules for reused tools

## L43285: Roadmap and open questions
- **L43289**: Sections
- **L43300**: What ships when
- **L43396**: Known gaps
- **L43465**: Awaiting confirmation
- **L43485**: Open questions, in blocking order
- **L43507**: Known risks
- **L43580**: Settle while building
