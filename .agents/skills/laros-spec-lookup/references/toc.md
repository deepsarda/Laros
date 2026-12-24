# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43010 lines). Use exact line numbers with `read_file`.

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
- **L2619**: Data
- **L5472**: Delivery
- **L5980**: More features
- **L6567**: Shipping

## L7123: Language specification
- **L7131**: Sections
- **L7149**: Related topics in other tabs
- **L7164**: How to read this specification
- **L7258**: Lexical structure
- **L7813**: Types
- **L8941**: Declarations
- **L9607**: Expressions
- **L10217**: Statements
- **L10582**: Patterns
- **L10793**: Errors
- **L10986**: Markup
- **L11592**: Styles
- **L11817**: Effects and contexts
- **L12259**: Modules
- **L12698**: Attributes

## L12845: API reference
- **L12853**: Sections
- **L12883**: Related topics in other tabs
- **L12895**: How to read an entry
- **L12918**: The rules every API follows
- **L12948**: One name for one concept
- **L12982**: The example app
- **L13108**: 1. Values: the built-in types and their members
- **L13710**: 2. Failures: results, errors, statuses and deadlines
- **L13982**: 3. The common modules
- **L14266**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14529**: 5. Server functions, endpoints and raw routes
- **L15163**: 6. Sign-in, providers and cookies
- **L16133**: 7. Other services: `http` and npm packages
- **L16650**: 8. Data: the database, tags and freshness
- **L16715**: 9. Live values: reads, streams and their states
- **L16801**: 10. Actions, saves and streams
- **L17478**: 11. Forms, drafts and uploads
- **L17885**: 12. Components, state and the browser
- **L18116**: 13. Pages, navigation, the head, and files
- **L18581**: 14. Markup, built-in components, bindings and styling
- **L18793**: 15. The platform: new builds, offline, workers, web push and installing
- **L19323**: 16. Observability: logs, metrics, traces and browser logs
- **L19455**: 17. Configuration, setting by setting
- **L19755**: 18. Hosts, browsers, downloads and the wire
- **L20147**: 19. Tests
- **L20323**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20771**: The names table

## L22353: The graph
- **L22370**: Sections
- **L22408**: Related topics in other tabs
- **L22423**: 1. The idea on one page
- **L22643**: 2. Words
- **L22723**: 3. Inputs and keys
- **L22876**: 4. Pages: copies and the two answers
- **L23539**: 5. Copies over time: validity and freshness
- **L23696**: 6. Where code may run: places, client files and packages
- **L23858**: 7. Reaction speed: the one measure
- **L23936**: 8. Loading ahead
- **L24030**: 9. Trips
- **L24182**: 10. Privacy: nothing of one visitor reaches another
- **L24272**: 11. Failures: where they show
- **L24408**: 12. Streams, Stop and built-in components
- **L24504**: 13. Forms, passwords and drafts
- **L24621**: 14. Offline, the service worker, push, install and workers
- **L24752**: 15. Download size, browsers and dates
- **L24872**: 16. Errors: one rule
- **L25039**: 17. Lifecycles
- **L25181**: 18. Hover, laros inspect and the build report
- **L25341**: 19. Where the graph sits in the pipeline
- **L25365**: 20. Nodes and bodies
- **L25428**: 21. Links
- **L25464**: 22. Facts
- **L25769**: 23. What links become: the mechanism table
- **L25922**: 24. Server code: the schedule
- **L26020**: 25. Building it, and keeping it current
- **L26077**: 26. The items marked later

## L26271: Compiler
- **L26277**: Sections
- **L26302**: Related topics in other tabs
- **L26314**: 1. What this tab is
- **L26347**: 2. The pipeline
- **L26403**: 3. Five details
- **L26479**: 4. Error nodes
- **L26504**: 5. The graph, as a stage
- **L26525**: 6. What the compiler reads from outside
- **L26553**: 7. Lowering and the emitters: the two output forms
- **L27595**: 8. The language server
- **L27656**: 9. Incremental builds and the 50 ms target
- **L28430**: 10. The front end
- **L29388**: 11. Type checking
- **L30179**: 12. Diagnostics
- **L30657**: 13. The fact engine
- **L31654**: 14. Keys and the route graph
- **L32568**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33622**: 16. Styles and content
- **L34512**: 17. The server runtime: how a server builds and sends a page
- **L35859**: 18. The browser runtime, and the other modules
- **L37137**: 19. The tools built on the compiler
- **L38135**: 20. The parse-back check

## L38945: Runtime
- **L38963**: Sections
- **L38980**: Related topics in other tabs
- **L38996**: Tasks, lifetimes and modules
- **L39076**: Calls and the envelope
- **L39246**: The wire format
- **L39442**: Frames
- **L39608**: The browser runtime: attaching and updating
- **L39771**: Failures and retries
- **L39991**: Writes and idempotency
- **L40176**: The outbox
- **L40224**: Jobs
- **L40322**: Identity in the runtime
- **L40447**: The service worker and the device store
- **L40573**: The server process

## L40654: Security
- **L40660**: Sections
- **L40676**: Related topics in other tabs
- **L40689**: What it protects against
- **L40744**: Trust boundaries
- **L40798**: Providers
- **L40943**: Endpoints and authority
- **L41024**: Page gates
- **L41129**: Owners
- **L41216**: Sensitive data
- **L41302**: Requests from other sites
- **L41405**: Output and the Content Security Policy
- **L41503**: Outside services and webhooks
- **L41596**: What isn't covered yet

## L41650: Deployment
- **L41656**: Sections
- **L41670**: Related topics in other tabs
- **L41683**: What outlives a build
- **L41707**: Hosts and their places
- **L41780**: Place properties
- **L41825**: The manifest
- **L42029**: The compatibility window
- **L42257**: The update flow
- **L42264**: Stored data and time
- **L42283**: Build output
- **L42325**: The build report

## L42437: Technology we reuse
- **L42443**: What Laros builds
- **L42458**: Compiler and editor tools
- **L42488**: Build and server
- **L42504**: Browser runtime
- **L42522**: Data, jobs and storage
- **L42533**: Assets, content and translations
- **L42549**: Quality, testing and observability
- **L42562**: Browser features
- **L42581**: Standards
- **L42595**: Where each tool runs
- **L42617**: Hosts
- **L42623**: Rules for reused tools

## L42698: Roadmap and open questions
- **L42702**: Sections
- **L42713**: What ships when
- **L42809**: Known gaps
- **L42878**: Awaiting confirmation
- **L42898**: Open questions, in blocking order
- **L42920**: Known risks
- **L42993**: Settle while building
