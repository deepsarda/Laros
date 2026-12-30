# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43647 lines). Use exact line numbers with `read_file`.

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
- **L10469**: Statements
- **L10838**: Patterns
- **L11060**: Errors
- **L11254**: Markup
- **L11930**: Styles
- **L12155**: Effects and contexts
- **L12599**: Modules
- **L13097**: Attributes

## L13244: API reference
- **L13252**: Sections
- **L13282**: Related topics in other tabs
- **L13294**: How to read an entry
- **L13317**: The rules every API follows
- **L13347**: One name for one concept
- **L13381**: The example app
- **L13507**: 1. Values: the built-in types and their members
- **L14128**: 2. Failures: results, errors, statuses and deadlines
- **L14400**: 3. The common modules
- **L14710**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14979**: 5. Server functions, endpoints and raw routes
- **L15618**: 6. Sign-in, providers and cookies
- **L16588**: 7. Other services: `http` and npm packages
- **L17143**: 8. Data: the database, tags and freshness
- **L17208**: 9. Live values: reads, streams and their states
- **L17294**: 10. Actions, saves and streams
- **L18002**: 11. Forms, drafts and uploads
- **L18410**: 12. Components, state and the browser
- **L18641**: 13. Pages, navigation, the head, and files
- **L19117**: 14. Markup, built-in components, bindings and styling
- **L19331**: 15. The platform: new builds, offline, workers, web push and installing
- **L19871**: 16. Observability: logs, metrics, traces and browser logs
- **L20003**: 17. Configuration, setting by setting
- **L20321**: 18. Hosts, browsers, downloads and the wire
- **L20713**: 19. Tests
- **L20902**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21367**: The names table

## L22973: The graph
- **L22990**: Sections
- **L23028**: Related topics in other tabs
- **L23043**: 1. The idea on one page
- **L23263**: 2. Words
- **L23343**: 3. Inputs and keys
- **L23496**: 4. Pages: copies and the two answers
- **L24159**: 5. Copies over time: validity and freshness
- **L24316**: 6. Where code may run: places, client files and packages
- **L24478**: 7. Reaction speed: the one measure
- **L24556**: 8. Loading ahead
- **L24650**: 9. Trips
- **L24802**: 10. Privacy: nothing of one visitor reaches another
- **L24892**: 11. Failures: where they show
- **L25028**: 12. Streams, Stop and built-in components
- **L25124**: 13. Forms, passwords and drafts
- **L25241**: 14. Offline, the service worker, push, install and workers
- **L25372**: 15. Download size, browsers and dates
- **L25492**: 16. Errors: one rule
- **L25659**: 17. Lifecycles
- **L25801**: 18. Hover, laros inspect and the build report
- **L25961**: 19. Where the graph sits in the pipeline
- **L25985**: 20. Nodes and bodies
- **L26048**: 21. Links
- **L26084**: 22. Facts
- **L26389**: 23. What links become: the mechanism table
- **L26542**: 24. Server code: the schedule
- **L26640**: 25. Building it, and keeping it current
- **L26697**: 26. The items marked later

## L26891: Compiler
- **L26897**: Sections
- **L26922**: Related topics in other tabs
- **L26934**: 1. What this tab is
- **L26967**: 2. The pipeline
- **L27023**: 3. Five details
- **L27100**: 4. Error nodes
- **L27125**: 5. The graph, as a stage
- **L27146**: 6. What the compiler reads from outside
- **L27176**: 7. Lowering and the emitters: the two output forms
- **L28218**: 8. The language server
- **L28279**: 9. Incremental builds and the 50 ms target
- **L29055**: 10. The front end
- **L30037**: 11. Type checking
- **L30836**: 12. Diagnostics
- **L31338**: 13. The fact engine
- **L32335**: 14. Keys and the route graph
- **L33249**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34303**: 16. Styles and content
- **L35193**: 17. The server runtime: how a server builds and sends a page
- **L36540**: 18. The browser runtime, and the other modules
- **L37819**: 19. The tools built on the compiler
- **L38817**: 20. The parse-back check

## L39584: Runtime
- **L39602**: Sections
- **L39619**: Related topics in other tabs
- **L39635**: Tasks, lifetimes and modules
- **L39715**: Calls and the envelope
- **L39885**: The wire format
- **L40081**: Frames
- **L40247**: The browser runtime: attaching and updating
- **L40410**: Failures and retries
- **L40630**: Writes and idempotency
- **L40815**: The outbox
- **L40863**: Jobs
- **L40961**: Identity in the runtime
- **L41086**: The service worker and the device store
- **L41212**: The server process

## L41293: Security
- **L41299**: Sections
- **L41315**: Related topics in other tabs
- **L41328**: What it protects against
- **L41383**: Trust boundaries
- **L41437**: Providers
- **L41582**: Endpoints and authority
- **L41663**: Page gates
- **L41768**: Owners
- **L41855**: Sensitive data
- **L41941**: Requests from other sites
- **L42044**: Output and the Content Security Policy
- **L42142**: Outside services and webhooks
- **L42235**: What isn't covered yet

## L42289: Deployment
- **L42295**: Sections
- **L42309**: Related topics in other tabs
- **L42322**: What outlives a build
- **L42346**: Hosts and their places
- **L42419**: Place properties
- **L42464**: The manifest
- **L42668**: The compatibility window
- **L42896**: The update flow
- **L42903**: Stored data and time
- **L42922**: Build output
- **L42964**: The build report

## L43076: Technology we reuse
- **L43082**: What Laros builds
- **L43097**: Compiler and editor tools
- **L43126**: Build and server
- **L43142**: Browser runtime
- **L43160**: Data, jobs and storage
- **L43171**: Assets, content and translations
- **L43187**: Quality, testing and observability
- **L43200**: Browser features
- **L43219**: Standards
- **L43233**: Where each tool runs
- **L43255**: Hosts
- **L43261**: Rules for reused tools

## L43335: Roadmap and open questions
- **L43339**: Sections
- **L43350**: What ships when
- **L43446**: Known gaps
- **L43515**: Awaiting confirmation
- **L43535**: Open questions, in blocking order
- **L43557**: Known risks
- **L43630**: Settle while building
