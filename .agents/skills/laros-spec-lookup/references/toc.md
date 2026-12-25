# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43155 lines). Use exact line numbers with `read_file`.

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
- **L12805**: Attributes

## L12952: API reference
- **L12960**: Sections
- **L12990**: Related topics in other tabs
- **L13002**: How to read an entry
- **L13025**: The rules every API follows
- **L13055**: One name for one concept
- **L13089**: The example app
- **L13215**: 1. Values: the built-in types and their members
- **L13817**: 2. Failures: results, errors, statuses and deadlines
- **L14089**: 3. The common modules
- **L14395**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14658**: 5. Server functions, endpoints and raw routes
- **L15293**: 6. Sign-in, providers and cookies
- **L16263**: 7. Other services: `http` and npm packages
- **L16780**: 8. Data: the database, tags and freshness
- **L16845**: 9. Live values: reads, streams and their states
- **L16931**: 10. Actions, saves and streams
- **L17608**: 11. Forms, drafts and uploads
- **L18015**: 12. Components, state and the browser
- **L18246**: 13. Pages, navigation, the head, and files
- **L18711**: 14. Markup, built-in components, bindings and styling
- **L18923**: 15. The platform: new builds, offline, workers, web push and installing
- **L19453**: 16. Observability: logs, metrics, traces and browser logs
- **L19585**: 17. Configuration, setting by setting
- **L19885**: 18. Hosts, browsers, downloads and the wire
- **L20277**: 19. Tests
- **L20453**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20903**: The names table

## L22485: The graph
- **L22502**: Sections
- **L22540**: Related topics in other tabs
- **L22555**: 1. The idea on one page
- **L22775**: 2. Words
- **L22855**: 3. Inputs and keys
- **L23008**: 4. Pages: copies and the two answers
- **L23671**: 5. Copies over time: validity and freshness
- **L23828**: 6. Where code may run: places, client files and packages
- **L23990**: 7. Reaction speed: the one measure
- **L24068**: 8. Loading ahead
- **L24162**: 9. Trips
- **L24314**: 10. Privacy: nothing of one visitor reaches another
- **L24404**: 11. Failures: where they show
- **L24540**: 12. Streams, Stop and built-in components
- **L24636**: 13. Forms, passwords and drafts
- **L24753**: 14. Offline, the service worker, push, install and workers
- **L24884**: 15. Download size, browsers and dates
- **L25004**: 16. Errors: one rule
- **L25171**: 17. Lifecycles
- **L25313**: 18. Hover, laros inspect and the build report
- **L25473**: 19. Where the graph sits in the pipeline
- **L25497**: 20. Nodes and bodies
- **L25560**: 21. Links
- **L25596**: 22. Facts
- **L25901**: 23. What links become: the mechanism table
- **L26054**: 24. Server code: the schedule
- **L26152**: 25. Building it, and keeping it current
- **L26209**: 26. The items marked later

## L26403: Compiler
- **L26409**: Sections
- **L26434**: Related topics in other tabs
- **L26446**: 1. What this tab is
- **L26479**: 2. The pipeline
- **L26535**: 3. Five details
- **L26611**: 4. Error nodes
- **L26636**: 5. The graph, as a stage
- **L26657**: 6. What the compiler reads from outside
- **L26685**: 7. Lowering and the emitters: the two output forms
- **L27727**: 8. The language server
- **L27788**: 9. Incremental builds and the 50 ms target
- **L28562**: 10. The front end
- **L29527**: 11. Type checking
- **L30319**: 12. Diagnostics
- **L30802**: 13. The fact engine
- **L31799**: 14. Keys and the route graph
- **L32713**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33767**: 16. Styles and content
- **L34657**: 17. The server runtime: how a server builds and sends a page
- **L36004**: 18. The browser runtime, and the other modules
- **L37282**: 19. The tools built on the compiler
- **L38280**: 20. The parse-back check

## L39090: Runtime
- **L39108**: Sections
- **L39125**: Related topics in other tabs
- **L39141**: Tasks, lifetimes and modules
- **L39221**: Calls and the envelope
- **L39391**: The wire format
- **L39587**: Frames
- **L39753**: The browser runtime: attaching and updating
- **L39916**: Failures and retries
- **L40136**: Writes and idempotency
- **L40321**: The outbox
- **L40369**: Jobs
- **L40467**: Identity in the runtime
- **L40592**: The service worker and the device store
- **L40718**: The server process

## L40799: Security
- **L40805**: Sections
- **L40821**: Related topics in other tabs
- **L40834**: What it protects against
- **L40889**: Trust boundaries
- **L40943**: Providers
- **L41088**: Endpoints and authority
- **L41169**: Page gates
- **L41274**: Owners
- **L41361**: Sensitive data
- **L41447**: Requests from other sites
- **L41550**: Output and the Content Security Policy
- **L41648**: Outside services and webhooks
- **L41741**: What isn't covered yet

## L41795: Deployment
- **L41801**: Sections
- **L41815**: Related topics in other tabs
- **L41828**: What outlives a build
- **L41852**: Hosts and their places
- **L41925**: Place properties
- **L41970**: The manifest
- **L42174**: The compatibility window
- **L42402**: The update flow
- **L42409**: Stored data and time
- **L42428**: Build output
- **L42470**: The build report

## L42582: Technology we reuse
- **L42588**: What Laros builds
- **L42603**: Compiler and editor tools
- **L42633**: Build and server
- **L42649**: Browser runtime
- **L42667**: Data, jobs and storage
- **L42678**: Assets, content and translations
- **L42694**: Quality, testing and observability
- **L42707**: Browser features
- **L42726**: Standards
- **L42740**: Where each tool runs
- **L42762**: Hosts
- **L42768**: Rules for reused tools

## L42843: Roadmap and open questions
- **L42847**: Sections
- **L42858**: What ships when
- **L42954**: Known gaps
- **L43023**: Awaiting confirmation
- **L43043**: Open questions, in blocking order
- **L43065**: Known risks
- **L43138**: Settle while building
