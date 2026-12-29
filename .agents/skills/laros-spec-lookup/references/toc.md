# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43468 lines). Use exact line numbers with `read_file`.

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
- **L11023**: Errors
- **L11216**: Markup
- **L11879**: Styles
- **L12104**: Effects and contexts
- **L12546**: Modules
- **L13042**: Attributes

## L13189: API reference
- **L13197**: Sections
- **L13227**: Related topics in other tabs
- **L13239**: How to read an entry
- **L13262**: The rules every API follows
- **L13292**: One name for one concept
- **L13326**: The example app
- **L13452**: 1. Values: the built-in types and their members
- **L14054**: 2. Failures: results, errors, statuses and deadlines
- **L14326**: 3. The common modules
- **L14635**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14901**: 5. Server functions, endpoints and raw routes
- **L15537**: 6. Sign-in, providers and cookies
- **L16507**: 7. Other services: `http` and npm packages
- **L17024**: 8. Data: the database, tags and freshness
- **L17089**: 9. Live values: reads, streams and their states
- **L17175**: 10. Actions, saves and streams
- **L17852**: 11. Forms, drafts and uploads
- **L18259**: 12. Components, state and the browser
- **L18490**: 13. Pages, navigation, the head, and files
- **L18955**: 14. Markup, built-in components, bindings and styling
- **L19167**: 15. The platform: new builds, offline, workers, web push and installing
- **L19697**: 16. Observability: logs, metrics, traces and browser logs
- **L19829**: 17. Configuration, setting by setting
- **L20129**: 18. Hosts, browsers, downloads and the wire
- **L20521**: 19. Tests
- **L20697**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21162**: The names table

## L22748: The graph
- **L22765**: Sections
- **L22803**: Related topics in other tabs
- **L22818**: 1. The idea on one page
- **L23038**: 2. Words
- **L23118**: 3. Inputs and keys
- **L23271**: 4. Pages: copies and the two answers
- **L23934**: 5. Copies over time: validity and freshness
- **L24091**: 6. Where code may run: places, client files and packages
- **L24253**: 7. Reaction speed: the one measure
- **L24331**: 8. Loading ahead
- **L24425**: 9. Trips
- **L24577**: 10. Privacy: nothing of one visitor reaches another
- **L24667**: 11. Failures: where they show
- **L24803**: 12. Streams, Stop and built-in components
- **L24899**: 13. Forms, passwords and drafts
- **L25016**: 14. Offline, the service worker, push, install and workers
- **L25147**: 15. Download size, browsers and dates
- **L25267**: 16. Errors: one rule
- **L25434**: 17. Lifecycles
- **L25576**: 18. Hover, laros inspect and the build report
- **L25736**: 19. Where the graph sits in the pipeline
- **L25760**: 20. Nodes and bodies
- **L25823**: 21. Links
- **L25859**: 22. Facts
- **L26164**: 23. What links become: the mechanism table
- **L26317**: 24. Server code: the schedule
- **L26415**: 25. Building it, and keeping it current
- **L26472**: 26. The items marked later

## L26666: Compiler
- **L26672**: Sections
- **L26697**: Related topics in other tabs
- **L26709**: 1. What this tab is
- **L26742**: 2. The pipeline
- **L26798**: 3. Five details
- **L26874**: 4. Error nodes
- **L26899**: 5. The graph, as a stage
- **L26920**: 6. What the compiler reads from outside
- **L26948**: 7. Lowering and the emitters: the two output forms
- **L27990**: 8. The language server
- **L28051**: 9. Incremental builds and the 50 ms target
- **L28827**: 10. The front end
- **L29807**: 11. Type checking
- **L30599**: 12. Diagnostics
- **L31102**: 13. The fact engine
- **L32099**: 14. Keys and the route graph
- **L33013**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34067**: 16. Styles and content
- **L34957**: 17. The server runtime: how a server builds and sends a page
- **L36304**: 18. The browser runtime, and the other modules
- **L37583**: 19. The tools built on the compiler
- **L38578**: 20. The parse-back check

## L39403: Runtime
- **L39421**: Sections
- **L39438**: Related topics in other tabs
- **L39454**: Tasks, lifetimes and modules
- **L39534**: Calls and the envelope
- **L39704**: The wire format
- **L39900**: Frames
- **L40066**: The browser runtime: attaching and updating
- **L40229**: Failures and retries
- **L40449**: Writes and idempotency
- **L40634**: The outbox
- **L40682**: Jobs
- **L40780**: Identity in the runtime
- **L40905**: The service worker and the device store
- **L41031**: The server process

## L41112: Security
- **L41118**: Sections
- **L41134**: Related topics in other tabs
- **L41147**: What it protects against
- **L41202**: Trust boundaries
- **L41256**: Providers
- **L41401**: Endpoints and authority
- **L41482**: Page gates
- **L41587**: Owners
- **L41674**: Sensitive data
- **L41760**: Requests from other sites
- **L41863**: Output and the Content Security Policy
- **L41961**: Outside services and webhooks
- **L42054**: What isn't covered yet

## L42108: Deployment
- **L42114**: Sections
- **L42128**: Related topics in other tabs
- **L42141**: What outlives a build
- **L42165**: Hosts and their places
- **L42238**: Place properties
- **L42283**: The manifest
- **L42487**: The compatibility window
- **L42715**: The update flow
- **L42722**: Stored data and time
- **L42741**: Build output
- **L42783**: The build report

## L42895: Technology we reuse
- **L42901**: What Laros builds
- **L42916**: Compiler and editor tools
- **L42946**: Build and server
- **L42962**: Browser runtime
- **L42980**: Data, jobs and storage
- **L42991**: Assets, content and translations
- **L43007**: Quality, testing and observability
- **L43020**: Browser features
- **L43039**: Standards
- **L43053**: Where each tool runs
- **L43075**: Hosts
- **L43081**: Rules for reused tools

## L43156: Roadmap and open questions
- **L43160**: Sections
- **L43171**: What ships when
- **L43267**: Known gaps
- **L43336**: Awaiting confirmation
- **L43356**: Open questions, in blocking order
- **L43378**: Known risks
- **L43451**: Settle while building
