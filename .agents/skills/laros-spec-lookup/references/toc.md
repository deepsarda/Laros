# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43640 lines). Use exact line numbers with `read_file`.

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
- **L9838**: Expressions
- **L10468**: Statements
- **L10837**: Patterns
- **L11059**: Errors
- **L11253**: Markup
- **L11929**: Styles
- **L12154**: Effects and contexts
- **L12598**: Modules
- **L13096**: Attributes

## L13243: API reference
- **L13251**: Sections
- **L13281**: Related topics in other tabs
- **L13293**: How to read an entry
- **L13316**: The rules every API follows
- **L13346**: One name for one concept
- **L13380**: The example app
- **L13506**: 1. Values: the built-in types and their members
- **L14127**: 2. Failures: results, errors, statuses and deadlines
- **L14399**: 3. The common modules
- **L14709**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14978**: 5. Server functions, endpoints and raw routes
- **L15617**: 6. Sign-in, providers and cookies
- **L16587**: 7. Other services: `http` and npm packages
- **L17137**: 8. Data: the database, tags and freshness
- **L17202**: 9. Live values: reads, streams and their states
- **L17288**: 10. Actions, saves and streams
- **L17996**: 11. Forms, drafts and uploads
- **L18404**: 12. Components, state and the browser
- **L18635**: 13. Pages, navigation, the head, and files
- **L19111**: 14. Markup, built-in components, bindings and styling
- **L19325**: 15. The platform: new builds, offline, workers, web push and installing
- **L19865**: 16. Observability: logs, metrics, traces and browser logs
- **L19997**: 17. Configuration, setting by setting
- **L20315**: 18. Hosts, browsers, downloads and the wire
- **L20707**: 19. Tests
- **L20896**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21361**: The names table

## L22967: The graph
- **L22984**: Sections
- **L23022**: Related topics in other tabs
- **L23037**: 1. The idea on one page
- **L23257**: 2. Words
- **L23337**: 3. Inputs and keys
- **L23490**: 4. Pages: copies and the two answers
- **L24153**: 5. Copies over time: validity and freshness
- **L24310**: 6. Where code may run: places, client files and packages
- **L24472**: 7. Reaction speed: the one measure
- **L24550**: 8. Loading ahead
- **L24644**: 9. Trips
- **L24796**: 10. Privacy: nothing of one visitor reaches another
- **L24886**: 11. Failures: where they show
- **L25022**: 12. Streams, Stop and built-in components
- **L25118**: 13. Forms, passwords and drafts
- **L25235**: 14. Offline, the service worker, push, install and workers
- **L25366**: 15. Download size, browsers and dates
- **L25486**: 16. Errors: one rule
- **L25653**: 17. Lifecycles
- **L25795**: 18. Hover, laros inspect and the build report
- **L25955**: 19. Where the graph sits in the pipeline
- **L25979**: 20. Nodes and bodies
- **L26042**: 21. Links
- **L26078**: 22. Facts
- **L26383**: 23. What links become: the mechanism table
- **L26536**: 24. Server code: the schedule
- **L26634**: 25. Building it, and keeping it current
- **L26691**: 26. The items marked later

## L26885: Compiler
- **L26891**: Sections
- **L26916**: Related topics in other tabs
- **L26928**: 1. What this tab is
- **L26961**: 2. The pipeline
- **L27017**: 3. Five details
- **L27094**: 4. Error nodes
- **L27119**: 5. The graph, as a stage
- **L27140**: 6. What the compiler reads from outside
- **L27170**: 7. Lowering and the emitters: the two output forms
- **L28212**: 8. The language server
- **L28273**: 9. Incremental builds and the 50 ms target
- **L29049**: 10. The front end
- **L30031**: 11. Type checking
- **L30829**: 12. Diagnostics
- **L31331**: 13. The fact engine
- **L32328**: 14. Keys and the route graph
- **L33242**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34296**: 16. Styles and content
- **L35186**: 17. The server runtime: how a server builds and sends a page
- **L36533**: 18. The browser runtime, and the other modules
- **L37812**: 19. The tools built on the compiler
- **L38810**: 20. The parse-back check

## L39577: Runtime
- **L39595**: Sections
- **L39612**: Related topics in other tabs
- **L39628**: Tasks, lifetimes and modules
- **L39708**: Calls and the envelope
- **L39878**: The wire format
- **L40074**: Frames
- **L40240**: The browser runtime: attaching and updating
- **L40403**: Failures and retries
- **L40623**: Writes and idempotency
- **L40808**: The outbox
- **L40856**: Jobs
- **L40954**: Identity in the runtime
- **L41079**: The service worker and the device store
- **L41205**: The server process

## L41286: Security
- **L41292**: Sections
- **L41308**: Related topics in other tabs
- **L41321**: What it protects against
- **L41376**: Trust boundaries
- **L41430**: Providers
- **L41575**: Endpoints and authority
- **L41656**: Page gates
- **L41761**: Owners
- **L41848**: Sensitive data
- **L41934**: Requests from other sites
- **L42037**: Output and the Content Security Policy
- **L42135**: Outside services and webhooks
- **L42228**: What isn't covered yet

## L42282: Deployment
- **L42288**: Sections
- **L42302**: Related topics in other tabs
- **L42315**: What outlives a build
- **L42339**: Hosts and their places
- **L42412**: Place properties
- **L42457**: The manifest
- **L42661**: The compatibility window
- **L42889**: The update flow
- **L42896**: Stored data and time
- **L42915**: Build output
- **L42957**: The build report

## L43069: Technology we reuse
- **L43075**: What Laros builds
- **L43090**: Compiler and editor tools
- **L43119**: Build and server
- **L43135**: Browser runtime
- **L43153**: Data, jobs and storage
- **L43164**: Assets, content and translations
- **L43180**: Quality, testing and observability
- **L43193**: Browser features
- **L43212**: Standards
- **L43226**: Where each tool runs
- **L43248**: Hosts
- **L43254**: Rules for reused tools

## L43328: Roadmap and open questions
- **L43332**: Sections
- **L43343**: What ships when
- **L43439**: Known gaps
- **L43508**: Awaiting confirmation
- **L43528**: Open questions, in blocking order
- **L43550**: Known risks
- **L43623**: Settle while building
