# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43433 lines). Use exact line numbers with `read_file`.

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
- **L1543**: Pages
- **L2628**: Data
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9089**: Declarations
- **L9811**: Expressions
- **L10422**: Statements
- **L10790**: Patterns
- **L11004**: Errors
- **L11197**: Markup
- **L11860**: Styles
- **L12085**: Effects and contexts
- **L12527**: Modules
- **L13023**: Attributes

## L13170: API reference
- **L13178**: Sections
- **L13208**: Related topics in other tabs
- **L13220**: How to read an entry
- **L13243**: The rules every API follows
- **L13273**: One name for one concept
- **L13307**: The example app
- **L13433**: 1. Values: the built-in types and their members
- **L14035**: 2. Failures: results, errors, statuses and deadlines
- **L14307**: 3. The common modules
- **L14615**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14881**: 5. Server functions, endpoints and raw routes
- **L15517**: 6. Sign-in, providers and cookies
- **L16487**: 7. Other services: `http` and npm packages
- **L17004**: 8. Data: the database, tags and freshness
- **L17069**: 9. Live values: reads, streams and their states
- **L17155**: 10. Actions, saves and streams
- **L17832**: 11. Forms, drafts and uploads
- **L18239**: 12. Components, state and the browser
- **L18470**: 13. Pages, navigation, the head, and files
- **L18935**: 14. Markup, built-in components, bindings and styling
- **L19147**: 15. The platform: new builds, offline, workers, web push and installing
- **L19677**: 16. Observability: logs, metrics, traces and browser logs
- **L19809**: 17. Configuration, setting by setting
- **L20109**: 18. Hosts, browsers, downloads and the wire
- **L20501**: 19. Tests
- **L20677**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21128**: The names table

## L22714: The graph
- **L22731**: Sections
- **L22769**: Related topics in other tabs
- **L22784**: 1. The idea on one page
- **L23004**: 2. Words
- **L23084**: 3. Inputs and keys
- **L23237**: 4. Pages: copies and the two answers
- **L23900**: 5. Copies over time: validity and freshness
- **L24057**: 6. Where code may run: places, client files and packages
- **L24219**: 7. Reaction speed: the one measure
- **L24297**: 8. Loading ahead
- **L24391**: 9. Trips
- **L24543**: 10. Privacy: nothing of one visitor reaches another
- **L24633**: 11. Failures: where they show
- **L24769**: 12. Streams, Stop and built-in components
- **L24865**: 13. Forms, passwords and drafts
- **L24982**: 14. Offline, the service worker, push, install and workers
- **L25113**: 15. Download size, browsers and dates
- **L25233**: 16. Errors: one rule
- **L25400**: 17. Lifecycles
- **L25542**: 18. Hover, laros inspect and the build report
- **L25702**: 19. Where the graph sits in the pipeline
- **L25726**: 20. Nodes and bodies
- **L25789**: 21. Links
- **L25825**: 22. Facts
- **L26130**: 23. What links become: the mechanism table
- **L26283**: 24. Server code: the schedule
- **L26381**: 25. Building it, and keeping it current
- **L26438**: 26. The items marked later

## L26632: Compiler
- **L26638**: Sections
- **L26663**: Related topics in other tabs
- **L26675**: 1. What this tab is
- **L26708**: 2. The pipeline
- **L26764**: 3. Five details
- **L26840**: 4. Error nodes
- **L26865**: 5. The graph, as a stage
- **L26886**: 6. What the compiler reads from outside
- **L26914**: 7. Lowering and the emitters: the two output forms
- **L27956**: 8. The language server
- **L28017**: 9. Incremental builds and the 50 ms target
- **L28793**: 10. The front end
- **L29772**: 11. Type checking
- **L30564**: 12. Diagnostics
- **L31067**: 13. The fact engine
- **L32064**: 14. Keys and the route graph
- **L32978**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34032**: 16. Styles and content
- **L34922**: 17. The server runtime: how a server builds and sends a page
- **L36269**: 18. The browser runtime, and the other modules
- **L37548**: 19. The tools built on the compiler
- **L38543**: 20. The parse-back check

## L39368: Runtime
- **L39386**: Sections
- **L39403**: Related topics in other tabs
- **L39419**: Tasks, lifetimes and modules
- **L39499**: Calls and the envelope
- **L39669**: The wire format
- **L39865**: Frames
- **L40031**: The browser runtime: attaching and updating
- **L40194**: Failures and retries
- **L40414**: Writes and idempotency
- **L40599**: The outbox
- **L40647**: Jobs
- **L40745**: Identity in the runtime
- **L40870**: The service worker and the device store
- **L40996**: The server process

## L41077: Security
- **L41083**: Sections
- **L41099**: Related topics in other tabs
- **L41112**: What it protects against
- **L41167**: Trust boundaries
- **L41221**: Providers
- **L41366**: Endpoints and authority
- **L41447**: Page gates
- **L41552**: Owners
- **L41639**: Sensitive data
- **L41725**: Requests from other sites
- **L41828**: Output and the Content Security Policy
- **L41926**: Outside services and webhooks
- **L42019**: What isn't covered yet

## L42073: Deployment
- **L42079**: Sections
- **L42093**: Related topics in other tabs
- **L42106**: What outlives a build
- **L42130**: Hosts and their places
- **L42203**: Place properties
- **L42248**: The manifest
- **L42452**: The compatibility window
- **L42680**: The update flow
- **L42687**: Stored data and time
- **L42706**: Build output
- **L42748**: The build report

## L42860: Technology we reuse
- **L42866**: What Laros builds
- **L42881**: Compiler and editor tools
- **L42911**: Build and server
- **L42927**: Browser runtime
- **L42945**: Data, jobs and storage
- **L42956**: Assets, content and translations
- **L42972**: Quality, testing and observability
- **L42985**: Browser features
- **L43004**: Standards
- **L43018**: Where each tool runs
- **L43040**: Hosts
- **L43046**: Rules for reused tools

## L43121: Roadmap and open questions
- **L43125**: Sections
- **L43136**: What ships when
- **L43232**: Known gaps
- **L43301**: Awaiting confirmation
- **L43321**: Open questions, in blocking order
- **L43343**: Known risks
- **L43416**: Settle while building
