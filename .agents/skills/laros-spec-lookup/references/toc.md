# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43581 lines). Use exact line numbers with `read_file`.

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
- **L17067**: 8. Data: the database, tags and freshness
- **L17132**: 9. Live values: reads, streams and their states
- **L17218**: 10. Actions, saves and streams
- **L17912**: 11. Forms, drafts and uploads
- **L18319**: 12. Components, state and the browser
- **L18550**: 13. Pages, navigation, the head, and files
- **L19015**: 14. Markup, built-in components, bindings and styling
- **L19229**: 15. The platform: new builds, offline, workers, web push and installing
- **L19769**: 16. Observability: logs, metrics, traces and browser logs
- **L19901**: 17. Configuration, setting by setting
- **L20219**: 18. Hosts, browsers, downloads and the wire
- **L20611**: 19. Tests
- **L20800**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21265**: The names table

## L22869: The graph
- **L22886**: Sections
- **L22924**: Related topics in other tabs
- **L22939**: 1. The idea on one page
- **L23159**: 2. Words
- **L23239**: 3. Inputs and keys
- **L23392**: 4. Pages: copies and the two answers
- **L24055**: 5. Copies over time: validity and freshness
- **L24212**: 6. Where code may run: places, client files and packages
- **L24374**: 7. Reaction speed: the one measure
- **L24452**: 8. Loading ahead
- **L24546**: 9. Trips
- **L24698**: 10. Privacy: nothing of one visitor reaches another
- **L24788**: 11. Failures: where they show
- **L24924**: 12. Streams, Stop and built-in components
- **L25020**: 13. Forms, passwords and drafts
- **L25137**: 14. Offline, the service worker, push, install and workers
- **L25268**: 15. Download size, browsers and dates
- **L25388**: 16. Errors: one rule
- **L25555**: 17. Lifecycles
- **L25697**: 18. Hover, laros inspect and the build report
- **L25857**: 19. Where the graph sits in the pipeline
- **L25881**: 20. Nodes and bodies
- **L25944**: 21. Links
- **L25980**: 22. Facts
- **L26285**: 23. What links become: the mechanism table
- **L26438**: 24. Server code: the schedule
- **L26536**: 25. Building it, and keeping it current
- **L26593**: 26. The items marked later

## L26787: Compiler
- **L26793**: Sections
- **L26818**: Related topics in other tabs
- **L26830**: 1. What this tab is
- **L26863**: 2. The pipeline
- **L26919**: 3. Five details
- **L26995**: 4. Error nodes
- **L27020**: 5. The graph, as a stage
- **L27041**: 6. What the compiler reads from outside
- **L27071**: 7. Lowering and the emitters: the two output forms
- **L28113**: 8. The language server
- **L28174**: 9. Incremental builds and the 50 ms target
- **L28950**: 10. The front end
- **L29930**: 11. Type checking
- **L30726**: 12. Diagnostics
- **L31229**: 13. The fact engine
- **L32226**: 14. Keys and the route graph
- **L33140**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34194**: 16. Styles and content
- **L35084**: 17. The server runtime: how a server builds and sends a page
- **L36431**: 18. The browser runtime, and the other modules
- **L37710**: 19. The tools built on the compiler
- **L38708**: 20. The parse-back check

## L39518: Runtime
- **L39536**: Sections
- **L39553**: Related topics in other tabs
- **L39569**: Tasks, lifetimes and modules
- **L39649**: Calls and the envelope
- **L39819**: The wire format
- **L40015**: Frames
- **L40181**: The browser runtime: attaching and updating
- **L40344**: Failures and retries
- **L40564**: Writes and idempotency
- **L40749**: The outbox
- **L40797**: Jobs
- **L40895**: Identity in the runtime
- **L41020**: The service worker and the device store
- **L41146**: The server process

## L41227: Security
- **L41233**: Sections
- **L41249**: Related topics in other tabs
- **L41262**: What it protects against
- **L41317**: Trust boundaries
- **L41371**: Providers
- **L41516**: Endpoints and authority
- **L41597**: Page gates
- **L41702**: Owners
- **L41789**: Sensitive data
- **L41875**: Requests from other sites
- **L41978**: Output and the Content Security Policy
- **L42076**: Outside services and webhooks
- **L42169**: What isn't covered yet

## L42223: Deployment
- **L42229**: Sections
- **L42243**: Related topics in other tabs
- **L42256**: What outlives a build
- **L42280**: Hosts and their places
- **L42353**: Place properties
- **L42398**: The manifest
- **L42602**: The compatibility window
- **L42830**: The update flow
- **L42837**: Stored data and time
- **L42856**: Build output
- **L42898**: The build report

## L43010: Technology we reuse
- **L43016**: What Laros builds
- **L43031**: Compiler and editor tools
- **L43060**: Build and server
- **L43076**: Browser runtime
- **L43094**: Data, jobs and storage
- **L43105**: Assets, content and translations
- **L43121**: Quality, testing and observability
- **L43134**: Browser features
- **L43153**: Standards
- **L43167**: Where each tool runs
- **L43189**: Hosts
- **L43195**: Rules for reused tools

## L43269: Roadmap and open questions
- **L43273**: Sections
- **L43284**: What ships when
- **L43380**: Known gaps
- **L43449**: Awaiting confirmation
- **L43469**: Open questions, in blocking order
- **L43491**: Known risks
- **L43564**: Settle while building
