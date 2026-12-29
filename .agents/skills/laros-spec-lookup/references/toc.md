# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43519 lines). Use exact line numbers with `read_file`.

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
- **L11029**: Errors
- **L11222**: Markup
- **L11885**: Styles
- **L12110**: Effects and contexts
- **L12552**: Modules
- **L13048**: Attributes

## L13195: API reference
- **L13203**: Sections
- **L13233**: Related topics in other tabs
- **L13245**: How to read an entry
- **L13268**: The rules every API follows
- **L13298**: One name for one concept
- **L13332**: The example app
- **L13458**: 1. Values: the built-in types and their members
- **L14062**: 2. Failures: results, errors, statuses and deadlines
- **L14334**: 3. The common modules
- **L14643**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14909**: 5. Server functions, endpoints and raw routes
- **L15545**: 6. Sign-in, providers and cookies
- **L16515**: 7. Other services: `http` and npm packages
- **L17054**: 8. Data: the database, tags and freshness
- **L17119**: 9. Live values: reads, streams and their states
- **L17205**: 10. Actions, saves and streams
- **L17898**: 11. Forms, drafts and uploads
- **L18305**: 12. Components, state and the browser
- **L18536**: 13. Pages, navigation, the head, and files
- **L19001**: 14. Markup, built-in components, bindings and styling
- **L19213**: 15. The platform: new builds, offline, workers, web push and installing
- **L19743**: 16. Observability: logs, metrics, traces and browser logs
- **L19875**: 17. Configuration, setting by setting
- **L20175**: 18. Hosts, browsers, downloads and the wire
- **L20567**: 19. Tests
- **L20743**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21208**: The names table

## L22794: The graph
- **L22811**: Sections
- **L22849**: Related topics in other tabs
- **L22864**: 1. The idea on one page
- **L23084**: 2. Words
- **L23164**: 3. Inputs and keys
- **L23317**: 4. Pages: copies and the two answers
- **L23980**: 5. Copies over time: validity and freshness
- **L24137**: 6. Where code may run: places, client files and packages
- **L24299**: 7. Reaction speed: the one measure
- **L24377**: 8. Loading ahead
- **L24471**: 9. Trips
- **L24623**: 10. Privacy: nothing of one visitor reaches another
- **L24713**: 11. Failures: where they show
- **L24849**: 12. Streams, Stop and built-in components
- **L24945**: 13. Forms, passwords and drafts
- **L25062**: 14. Offline, the service worker, push, install and workers
- **L25193**: 15. Download size, browsers and dates
- **L25313**: 16. Errors: one rule
- **L25480**: 17. Lifecycles
- **L25622**: 18. Hover, laros inspect and the build report
- **L25782**: 19. Where the graph sits in the pipeline
- **L25806**: 20. Nodes and bodies
- **L25869**: 21. Links
- **L25905**: 22. Facts
- **L26210**: 23. What links become: the mechanism table
- **L26363**: 24. Server code: the schedule
- **L26461**: 25. Building it, and keeping it current
- **L26518**: 26. The items marked later

## L26712: Compiler
- **L26718**: Sections
- **L26743**: Related topics in other tabs
- **L26755**: 1. What this tab is
- **L26788**: 2. The pipeline
- **L26844**: 3. Five details
- **L26920**: 4. Error nodes
- **L26945**: 5. The graph, as a stage
- **L26966**: 6. What the compiler reads from outside
- **L26996**: 7. Lowering and the emitters: the two output forms
- **L28038**: 8. The language server
- **L28099**: 9. Incremental builds and the 50 ms target
- **L28875**: 10. The front end
- **L29855**: 11. Type checking
- **L30647**: 12. Diagnostics
- **L31150**: 13. The fact engine
- **L32147**: 14. Keys and the route graph
- **L33061**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34115**: 16. Styles and content
- **L35005**: 17. The server runtime: how a server builds and sends a page
- **L36352**: 18. The browser runtime, and the other modules
- **L37631**: 19. The tools built on the compiler
- **L38629**: 20. The parse-back check

## L39454: Runtime
- **L39472**: Sections
- **L39489**: Related topics in other tabs
- **L39505**: Tasks, lifetimes and modules
- **L39585**: Calls and the envelope
- **L39755**: The wire format
- **L39951**: Frames
- **L40117**: The browser runtime: attaching and updating
- **L40280**: Failures and retries
- **L40500**: Writes and idempotency
- **L40685**: The outbox
- **L40733**: Jobs
- **L40831**: Identity in the runtime
- **L40956**: The service worker and the device store
- **L41082**: The server process

## L41163: Security
- **L41169**: Sections
- **L41185**: Related topics in other tabs
- **L41198**: What it protects against
- **L41253**: Trust boundaries
- **L41307**: Providers
- **L41452**: Endpoints and authority
- **L41533**: Page gates
- **L41638**: Owners
- **L41725**: Sensitive data
- **L41811**: Requests from other sites
- **L41914**: Output and the Content Security Policy
- **L42012**: Outside services and webhooks
- **L42105**: What isn't covered yet

## L42159: Deployment
- **L42165**: Sections
- **L42179**: Related topics in other tabs
- **L42192**: What outlives a build
- **L42216**: Hosts and their places
- **L42289**: Place properties
- **L42334**: The manifest
- **L42538**: The compatibility window
- **L42766**: The update flow
- **L42773**: Stored data and time
- **L42792**: Build output
- **L42834**: The build report

## L42946: Technology we reuse
- **L42952**: What Laros builds
- **L42967**: Compiler and editor tools
- **L42997**: Build and server
- **L43013**: Browser runtime
- **L43031**: Data, jobs and storage
- **L43042**: Assets, content and translations
- **L43058**: Quality, testing and observability
- **L43071**: Browser features
- **L43090**: Standards
- **L43104**: Where each tool runs
- **L43126**: Hosts
- **L43132**: Rules for reused tools

## L43207: Roadmap and open questions
- **L43211**: Sections
- **L43222**: What ships when
- **L43318**: Known gaps
- **L43387**: Awaiting confirmation
- **L43407**: Open questions, in blocking order
- **L43429**: Known risks
- **L43502**: Settle while building
