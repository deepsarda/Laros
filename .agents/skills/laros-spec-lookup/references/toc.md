# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43203 lines). Use exact line numbers with `read_file`.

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
- **L7862**: Types
- **L8991**: Declarations
- **L9670**: Expressions
- **L10281**: Statements
- **L10648**: Patterns
- **L10859**: Errors
- **L11052**: Markup
- **L11691**: Styles
- **L11916**: Effects and contexts
- **L12358**: Modules
- **L12846**: Attributes

## L12993: API reference
- **L13001**: Sections
- **L13031**: Related topics in other tabs
- **L13043**: How to read an entry
- **L13066**: The rules every API follows
- **L13096**: One name for one concept
- **L13130**: The example app
- **L13256**: 1. Values: the built-in types and their members
- **L13858**: 2. Failures: results, errors, statuses and deadlines
- **L14130**: 3. The common modules
- **L14436**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14699**: 5. Server functions, endpoints and raw routes
- **L15335**: 6. Sign-in, providers and cookies
- **L16305**: 7. Other services: `http` and npm packages
- **L16822**: 8. Data: the database, tags and freshness
- **L16887**: 9. Live values: reads, streams and their states
- **L16973**: 10. Actions, saves and streams
- **L17650**: 11. Forms, drafts and uploads
- **L18057**: 12. Components, state and the browser
- **L18288**: 13. Pages, navigation, the head, and files
- **L18753**: 14. Markup, built-in components, bindings and styling
- **L18965**: 15. The platform: new builds, offline, workers, web push and installing
- **L19495**: 16. Observability: logs, metrics, traces and browser logs
- **L19627**: 17. Configuration, setting by setting
- **L19927**: 18. Hosts, browsers, downloads and the wire
- **L20319**: 19. Tests
- **L20495**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20945**: The names table

## L22527: The graph
- **L22544**: Sections
- **L22582**: Related topics in other tabs
- **L22597**: 1. The idea on one page
- **L22817**: 2. Words
- **L22897**: 3. Inputs and keys
- **L23050**: 4. Pages: copies and the two answers
- **L23713**: 5. Copies over time: validity and freshness
- **L23870**: 6. Where code may run: places, client files and packages
- **L24032**: 7. Reaction speed: the one measure
- **L24110**: 8. Loading ahead
- **L24204**: 9. Trips
- **L24356**: 10. Privacy: nothing of one visitor reaches another
- **L24446**: 11. Failures: where they show
- **L24582**: 12. Streams, Stop and built-in components
- **L24678**: 13. Forms, passwords and drafts
- **L24795**: 14. Offline, the service worker, push, install and workers
- **L24926**: 15. Download size, browsers and dates
- **L25046**: 16. Errors: one rule
- **L25213**: 17. Lifecycles
- **L25355**: 18. Hover, laros inspect and the build report
- **L25515**: 19. Where the graph sits in the pipeline
- **L25539**: 20. Nodes and bodies
- **L25602**: 21. Links
- **L25638**: 22. Facts
- **L25943**: 23. What links become: the mechanism table
- **L26096**: 24. Server code: the schedule
- **L26194**: 25. Building it, and keeping it current
- **L26251**: 26. The items marked later

## L26445: Compiler
- **L26451**: Sections
- **L26476**: Related topics in other tabs
- **L26488**: 1. What this tab is
- **L26521**: 2. The pipeline
- **L26577**: 3. Five details
- **L26653**: 4. Error nodes
- **L26678**: 5. The graph, as a stage
- **L26699**: 6. What the compiler reads from outside
- **L26727**: 7. Lowering and the emitters: the two output forms
- **L27769**: 8. The language server
- **L27830**: 9. Incremental builds and the 50 ms target
- **L28604**: 10. The front end
- **L29574**: 11. Type checking
- **L30366**: 12. Diagnostics
- **L30850**: 13. The fact engine
- **L31847**: 14. Keys and the route graph
- **L32761**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33815**: 16. Styles and content
- **L34705**: 17. The server runtime: how a server builds and sends a page
- **L36052**: 18. The browser runtime, and the other modules
- **L37330**: 19. The tools built on the compiler
- **L38328**: 20. The parse-back check

## L39138: Runtime
- **L39156**: Sections
- **L39173**: Related topics in other tabs
- **L39189**: Tasks, lifetimes and modules
- **L39269**: Calls and the envelope
- **L39439**: The wire format
- **L39635**: Frames
- **L39801**: The browser runtime: attaching and updating
- **L39964**: Failures and retries
- **L40184**: Writes and idempotency
- **L40369**: The outbox
- **L40417**: Jobs
- **L40515**: Identity in the runtime
- **L40640**: The service worker and the device store
- **L40766**: The server process

## L40847: Security
- **L40853**: Sections
- **L40869**: Related topics in other tabs
- **L40882**: What it protects against
- **L40937**: Trust boundaries
- **L40991**: Providers
- **L41136**: Endpoints and authority
- **L41217**: Page gates
- **L41322**: Owners
- **L41409**: Sensitive data
- **L41495**: Requests from other sites
- **L41598**: Output and the Content Security Policy
- **L41696**: Outside services and webhooks
- **L41789**: What isn't covered yet

## L41843: Deployment
- **L41849**: Sections
- **L41863**: Related topics in other tabs
- **L41876**: What outlives a build
- **L41900**: Hosts and their places
- **L41973**: Place properties
- **L42018**: The manifest
- **L42222**: The compatibility window
- **L42450**: The update flow
- **L42457**: Stored data and time
- **L42476**: Build output
- **L42518**: The build report

## L42630: Technology we reuse
- **L42636**: What Laros builds
- **L42651**: Compiler and editor tools
- **L42681**: Build and server
- **L42697**: Browser runtime
- **L42715**: Data, jobs and storage
- **L42726**: Assets, content and translations
- **L42742**: Quality, testing and observability
- **L42755**: Browser features
- **L42774**: Standards
- **L42788**: Where each tool runs
- **L42810**: Hosts
- **L42816**: Rules for reused tools

## L42891: Roadmap and open questions
- **L42895**: Sections
- **L42906**: What ships when
- **L43002**: Known gaps
- **L43071**: Awaiting confirmation
- **L43091**: Open questions, in blocking order
- **L43113**: Known risks
- **L43186**: Settle while building
