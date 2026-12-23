# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43000 lines). Use exact line numbers with `read_file`.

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
- **L561**: The language
- **L1534**: Pages
- **L2619**: Data
- **L5472**: Delivery
- **L5980**: More features
- **L6567**: Shipping

## L7123: Language specification
- **L7131**: Sections
- **L7149**: Related topics in other tabs
- **L7164**: How to read this specification
- **L7258**: Lexical structure
- **L7813**: Types
- **L8941**: Declarations
- **L9606**: Expressions
- **L10216**: Statements
- **L10576**: Patterns
- **L10787**: Errors
- **L10980**: Markup
- **L11586**: Styles
- **L11811**: Effects and contexts
- **L12253**: Modules
- **L12691**: Attributes

## L12838: API reference
- **L12846**: Sections
- **L12876**: Related topics in other tabs
- **L12888**: How to read an entry
- **L12911**: The rules every API follows
- **L12941**: One name for one concept
- **L12975**: The example app
- **L13101**: 1. Values: the built-in types and their members
- **L13703**: 2. Failures: results, errors, statuses and deadlines
- **L13975**: 3. The common modules
- **L14256**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14519**: 5. Server functions, endpoints and raw routes
- **L15153**: 6. Sign-in, providers and cookies
- **L16123**: 7. Other services: `http` and npm packages
- **L16640**: 8. Data: the database, tags and freshness
- **L16705**: 9. Live values: reads, streams and their states
- **L16791**: 10. Actions, saves and streams
- **L17468**: 11. Forms, drafts and uploads
- **L17875**: 12. Components, state and the browser
- **L18106**: 13. Pages, navigation, the head, and files
- **L18571**: 14. Markup, built-in components, bindings and styling
- **L18783**: 15. The platform: new builds, offline, workers, web push and installing
- **L19313**: 16. Observability: logs, metrics, traces and browser logs
- **L19445**: 17. Configuration, setting by setting
- **L19745**: 18. Hosts, browsers, downloads and the wire
- **L20137**: 19. Tests
- **L20313**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20761**: The names table

## L22343: The graph
- **L22360**: Sections
- **L22398**: Related topics in other tabs
- **L22413**: 1. The idea on one page
- **L22633**: 2. Words
- **L22713**: 3. Inputs and keys
- **L22866**: 4. Pages: copies and the two answers
- **L23529**: 5. Copies over time: validity and freshness
- **L23686**: 6. Where code may run: places, client files and packages
- **L23848**: 7. Reaction speed: the one measure
- **L23926**: 8. Loading ahead
- **L24020**: 9. Trips
- **L24172**: 10. Privacy: nothing of one visitor reaches another
- **L24262**: 11. Failures: where they show
- **L24398**: 12. Streams, Stop and built-in components
- **L24494**: 13. Forms, passwords and drafts
- **L24611**: 14. Offline, the service worker, push, install and workers
- **L24742**: 15. Download size, browsers and dates
- **L24862**: 16. Errors: one rule
- **L25029**: 17. Lifecycles
- **L25171**: 18. Hover, laros inspect and the build report
- **L25331**: 19. Where the graph sits in the pipeline
- **L25355**: 20. Nodes and bodies
- **L25418**: 21. Links
- **L25454**: 22. Facts
- **L25759**: 23. What links become: the mechanism table
- **L25912**: 24. Server code: the schedule
- **L26010**: 25. Building it, and keeping it current
- **L26067**: 26. The items marked later

## L26261: Compiler
- **L26267**: Sections
- **L26292**: Related topics in other tabs
- **L26304**: 1. What this tab is
- **L26337**: 2. The pipeline
- **L26393**: 3. Five details
- **L26469**: 4. Error nodes
- **L26494**: 5. The graph, as a stage
- **L26515**: 6. What the compiler reads from outside
- **L26543**: 7. Lowering and the emitters: the two output forms
- **L27585**: 8. The language server
- **L27646**: 9. Incremental builds and the 50 ms target
- **L28420**: 10. The front end
- **L29378**: 11. Type checking
- **L30169**: 12. Diagnostics
- **L30647**: 13. The fact engine
- **L31644**: 14. Keys and the route graph
- **L32558**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33612**: 16. Styles and content
- **L34502**: 17. The server runtime: how a server builds and sends a page
- **L35849**: 18. The browser runtime, and the other modules
- **L37127**: 19. The tools built on the compiler
- **L38125**: 20. The parse-back check

## L38935: Runtime
- **L38953**: Sections
- **L38970**: Related topics in other tabs
- **L38986**: Tasks, lifetimes and modules
- **L39066**: Calls and the envelope
- **L39236**: The wire format
- **L39432**: Frames
- **L39598**: The browser runtime: attaching and updating
- **L39761**: Failures and retries
- **L39981**: Writes and idempotency
- **L40166**: The outbox
- **L40214**: Jobs
- **L40312**: Identity in the runtime
- **L40437**: The service worker and the device store
- **L40563**: The server process

## L40644: Security
- **L40650**: Sections
- **L40666**: Related topics in other tabs
- **L40679**: What it protects against
- **L40734**: Trust boundaries
- **L40788**: Providers
- **L40933**: Endpoints and authority
- **L41014**: Page gates
- **L41119**: Owners
- **L41206**: Sensitive data
- **L41292**: Requests from other sites
- **L41395**: Output and the Content Security Policy
- **L41493**: Outside services and webhooks
- **L41586**: What isn't covered yet

## L41640: Deployment
- **L41646**: Sections
- **L41660**: Related topics in other tabs
- **L41673**: What outlives a build
- **L41697**: Hosts and their places
- **L41770**: Place properties
- **L41815**: The manifest
- **L42019**: The compatibility window
- **L42247**: The update flow
- **L42254**: Stored data and time
- **L42273**: Build output
- **L42315**: The build report

## L42427: Technology we reuse
- **L42433**: What Laros builds
- **L42448**: Compiler and editor tools
- **L42478**: Build and server
- **L42494**: Browser runtime
- **L42512**: Data, jobs and storage
- **L42523**: Assets, content and translations
- **L42539**: Quality, testing and observability
- **L42552**: Browser features
- **L42571**: Standards
- **L42585**: Where each tool runs
- **L42607**: Hosts
- **L42613**: Rules for reused tools

## L42688: Roadmap and open questions
- **L42692**: Sections
- **L42703**: What ships when
- **L42799**: Known gaps
- **L42868**: Awaiting confirmation
- **L42888**: Open questions, in blocking order
- **L42910**: Known risks
- **L42983**: Settle while building
