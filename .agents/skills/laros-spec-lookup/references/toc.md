# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43594 lines). Use exact line numbers with `read_file`.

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
- **L9839**: Expressions
- **L10470**: Statements
- **L10839**: Patterns
- **L11061**: Errors
- **L11255**: Markup
- **L11931**: Styles
- **L12156**: Effects and contexts
- **L12600**: Modules
- **L13068**: Attributes

## L13215: API reference
- **L13223**: Sections
- **L13253**: Related topics in other tabs
- **L13265**: How to read an entry
- **L13288**: The rules every API follows
- **L13318**: One name for one concept
- **L13352**: The example app
- **L13478**: 1. Values: the built-in types and their members
- **L14100**: 2. Failures: results, errors, statuses and deadlines
- **L14372**: 3. The common modules
- **L14682**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14951**: 5. Server functions, endpoints and raw routes
- **L15590**: 6. Sign-in, providers and cookies
- **L16560**: 7. Other services: `http` and npm packages
- **L17115**: 8. Data: the database, tags and freshness
- **L17180**: 9. Live values: reads, streams and their states
- **L17266**: 10. Actions, saves and streams
- **L17974**: 11. Forms, drafts and uploads
- **L18382**: 12. Components, state and the browser
- **L18613**: 13. Pages, navigation, the head, and files
- **L19089**: 14. Markup, built-in components, bindings and styling
- **L19303**: 15. The platform: new builds, offline, workers, web push and installing
- **L19843**: 16. Observability: logs, metrics, traces and browser logs
- **L19975**: 17. Configuration, setting by setting
- **L20293**: 18. Hosts, browsers, downloads and the wire
- **L20685**: 19. Tests
- **L20874**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21339**: The names table

## L22946: The graph
- **L22963**: Sections
- **L23001**: Related topics in other tabs
- **L23016**: 1. The idea on one page
- **L23236**: 2. Words
- **L23316**: 3. Inputs and keys
- **L23469**: 4. Pages: copies and the two answers
- **L24132**: 5. Copies over time: validity and freshness
- **L24289**: 6. Where code may run: places, client files and packages
- **L24451**: 7. Reaction speed: the one measure
- **L24529**: 8. Loading ahead
- **L24623**: 9. Trips
- **L24775**: 10. Privacy: nothing of one visitor reaches another
- **L24865**: 11. Failures: where they show
- **L25001**: 12. Streams, Stop and built-in components
- **L25097**: 13. Forms, passwords and drafts
- **L25214**: 14. Offline, the service worker, push, install and workers
- **L25345**: 15. Download size, browsers and dates
- **L25465**: 16. Errors: one rule
- **L25632**: 17. Lifecycles
- **L25774**: 18. Hover, laros inspect and the build report
- **L25934**: 19. Where the graph sits in the pipeline
- **L25958**: 20. Nodes and bodies
- **L26021**: 21. Links
- **L26057**: 22. Facts
- **L26362**: 23. What links become: the mechanism table
- **L26515**: 24. Server code: the schedule
- **L26613**: 25. Building it, and keeping it current
- **L26670**: 26. The items marked later

## L26864: Compiler
- **L26870**: Sections
- **L26895**: Related topics in other tabs
- **L26907**: 1. What this tab is
- **L26940**: 2. The pipeline
- **L26996**: 3. Five details
- **L27073**: 4. Error nodes
- **L27098**: 5. The graph, as a stage
- **L27119**: 6. What the compiler reads from outside
- **L27149**: 7. Lowering and the emitters: the two output forms
- **L28191**: 8. The language server
- **L28252**: 9. Incremental builds and the 50 ms target
- **L29027**: 10. The front end
- **L30009**: 11. Type checking
- **L30784**: 12. Diagnostics
- **L31285**: 13. The fact engine
- **L32282**: 14. Keys and the route graph
- **L33196**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34250**: 16. Styles and content
- **L35140**: 17. The server runtime: how a server builds and sends a page
- **L36487**: 18. The browser runtime, and the other modules
- **L37766**: 19. The tools built on the compiler
- **L38764**: 20. The parse-back check

## L39531: Runtime
- **L39549**: Sections
- **L39566**: Related topics in other tabs
- **L39582**: Tasks, lifetimes and modules
- **L39662**: Calls and the envelope
- **L39832**: The wire format
- **L40028**: Frames
- **L40194**: The browser runtime: attaching and updating
- **L40357**: Failures and retries
- **L40577**: Writes and idempotency
- **L40762**: The outbox
- **L40810**: Jobs
- **L40908**: Identity in the runtime
- **L41033**: The service worker and the device store
- **L41159**: The server process

## L41240: Security
- **L41246**: Sections
- **L41262**: Related topics in other tabs
- **L41275**: What it protects against
- **L41330**: Trust boundaries
- **L41384**: Providers
- **L41529**: Endpoints and authority
- **L41610**: Page gates
- **L41715**: Owners
- **L41802**: Sensitive data
- **L41888**: Requests from other sites
- **L41991**: Output and the Content Security Policy
- **L42089**: Outside services and webhooks
- **L42182**: What isn't covered yet

## L42236: Deployment
- **L42242**: Sections
- **L42256**: Related topics in other tabs
- **L42269**: What outlives a build
- **L42293**: Hosts and their places
- **L42366**: Place properties
- **L42411**: The manifest
- **L42615**: The compatibility window
- **L42843**: The update flow
- **L42850**: Stored data and time
- **L42869**: Build output
- **L42911**: The build report

## L43023: Technology we reuse
- **L43029**: What Laros builds
- **L43044**: Compiler and editor tools
- **L43073**: Build and server
- **L43089**: Browser runtime
- **L43107**: Data, jobs and storage
- **L43118**: Assets, content and translations
- **L43134**: Quality, testing and observability
- **L43147**: Browser features
- **L43166**: Standards
- **L43180**: Where each tool runs
- **L43202**: Hosts
- **L43208**: Rules for reused tools

## L43282: Roadmap and open questions
- **L43286**: Sections
- **L43297**: What ships when
- **L43393**: Known gaps
- **L43462**: Awaiting confirmation
- **L43482**: Open questions, in blocking order
- **L43504**: Known risks
- **L43577**: Settle while building
