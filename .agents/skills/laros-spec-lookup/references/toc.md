# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43566 lines). Use exact line numbers with `read_file`.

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
- **L14074**: 2. Failures: results, errors, statuses and deadlines
- **L14346**: 3. The common modules
- **L14655**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14921**: 5. Server functions, endpoints and raw routes
- **L15557**: 6. Sign-in, providers and cookies
- **L16527**: 7. Other services: `http` and npm packages
- **L17066**: 8. Data: the database, tags and freshness
- **L17131**: 9. Live values: reads, streams and their states
- **L17217**: 10. Actions, saves and streams
- **L17911**: 11. Forms, drafts and uploads
- **L18318**: 12. Components, state and the browser
- **L18549**: 13. Pages, navigation, the head, and files
- **L19014**: 14. Markup, built-in components, bindings and styling
- **L19228**: 15. The platform: new builds, offline, workers, web push and installing
- **L19759**: 16. Observability: logs, metrics, traces and browser logs
- **L19891**: 17. Configuration, setting by setting
- **L20209**: 18. Hosts, browsers, downloads and the wire
- **L20601**: 19. Tests
- **L20788**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21253**: The names table

## L22854: The graph
- **L22871**: Sections
- **L22909**: Related topics in other tabs
- **L22924**: 1. The idea on one page
- **L23144**: 2. Words
- **L23224**: 3. Inputs and keys
- **L23377**: 4. Pages: copies and the two answers
- **L24040**: 5. Copies over time: validity and freshness
- **L24197**: 6. Where code may run: places, client files and packages
- **L24359**: 7. Reaction speed: the one measure
- **L24437**: 8. Loading ahead
- **L24531**: 9. Trips
- **L24683**: 10. Privacy: nothing of one visitor reaches another
- **L24773**: 11. Failures: where they show
- **L24909**: 12. Streams, Stop and built-in components
- **L25005**: 13. Forms, passwords and drafts
- **L25122**: 14. Offline, the service worker, push, install and workers
- **L25253**: 15. Download size, browsers and dates
- **L25373**: 16. Errors: one rule
- **L25540**: 17. Lifecycles
- **L25682**: 18. Hover, laros inspect and the build report
- **L25842**: 19. Where the graph sits in the pipeline
- **L25866**: 20. Nodes and bodies
- **L25929**: 21. Links
- **L25965**: 22. Facts
- **L26270**: 23. What links become: the mechanism table
- **L26423**: 24. Server code: the schedule
- **L26521**: 25. Building it, and keeping it current
- **L26578**: 26. The items marked later

## L26772: Compiler
- **L26778**: Sections
- **L26803**: Related topics in other tabs
- **L26815**: 1. What this tab is
- **L26848**: 2. The pipeline
- **L26904**: 3. Five details
- **L26980**: 4. Error nodes
- **L27005**: 5. The graph, as a stage
- **L27026**: 6. What the compiler reads from outside
- **L27056**: 7. Lowering and the emitters: the two output forms
- **L28098**: 8. The language server
- **L28159**: 9. Incremental builds and the 50 ms target
- **L28935**: 10. The front end
- **L29915**: 11. Type checking
- **L30711**: 12. Diagnostics
- **L31214**: 13. The fact engine
- **L32211**: 14. Keys and the route graph
- **L33125**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34179**: 16. Styles and content
- **L35069**: 17. The server runtime: how a server builds and sends a page
- **L36416**: 18. The browser runtime, and the other modules
- **L37695**: 19. The tools built on the compiler
- **L38693**: 20. The parse-back check

## L39503: Runtime
- **L39521**: Sections
- **L39538**: Related topics in other tabs
- **L39554**: Tasks, lifetimes and modules
- **L39634**: Calls and the envelope
- **L39804**: The wire format
- **L40000**: Frames
- **L40166**: The browser runtime: attaching and updating
- **L40329**: Failures and retries
- **L40549**: Writes and idempotency
- **L40734**: The outbox
- **L40782**: Jobs
- **L40880**: Identity in the runtime
- **L41005**: The service worker and the device store
- **L41131**: The server process

## L41212: Security
- **L41218**: Sections
- **L41234**: Related topics in other tabs
- **L41247**: What it protects against
- **L41302**: Trust boundaries
- **L41356**: Providers
- **L41501**: Endpoints and authority
- **L41582**: Page gates
- **L41687**: Owners
- **L41774**: Sensitive data
- **L41860**: Requests from other sites
- **L41963**: Output and the Content Security Policy
- **L42061**: Outside services and webhooks
- **L42154**: What isn't covered yet

## L42208: Deployment
- **L42214**: Sections
- **L42228**: Related topics in other tabs
- **L42241**: What outlives a build
- **L42265**: Hosts and their places
- **L42338**: Place properties
- **L42383**: The manifest
- **L42587**: The compatibility window
- **L42815**: The update flow
- **L42822**: Stored data and time
- **L42841**: Build output
- **L42883**: The build report

## L42995: Technology we reuse
- **L43001**: What Laros builds
- **L43016**: Compiler and editor tools
- **L43045**: Build and server
- **L43061**: Browser runtime
- **L43079**: Data, jobs and storage
- **L43090**: Assets, content and translations
- **L43106**: Quality, testing and observability
- **L43119**: Browser features
- **L43138**: Standards
- **L43152**: Where each tool runs
- **L43174**: Hosts
- **L43180**: Rules for reused tools

## L43254: Roadmap and open questions
- **L43258**: Sections
- **L43269**: What ships when
- **L43365**: Known gaps
- **L43434**: Awaiting confirmation
- **L43454**: Open questions, in blocking order
- **L43476**: Known risks
- **L43549**: Settle while building
