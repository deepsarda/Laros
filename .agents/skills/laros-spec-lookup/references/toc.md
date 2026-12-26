# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43216 lines). Use exact line numbers with `read_file`.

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
- **L5481**: Delivery
- **L5989**: More features
- **L6576**: Shipping

## L7132: Language specification
- **L7140**: Sections
- **L7158**: Related topics in other tabs
- **L7173**: How to read this specification
- **L7267**: Lexical structure
- **L7872**: Types
- **L9001**: Declarations
- **L9681**: Expressions
- **L10292**: Statements
- **L10659**: Patterns
- **L10870**: Errors
- **L11063**: Markup
- **L11702**: Styles
- **L11927**: Effects and contexts
- **L12369**: Modules
- **L12857**: Attributes

## L13004: API reference
- **L13012**: Sections
- **L13042**: Related topics in other tabs
- **L13054**: How to read an entry
- **L13077**: The rules every API follows
- **L13107**: One name for one concept
- **L13141**: The example app
- **L13267**: 1. Values: the built-in types and their members
- **L13869**: 2. Failures: results, errors, statuses and deadlines
- **L14141**: 3. The common modules
- **L14447**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14710**: 5. Server functions, endpoints and raw routes
- **L15346**: 6. Sign-in, providers and cookies
- **L16316**: 7. Other services: `http` and npm packages
- **L16833**: 8. Data: the database, tags and freshness
- **L16898**: 9. Live values: reads, streams and their states
- **L16984**: 10. Actions, saves and streams
- **L17661**: 11. Forms, drafts and uploads
- **L18068**: 12. Components, state and the browser
- **L18299**: 13. Pages, navigation, the head, and files
- **L18764**: 14. Markup, built-in components, bindings and styling
- **L18976**: 15. The platform: new builds, offline, workers, web push and installing
- **L19506**: 16. Observability: logs, metrics, traces and browser logs
- **L19638**: 17. Configuration, setting by setting
- **L19938**: 18. Hosts, browsers, downloads and the wire
- **L20330**: 19. Tests
- **L20506**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20957**: The names table

## L22539: The graph
- **L22556**: Sections
- **L22594**: Related topics in other tabs
- **L22609**: 1. The idea on one page
- **L22829**: 2. Words
- **L22909**: 3. Inputs and keys
- **L23062**: 4. Pages: copies and the two answers
- **L23725**: 5. Copies over time: validity and freshness
- **L23882**: 6. Where code may run: places, client files and packages
- **L24044**: 7. Reaction speed: the one measure
- **L24122**: 8. Loading ahead
- **L24216**: 9. Trips
- **L24368**: 10. Privacy: nothing of one visitor reaches another
- **L24458**: 11. Failures: where they show
- **L24594**: 12. Streams, Stop and built-in components
- **L24690**: 13. Forms, passwords and drafts
- **L24807**: 14. Offline, the service worker, push, install and workers
- **L24938**: 15. Download size, browsers and dates
- **L25058**: 16. Errors: one rule
- **L25225**: 17. Lifecycles
- **L25367**: 18. Hover, laros inspect and the build report
- **L25527**: 19. Where the graph sits in the pipeline
- **L25551**: 20. Nodes and bodies
- **L25614**: 21. Links
- **L25650**: 22. Facts
- **L25955**: 23. What links become: the mechanism table
- **L26108**: 24. Server code: the schedule
- **L26206**: 25. Building it, and keeping it current
- **L26263**: 26. The items marked later

## L26457: Compiler
- **L26463**: Sections
- **L26488**: Related topics in other tabs
- **L26500**: 1. What this tab is
- **L26533**: 2. The pipeline
- **L26589**: 3. Five details
- **L26665**: 4. Error nodes
- **L26690**: 5. The graph, as a stage
- **L26711**: 6. What the compiler reads from outside
- **L26739**: 7. Lowering and the emitters: the two output forms
- **L27781**: 8. The language server
- **L27842**: 9. Incremental builds and the 50 ms target
- **L28616**: 10. The front end
- **L29586**: 11. Type checking
- **L30378**: 12. Diagnostics
- **L30863**: 13. The fact engine
- **L31860**: 14. Keys and the route graph
- **L32774**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33828**: 16. Styles and content
- **L34718**: 17. The server runtime: how a server builds and sends a page
- **L36065**: 18. The browser runtime, and the other modules
- **L37343**: 19. The tools built on the compiler
- **L38341**: 20. The parse-back check

## L39151: Runtime
- **L39169**: Sections
- **L39186**: Related topics in other tabs
- **L39202**: Tasks, lifetimes and modules
- **L39282**: Calls and the envelope
- **L39452**: The wire format
- **L39648**: Frames
- **L39814**: The browser runtime: attaching and updating
- **L39977**: Failures and retries
- **L40197**: Writes and idempotency
- **L40382**: The outbox
- **L40430**: Jobs
- **L40528**: Identity in the runtime
- **L40653**: The service worker and the device store
- **L40779**: The server process

## L40860: Security
- **L40866**: Sections
- **L40882**: Related topics in other tabs
- **L40895**: What it protects against
- **L40950**: Trust boundaries
- **L41004**: Providers
- **L41149**: Endpoints and authority
- **L41230**: Page gates
- **L41335**: Owners
- **L41422**: Sensitive data
- **L41508**: Requests from other sites
- **L41611**: Output and the Content Security Policy
- **L41709**: Outside services and webhooks
- **L41802**: What isn't covered yet

## L41856: Deployment
- **L41862**: Sections
- **L41876**: Related topics in other tabs
- **L41889**: What outlives a build
- **L41913**: Hosts and their places
- **L41986**: Place properties
- **L42031**: The manifest
- **L42235**: The compatibility window
- **L42463**: The update flow
- **L42470**: Stored data and time
- **L42489**: Build output
- **L42531**: The build report

## L42643: Technology we reuse
- **L42649**: What Laros builds
- **L42664**: Compiler and editor tools
- **L42694**: Build and server
- **L42710**: Browser runtime
- **L42728**: Data, jobs and storage
- **L42739**: Assets, content and translations
- **L42755**: Quality, testing and observability
- **L42768**: Browser features
- **L42787**: Standards
- **L42801**: Where each tool runs
- **L42823**: Hosts
- **L42829**: Rules for reused tools

## L42904: Roadmap and open questions
- **L42908**: Sections
- **L42919**: What ships when
- **L43015**: Known gaps
- **L43084**: Awaiting confirmation
- **L43104**: Open questions, in blocking order
- **L43126**: Known risks
- **L43199**: Settle while building
