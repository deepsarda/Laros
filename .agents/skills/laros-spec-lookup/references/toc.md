# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43558 lines). Use exact line numbers with `read_file`.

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
- **L17903**: 11. Forms, drafts and uploads
- **L18310**: 12. Components, state and the browser
- **L18541**: 13. Pages, navigation, the head, and files
- **L19006**: 14. Markup, built-in components, bindings and styling
- **L19220**: 15. The platform: new builds, offline, workers, web push and installing
- **L19751**: 16. Observability: logs, metrics, traces and browser logs
- **L19883**: 17. Configuration, setting by setting
- **L20201**: 18. Hosts, browsers, downloads and the wire
- **L20593**: 19. Tests
- **L20780**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21245**: The names table

## L22846: The graph
- **L22863**: Sections
- **L22901**: Related topics in other tabs
- **L22916**: 1. The idea on one page
- **L23136**: 2. Words
- **L23216**: 3. Inputs and keys
- **L23369**: 4. Pages: copies and the two answers
- **L24032**: 5. Copies over time: validity and freshness
- **L24189**: 6. Where code may run: places, client files and packages
- **L24351**: 7. Reaction speed: the one measure
- **L24429**: 8. Loading ahead
- **L24523**: 9. Trips
- **L24675**: 10. Privacy: nothing of one visitor reaches another
- **L24765**: 11. Failures: where they show
- **L24901**: 12. Streams, Stop and built-in components
- **L24997**: 13. Forms, passwords and drafts
- **L25114**: 14. Offline, the service worker, push, install and workers
- **L25245**: 15. Download size, browsers and dates
- **L25365**: 16. Errors: one rule
- **L25532**: 17. Lifecycles
- **L25674**: 18. Hover, laros inspect and the build report
- **L25834**: 19. Where the graph sits in the pipeline
- **L25858**: 20. Nodes and bodies
- **L25921**: 21. Links
- **L25957**: 22. Facts
- **L26262**: 23. What links become: the mechanism table
- **L26415**: 24. Server code: the schedule
- **L26513**: 25. Building it, and keeping it current
- **L26570**: 26. The items marked later

## L26764: Compiler
- **L26770**: Sections
- **L26795**: Related topics in other tabs
- **L26807**: 1. What this tab is
- **L26840**: 2. The pipeline
- **L26896**: 3. Five details
- **L26972**: 4. Error nodes
- **L26997**: 5. The graph, as a stage
- **L27018**: 6. What the compiler reads from outside
- **L27048**: 7. Lowering and the emitters: the two output forms
- **L28090**: 8. The language server
- **L28151**: 9. Incremental builds and the 50 ms target
- **L28927**: 10. The front end
- **L29907**: 11. Type checking
- **L30703**: 12. Diagnostics
- **L31206**: 13. The fact engine
- **L32203**: 14. Keys and the route graph
- **L33117**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34171**: 16. Styles and content
- **L35061**: 17. The server runtime: how a server builds and sends a page
- **L36408**: 18. The browser runtime, and the other modules
- **L37687**: 19. The tools built on the compiler
- **L38685**: 20. The parse-back check

## L39495: Runtime
- **L39513**: Sections
- **L39530**: Related topics in other tabs
- **L39546**: Tasks, lifetimes and modules
- **L39626**: Calls and the envelope
- **L39796**: The wire format
- **L39992**: Frames
- **L40158**: The browser runtime: attaching and updating
- **L40321**: Failures and retries
- **L40541**: Writes and idempotency
- **L40726**: The outbox
- **L40774**: Jobs
- **L40872**: Identity in the runtime
- **L40997**: The service worker and the device store
- **L41123**: The server process

## L41204: Security
- **L41210**: Sections
- **L41226**: Related topics in other tabs
- **L41239**: What it protects against
- **L41294**: Trust boundaries
- **L41348**: Providers
- **L41493**: Endpoints and authority
- **L41574**: Page gates
- **L41679**: Owners
- **L41766**: Sensitive data
- **L41852**: Requests from other sites
- **L41955**: Output and the Content Security Policy
- **L42053**: Outside services and webhooks
- **L42146**: What isn't covered yet

## L42200: Deployment
- **L42206**: Sections
- **L42220**: Related topics in other tabs
- **L42233**: What outlives a build
- **L42257**: Hosts and their places
- **L42330**: Place properties
- **L42375**: The manifest
- **L42579**: The compatibility window
- **L42807**: The update flow
- **L42814**: Stored data and time
- **L42833**: Build output
- **L42875**: The build report

## L42987: Technology we reuse
- **L42993**: What Laros builds
- **L43008**: Compiler and editor tools
- **L43037**: Build and server
- **L43053**: Browser runtime
- **L43071**: Data, jobs and storage
- **L43082**: Assets, content and translations
- **L43098**: Quality, testing and observability
- **L43111**: Browser features
- **L43130**: Standards
- **L43144**: Where each tool runs
- **L43166**: Hosts
- **L43172**: Rules for reused tools

## L43246: Roadmap and open questions
- **L43250**: Sections
- **L43261**: What ships when
- **L43357**: Known gaps
- **L43426**: Awaiting confirmation
- **L43446**: Open questions, in blocking order
- **L43468**: Known risks
- **L43541**: Settle while building
