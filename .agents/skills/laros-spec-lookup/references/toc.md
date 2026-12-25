# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43170 lines). Use exact line numbers with `read_file`.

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
- **L11662**: Styles
- **L11887**: Effects and contexts
- **L12329**: Modules
- **L12817**: Attributes

## L12964: API reference
- **L12972**: Sections
- **L13002**: Related topics in other tabs
- **L13014**: How to read an entry
- **L13037**: The rules every API follows
- **L13067**: One name for one concept
- **L13101**: The example app
- **L13227**: 1. Values: the built-in types and their members
- **L13829**: 2. Failures: results, errors, statuses and deadlines
- **L14101**: 3. The common modules
- **L14407**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14670**: 5. Server functions, endpoints and raw routes
- **L15306**: 6. Sign-in, providers and cookies
- **L16276**: 7. Other services: `http` and npm packages
- **L16793**: 8. Data: the database, tags and freshness
- **L16858**: 9. Live values: reads, streams and their states
- **L16944**: 10. Actions, saves and streams
- **L17621**: 11. Forms, drafts and uploads
- **L18028**: 12. Components, state and the browser
- **L18259**: 13. Pages, navigation, the head, and files
- **L18724**: 14. Markup, built-in components, bindings and styling
- **L18936**: 15. The platform: new builds, offline, workers, web push and installing
- **L19466**: 16. Observability: logs, metrics, traces and browser logs
- **L19598**: 17. Configuration, setting by setting
- **L19898**: 18. Hosts, browsers, downloads and the wire
- **L20290**: 19. Tests
- **L20466**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20916**: The names table

## L22498: The graph
- **L22515**: Sections
- **L22553**: Related topics in other tabs
- **L22568**: 1. The idea on one page
- **L22788**: 2. Words
- **L22868**: 3. Inputs and keys
- **L23021**: 4. Pages: copies and the two answers
- **L23684**: 5. Copies over time: validity and freshness
- **L23841**: 6. Where code may run: places, client files and packages
- **L24003**: 7. Reaction speed: the one measure
- **L24081**: 8. Loading ahead
- **L24175**: 9. Trips
- **L24327**: 10. Privacy: nothing of one visitor reaches another
- **L24417**: 11. Failures: where they show
- **L24553**: 12. Streams, Stop and built-in components
- **L24649**: 13. Forms, passwords and drafts
- **L24766**: 14. Offline, the service worker, push, install and workers
- **L24897**: 15. Download size, browsers and dates
- **L25017**: 16. Errors: one rule
- **L25184**: 17. Lifecycles
- **L25326**: 18. Hover, laros inspect and the build report
- **L25486**: 19. Where the graph sits in the pipeline
- **L25510**: 20. Nodes and bodies
- **L25573**: 21. Links
- **L25609**: 22. Facts
- **L25914**: 23. What links become: the mechanism table
- **L26067**: 24. Server code: the schedule
- **L26165**: 25. Building it, and keeping it current
- **L26222**: 26. The items marked later

## L26416: Compiler
- **L26422**: Sections
- **L26447**: Related topics in other tabs
- **L26459**: 1. What this tab is
- **L26492**: 2. The pipeline
- **L26548**: 3. Five details
- **L26624**: 4. Error nodes
- **L26649**: 5. The graph, as a stage
- **L26670**: 6. What the compiler reads from outside
- **L26698**: 7. Lowering and the emitters: the two output forms
- **L27740**: 8. The language server
- **L27801**: 9. Incremental builds and the 50 ms target
- **L28575**: 10. The front end
- **L29541**: 11. Type checking
- **L30333**: 12. Diagnostics
- **L30817**: 13. The fact engine
- **L31814**: 14. Keys and the route graph
- **L32728**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33782**: 16. Styles and content
- **L34672**: 17. The server runtime: how a server builds and sends a page
- **L36019**: 18. The browser runtime, and the other modules
- **L37297**: 19. The tools built on the compiler
- **L38295**: 20. The parse-back check

## L39105: Runtime
- **L39123**: Sections
- **L39140**: Related topics in other tabs
- **L39156**: Tasks, lifetimes and modules
- **L39236**: Calls and the envelope
- **L39406**: The wire format
- **L39602**: Frames
- **L39768**: The browser runtime: attaching and updating
- **L39931**: Failures and retries
- **L40151**: Writes and idempotency
- **L40336**: The outbox
- **L40384**: Jobs
- **L40482**: Identity in the runtime
- **L40607**: The service worker and the device store
- **L40733**: The server process

## L40814: Security
- **L40820**: Sections
- **L40836**: Related topics in other tabs
- **L40849**: What it protects against
- **L40904**: Trust boundaries
- **L40958**: Providers
- **L41103**: Endpoints and authority
- **L41184**: Page gates
- **L41289**: Owners
- **L41376**: Sensitive data
- **L41462**: Requests from other sites
- **L41565**: Output and the Content Security Policy
- **L41663**: Outside services and webhooks
- **L41756**: What isn't covered yet

## L41810: Deployment
- **L41816**: Sections
- **L41830**: Related topics in other tabs
- **L41843**: What outlives a build
- **L41867**: Hosts and their places
- **L41940**: Place properties
- **L41985**: The manifest
- **L42189**: The compatibility window
- **L42417**: The update flow
- **L42424**: Stored data and time
- **L42443**: Build output
- **L42485**: The build report

## L42597: Technology we reuse
- **L42603**: What Laros builds
- **L42618**: Compiler and editor tools
- **L42648**: Build and server
- **L42664**: Browser runtime
- **L42682**: Data, jobs and storage
- **L42693**: Assets, content and translations
- **L42709**: Quality, testing and observability
- **L42722**: Browser features
- **L42741**: Standards
- **L42755**: Where each tool runs
- **L42777**: Hosts
- **L42783**: Rules for reused tools

## L42858: Roadmap and open questions
- **L42862**: Sections
- **L42873**: What ships when
- **L42969**: Known gaps
- **L43038**: Awaiting confirmation
- **L43058**: Open questions, in blocking order
- **L43080**: Known risks
- **L43153**: Settle while building
