# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43538 lines). Use exact line numbers with `read_file`.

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
- **L19750**: 16. Observability: logs, metrics, traces and browser logs
- **L19882**: 17. Configuration, setting by setting
- **L20196**: 18. Hosts, browsers, downloads and the wire
- **L20588**: 19. Tests
- **L20764**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21229**: The names table

## L22826: The graph
- **L22843**: Sections
- **L22881**: Related topics in other tabs
- **L22896**: 1. The idea on one page
- **L23116**: 2. Words
- **L23196**: 3. Inputs and keys
- **L23349**: 4. Pages: copies and the two answers
- **L24012**: 5. Copies over time: validity and freshness
- **L24169**: 6. Where code may run: places, client files and packages
- **L24331**: 7. Reaction speed: the one measure
- **L24409**: 8. Loading ahead
- **L24503**: 9. Trips
- **L24655**: 10. Privacy: nothing of one visitor reaches another
- **L24745**: 11. Failures: where they show
- **L24881**: 12. Streams, Stop and built-in components
- **L24977**: 13. Forms, passwords and drafts
- **L25094**: 14. Offline, the service worker, push, install and workers
- **L25225**: 15. Download size, browsers and dates
- **L25345**: 16. Errors: one rule
- **L25512**: 17. Lifecycles
- **L25654**: 18. Hover, laros inspect and the build report
- **L25814**: 19. Where the graph sits in the pipeline
- **L25838**: 20. Nodes and bodies
- **L25901**: 21. Links
- **L25937**: 22. Facts
- **L26242**: 23. What links become: the mechanism table
- **L26395**: 24. Server code: the schedule
- **L26493**: 25. Building it, and keeping it current
- **L26550**: 26. The items marked later

## L26744: Compiler
- **L26750**: Sections
- **L26775**: Related topics in other tabs
- **L26787**: 1. What this tab is
- **L26820**: 2. The pipeline
- **L26876**: 3. Five details
- **L26952**: 4. Error nodes
- **L26977**: 5. The graph, as a stage
- **L26998**: 6. What the compiler reads from outside
- **L27028**: 7. Lowering and the emitters: the two output forms
- **L28070**: 8. The language server
- **L28131**: 9. Incremental builds and the 50 ms target
- **L28907**: 10. The front end
- **L29887**: 11. Type checking
- **L30683**: 12. Diagnostics
- **L31186**: 13. The fact engine
- **L32183**: 14. Keys and the route graph
- **L33097**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34151**: 16. Styles and content
- **L35041**: 17. The server runtime: how a server builds and sends a page
- **L36388**: 18. The browser runtime, and the other modules
- **L37667**: 19. The tools built on the compiler
- **L38665**: 20. The parse-back check

## L39475: Runtime
- **L39493**: Sections
- **L39510**: Related topics in other tabs
- **L39526**: Tasks, lifetimes and modules
- **L39606**: Calls and the envelope
- **L39776**: The wire format
- **L39972**: Frames
- **L40138**: The browser runtime: attaching and updating
- **L40301**: Failures and retries
- **L40521**: Writes and idempotency
- **L40706**: The outbox
- **L40754**: Jobs
- **L40852**: Identity in the runtime
- **L40977**: The service worker and the device store
- **L41103**: The server process

## L41184: Security
- **L41190**: Sections
- **L41206**: Related topics in other tabs
- **L41219**: What it protects against
- **L41274**: Trust boundaries
- **L41328**: Providers
- **L41473**: Endpoints and authority
- **L41554**: Page gates
- **L41659**: Owners
- **L41746**: Sensitive data
- **L41832**: Requests from other sites
- **L41935**: Output and the Content Security Policy
- **L42033**: Outside services and webhooks
- **L42126**: What isn't covered yet

## L42180: Deployment
- **L42186**: Sections
- **L42200**: Related topics in other tabs
- **L42213**: What outlives a build
- **L42237**: Hosts and their places
- **L42310**: Place properties
- **L42355**: The manifest
- **L42559**: The compatibility window
- **L42787**: The update flow
- **L42794**: Stored data and time
- **L42813**: Build output
- **L42855**: The build report

## L42967: Technology we reuse
- **L42973**: What Laros builds
- **L42988**: Compiler and editor tools
- **L43017**: Build and server
- **L43033**: Browser runtime
- **L43051**: Data, jobs and storage
- **L43062**: Assets, content and translations
- **L43078**: Quality, testing and observability
- **L43091**: Browser features
- **L43110**: Standards
- **L43124**: Where each tool runs
- **L43146**: Hosts
- **L43152**: Rules for reused tools

## L43226: Roadmap and open questions
- **L43230**: Sections
- **L43241**: What ships when
- **L43337**: Known gaps
- **L43406**: Awaiting confirmation
- **L43426**: Open questions, in blocking order
- **L43448**: Known risks
- **L43521**: Settle while building
