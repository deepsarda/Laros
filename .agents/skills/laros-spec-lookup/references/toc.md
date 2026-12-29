# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43521 lines). Use exact line numbers with `read_file`.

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
- **L11031**: Errors
- **L11224**: Markup
- **L11888**: Styles
- **L12113**: Effects and contexts
- **L12555**: Modules
- **L13051**: Attributes

## L13198: API reference
- **L13206**: Sections
- **L13236**: Related topics in other tabs
- **L13248**: How to read an entry
- **L13271**: The rules every API follows
- **L13301**: One name for one concept
- **L13335**: The example app
- **L13461**: 1. Values: the built-in types and their members
- **L14065**: 2. Failures: results, errors, statuses and deadlines
- **L14337**: 3. The common modules
- **L14646**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14912**: 5. Server functions, endpoints and raw routes
- **L15548**: 6. Sign-in, providers and cookies
- **L16518**: 7. Other services: `http` and npm packages
- **L17057**: 8. Data: the database, tags and freshness
- **L17122**: 9. Live values: reads, streams and their states
- **L17208**: 10. Actions, saves and streams
- **L17901**: 11. Forms, drafts and uploads
- **L18308**: 12. Components, state and the browser
- **L18539**: 13. Pages, navigation, the head, and files
- **L19004**: 14. Markup, built-in components, bindings and styling
- **L19218**: 15. The platform: new builds, offline, workers, web push and installing
- **L19748**: 16. Observability: logs, metrics, traces and browser logs
- **L19880**: 17. Configuration, setting by setting
- **L20180**: 18. Hosts, browsers, downloads and the wire
- **L20572**: 19. Tests
- **L20748**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21213**: The names table

## L22809: The graph
- **L22826**: Sections
- **L22864**: Related topics in other tabs
- **L22879**: 1. The idea on one page
- **L23099**: 2. Words
- **L23179**: 3. Inputs and keys
- **L23332**: 4. Pages: copies and the two answers
- **L23995**: 5. Copies over time: validity and freshness
- **L24152**: 6. Where code may run: places, client files and packages
- **L24314**: 7. Reaction speed: the one measure
- **L24392**: 8. Loading ahead
- **L24486**: 9. Trips
- **L24638**: 10. Privacy: nothing of one visitor reaches another
- **L24728**: 11. Failures: where they show
- **L24864**: 12. Streams, Stop and built-in components
- **L24960**: 13. Forms, passwords and drafts
- **L25077**: 14. Offline, the service worker, push, install and workers
- **L25208**: 15. Download size, browsers and dates
- **L25328**: 16. Errors: one rule
- **L25495**: 17. Lifecycles
- **L25637**: 18. Hover, laros inspect and the build report
- **L25797**: 19. Where the graph sits in the pipeline
- **L25821**: 20. Nodes and bodies
- **L25884**: 21. Links
- **L25920**: 22. Facts
- **L26225**: 23. What links become: the mechanism table
- **L26378**: 24. Server code: the schedule
- **L26476**: 25. Building it, and keeping it current
- **L26533**: 26. The items marked later

## L26727: Compiler
- **L26733**: Sections
- **L26758**: Related topics in other tabs
- **L26770**: 1. What this tab is
- **L26803**: 2. The pipeline
- **L26859**: 3. Five details
- **L26935**: 4. Error nodes
- **L26960**: 5. The graph, as a stage
- **L26981**: 6. What the compiler reads from outside
- **L27011**: 7. Lowering and the emitters: the two output forms
- **L28053**: 8. The language server
- **L28114**: 9. Incremental builds and the 50 ms target
- **L28890**: 10. The front end
- **L29870**: 11. Type checking
- **L30666**: 12. Diagnostics
- **L31169**: 13. The fact engine
- **L32166**: 14. Keys and the route graph
- **L33080**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34134**: 16. Styles and content
- **L35024**: 17. The server runtime: how a server builds and sends a page
- **L36371**: 18. The browser runtime, and the other modules
- **L37650**: 19. The tools built on the compiler
- **L38648**: 20. The parse-back check

## L39458: Runtime
- **L39476**: Sections
- **L39493**: Related topics in other tabs
- **L39509**: Tasks, lifetimes and modules
- **L39589**: Calls and the envelope
- **L39759**: The wire format
- **L39955**: Frames
- **L40121**: The browser runtime: attaching and updating
- **L40284**: Failures and retries
- **L40504**: Writes and idempotency
- **L40689**: The outbox
- **L40737**: Jobs
- **L40835**: Identity in the runtime
- **L40960**: The service worker and the device store
- **L41086**: The server process

## L41167: Security
- **L41173**: Sections
- **L41189**: Related topics in other tabs
- **L41202**: What it protects against
- **L41257**: Trust boundaries
- **L41311**: Providers
- **L41456**: Endpoints and authority
- **L41537**: Page gates
- **L41642**: Owners
- **L41729**: Sensitive data
- **L41815**: Requests from other sites
- **L41918**: Output and the Content Security Policy
- **L42016**: Outside services and webhooks
- **L42109**: What isn't covered yet

## L42163: Deployment
- **L42169**: Sections
- **L42183**: Related topics in other tabs
- **L42196**: What outlives a build
- **L42220**: Hosts and their places
- **L42293**: Place properties
- **L42338**: The manifest
- **L42542**: The compatibility window
- **L42770**: The update flow
- **L42777**: Stored data and time
- **L42796**: Build output
- **L42838**: The build report

## L42950: Technology we reuse
- **L42956**: What Laros builds
- **L42971**: Compiler and editor tools
- **L43000**: Build and server
- **L43016**: Browser runtime
- **L43034**: Data, jobs and storage
- **L43045**: Assets, content and translations
- **L43061**: Quality, testing and observability
- **L43074**: Browser features
- **L43093**: Standards
- **L43107**: Where each tool runs
- **L43129**: Hosts
- **L43135**: Rules for reused tools

## L43209: Roadmap and open questions
- **L43213**: Sections
- **L43224**: What ships when
- **L43320**: Known gaps
- **L43389**: Awaiting confirmation
- **L43409**: Open questions, in blocking order
- **L43431**: Known risks
- **L43504**: Settle while building
