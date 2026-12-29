# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43525 lines). Use exact line numbers with `read_file`.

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
- **L11886**: Styles
- **L12111**: Effects and contexts
- **L12553**: Modules
- **L13049**: Attributes

## L13196: API reference
- **L13204**: Sections
- **L13234**: Related topics in other tabs
- **L13246**: How to read an entry
- **L13269**: The rules every API follows
- **L13299**: One name for one concept
- **L13333**: The example app
- **L13459**: 1. Values: the built-in types and their members
- **L14063**: 2. Failures: results, errors, statuses and deadlines
- **L14335**: 3. The common modules
- **L14644**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14910**: 5. Server functions, endpoints and raw routes
- **L15546**: 6. Sign-in, providers and cookies
- **L16516**: 7. Other services: `http` and npm packages
- **L17055**: 8. Data: the database, tags and freshness
- **L17120**: 9. Live values: reads, streams and their states
- **L17206**: 10. Actions, saves and streams
- **L17899**: 11. Forms, drafts and uploads
- **L18306**: 12. Components, state and the browser
- **L18537**: 13. Pages, navigation, the head, and files
- **L19002**: 14. Markup, built-in components, bindings and styling
- **L19216**: 15. The platform: new builds, offline, workers, web push and installing
- **L19746**: 16. Observability: logs, metrics, traces and browser logs
- **L19878**: 17. Configuration, setting by setting
- **L20178**: 18. Hosts, browsers, downloads and the wire
- **L20570**: 19. Tests
- **L20746**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21211**: The names table

## L22807: The graph
- **L22824**: Sections
- **L22862**: Related topics in other tabs
- **L22877**: 1. The idea on one page
- **L23097**: 2. Words
- **L23177**: 3. Inputs and keys
- **L23330**: 4. Pages: copies and the two answers
- **L23993**: 5. Copies over time: validity and freshness
- **L24150**: 6. Where code may run: places, client files and packages
- **L24312**: 7. Reaction speed: the one measure
- **L24390**: 8. Loading ahead
- **L24484**: 9. Trips
- **L24636**: 10. Privacy: nothing of one visitor reaches another
- **L24726**: 11. Failures: where they show
- **L24862**: 12. Streams, Stop and built-in components
- **L24958**: 13. Forms, passwords and drafts
- **L25075**: 14. Offline, the service worker, push, install and workers
- **L25206**: 15. Download size, browsers and dates
- **L25326**: 16. Errors: one rule
- **L25493**: 17. Lifecycles
- **L25635**: 18. Hover, laros inspect and the build report
- **L25795**: 19. Where the graph sits in the pipeline
- **L25819**: 20. Nodes and bodies
- **L25882**: 21. Links
- **L25918**: 22. Facts
- **L26223**: 23. What links become: the mechanism table
- **L26376**: 24. Server code: the schedule
- **L26474**: 25. Building it, and keeping it current
- **L26531**: 26. The items marked later

## L26725: Compiler
- **L26731**: Sections
- **L26756**: Related topics in other tabs
- **L26768**: 1. What this tab is
- **L26801**: 2. The pipeline
- **L26857**: 3. Five details
- **L26933**: 4. Error nodes
- **L26958**: 5. The graph, as a stage
- **L26979**: 6. What the compiler reads from outside
- **L27009**: 7. Lowering and the emitters: the two output forms
- **L28051**: 8. The language server
- **L28112**: 9. Incremental builds and the 50 ms target
- **L28888**: 10. The front end
- **L29868**: 11. Type checking
- **L30668**: 12. Diagnostics
- **L31171**: 13. The fact engine
- **L32168**: 14. Keys and the route graph
- **L33082**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34136**: 16. Styles and content
- **L35026**: 17. The server runtime: how a server builds and sends a page
- **L36373**: 18. The browser runtime, and the other modules
- **L37652**: 19. The tools built on the compiler
- **L38650**: 20. The parse-back check

## L39460: Runtime
- **L39478**: Sections
- **L39495**: Related topics in other tabs
- **L39511**: Tasks, lifetimes and modules
- **L39591**: Calls and the envelope
- **L39761**: The wire format
- **L39957**: Frames
- **L40123**: The browser runtime: attaching and updating
- **L40286**: Failures and retries
- **L40506**: Writes and idempotency
- **L40691**: The outbox
- **L40739**: Jobs
- **L40837**: Identity in the runtime
- **L40962**: The service worker and the device store
- **L41088**: The server process

## L41169: Security
- **L41175**: Sections
- **L41191**: Related topics in other tabs
- **L41204**: What it protects against
- **L41259**: Trust boundaries
- **L41313**: Providers
- **L41458**: Endpoints and authority
- **L41539**: Page gates
- **L41644**: Owners
- **L41731**: Sensitive data
- **L41817**: Requests from other sites
- **L41920**: Output and the Content Security Policy
- **L42018**: Outside services and webhooks
- **L42111**: What isn't covered yet

## L42165: Deployment
- **L42171**: Sections
- **L42185**: Related topics in other tabs
- **L42198**: What outlives a build
- **L42222**: Hosts and their places
- **L42295**: Place properties
- **L42340**: The manifest
- **L42544**: The compatibility window
- **L42772**: The update flow
- **L42779**: Stored data and time
- **L42798**: Build output
- **L42840**: The build report

## L42952: Technology we reuse
- **L42958**: What Laros builds
- **L42973**: Compiler and editor tools
- **L43003**: Build and server
- **L43019**: Browser runtime
- **L43037**: Data, jobs and storage
- **L43048**: Assets, content and translations
- **L43064**: Quality, testing and observability
- **L43077**: Browser features
- **L43096**: Standards
- **L43110**: Where each tool runs
- **L43132**: Hosts
- **L43138**: Rules for reused tools

## L43213: Roadmap and open questions
- **L43217**: Sections
- **L43228**: What ships when
- **L43324**: Known gaps
- **L43393**: Awaiting confirmation
- **L43413**: Open questions, in blocking order
- **L43435**: Known risks
- **L43508**: Settle while building
