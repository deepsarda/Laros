# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43584 lines). Use exact line numbers with `read_file`.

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
- **L13053**: Attributes

## L13200: API reference
- **L13208**: Sections
- **L13238**: Related topics in other tabs
- **L13250**: How to read an entry
- **L13273**: The rules every API follows
- **L13303**: One name for one concept
- **L13337**: The example app
- **L13463**: 1. Values: the built-in types and their members
- **L14075**: 2. Failures: results, errors, statuses and deadlines
- **L14347**: 3. The common modules
- **L14656**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14922**: 5. Server functions, endpoints and raw routes
- **L15558**: 6. Sign-in, providers and cookies
- **L16528**: 7. Other services: `http` and npm packages
- **L17069**: 8. Data: the database, tags and freshness
- **L17134**: 9. Live values: reads, streams and their states
- **L17220**: 10. Actions, saves and streams
- **L17914**: 11. Forms, drafts and uploads
- **L18321**: 12. Components, state and the browser
- **L18552**: 13. Pages, navigation, the head, and files
- **L19017**: 14. Markup, built-in components, bindings and styling
- **L19231**: 15. The platform: new builds, offline, workers, web push and installing
- **L19771**: 16. Observability: logs, metrics, traces and browser logs
- **L19903**: 17. Configuration, setting by setting
- **L20221**: 18. Hosts, browsers, downloads and the wire
- **L20613**: 19. Tests
- **L20802**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21267**: The names table

## L22871: The graph
- **L22888**: Sections
- **L22926**: Related topics in other tabs
- **L22941**: 1. The idea on one page
- **L23161**: 2. Words
- **L23241**: 3. Inputs and keys
- **L23394**: 4. Pages: copies and the two answers
- **L24057**: 5. Copies over time: validity and freshness
- **L24214**: 6. Where code may run: places, client files and packages
- **L24376**: 7. Reaction speed: the one measure
- **L24454**: 8. Loading ahead
- **L24548**: 9. Trips
- **L24700**: 10. Privacy: nothing of one visitor reaches another
- **L24790**: 11. Failures: where they show
- **L24926**: 12. Streams, Stop and built-in components
- **L25022**: 13. Forms, passwords and drafts
- **L25139**: 14. Offline, the service worker, push, install and workers
- **L25270**: 15. Download size, browsers and dates
- **L25390**: 16. Errors: one rule
- **L25557**: 17. Lifecycles
- **L25699**: 18. Hover, laros inspect and the build report
- **L25859**: 19. Where the graph sits in the pipeline
- **L25883**: 20. Nodes and bodies
- **L25946**: 21. Links
- **L25982**: 22. Facts
- **L26287**: 23. What links become: the mechanism table
- **L26440**: 24. Server code: the schedule
- **L26538**: 25. Building it, and keeping it current
- **L26595**: 26. The items marked later

## L26789: Compiler
- **L26795**: Sections
- **L26820**: Related topics in other tabs
- **L26832**: 1. What this tab is
- **L26865**: 2. The pipeline
- **L26921**: 3. Five details
- **L26997**: 4. Error nodes
- **L27022**: 5. The graph, as a stage
- **L27043**: 6. What the compiler reads from outside
- **L27073**: 7. Lowering and the emitters: the two output forms
- **L28115**: 8. The language server
- **L28176**: 9. Incremental builds and the 50 ms target
- **L28952**: 10. The front end
- **L29932**: 11. Type checking
- **L30729**: 12. Diagnostics
- **L31232**: 13. The fact engine
- **L32229**: 14. Keys and the route graph
- **L33143**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34197**: 16. Styles and content
- **L35087**: 17. The server runtime: how a server builds and sends a page
- **L36434**: 18. The browser runtime, and the other modules
- **L37713**: 19. The tools built on the compiler
- **L38711**: 20. The parse-back check

## L39521: Runtime
- **L39539**: Sections
- **L39556**: Related topics in other tabs
- **L39572**: Tasks, lifetimes and modules
- **L39652**: Calls and the envelope
- **L39822**: The wire format
- **L40018**: Frames
- **L40184**: The browser runtime: attaching and updating
- **L40347**: Failures and retries
- **L40567**: Writes and idempotency
- **L40752**: The outbox
- **L40800**: Jobs
- **L40898**: Identity in the runtime
- **L41023**: The service worker and the device store
- **L41149**: The server process

## L41230: Security
- **L41236**: Sections
- **L41252**: Related topics in other tabs
- **L41265**: What it protects against
- **L41320**: Trust boundaries
- **L41374**: Providers
- **L41519**: Endpoints and authority
- **L41600**: Page gates
- **L41705**: Owners
- **L41792**: Sensitive data
- **L41878**: Requests from other sites
- **L41981**: Output and the Content Security Policy
- **L42079**: Outside services and webhooks
- **L42172**: What isn't covered yet

## L42226: Deployment
- **L42232**: Sections
- **L42246**: Related topics in other tabs
- **L42259**: What outlives a build
- **L42283**: Hosts and their places
- **L42356**: Place properties
- **L42401**: The manifest
- **L42605**: The compatibility window
- **L42833**: The update flow
- **L42840**: Stored data and time
- **L42859**: Build output
- **L42901**: The build report

## L43013: Technology we reuse
- **L43019**: What Laros builds
- **L43034**: Compiler and editor tools
- **L43063**: Build and server
- **L43079**: Browser runtime
- **L43097**: Data, jobs and storage
- **L43108**: Assets, content and translations
- **L43124**: Quality, testing and observability
- **L43137**: Browser features
- **L43156**: Standards
- **L43170**: Where each tool runs
- **L43192**: Hosts
- **L43198**: Rules for reused tools

## L43272: Roadmap and open questions
- **L43276**: Sections
- **L43287**: What ships when
- **L43383**: Known gaps
- **L43452**: Awaiting confirmation
- **L43472**: Open questions, in blocking order
- **L43494**: Known risks
- **L43567**: Settle while building
