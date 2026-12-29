# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43476 lines). Use exact line numbers with `read_file`.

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
- **L17032**: 8. Data: the database, tags and freshness
- **L17097**: 9. Live values: reads, streams and their states
- **L17183**: 10. Actions, saves and streams
- **L17860**: 11. Forms, drafts and uploads
- **L18267**: 12. Components, state and the browser
- **L18498**: 13. Pages, navigation, the head, and files
- **L18963**: 14. Markup, built-in components, bindings and styling
- **L19175**: 15. The platform: new builds, offline, workers, web push and installing
- **L19705**: 16. Observability: logs, metrics, traces and browser logs
- **L19837**: 17. Configuration, setting by setting
- **L20137**: 18. Hosts, browsers, downloads and the wire
- **L20529**: 19. Tests
- **L20705**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21170**: The names table

## L22756: The graph
- **L22773**: Sections
- **L22811**: Related topics in other tabs
- **L22826**: 1. The idea on one page
- **L23046**: 2. Words
- **L23126**: 3. Inputs and keys
- **L23279**: 4. Pages: copies and the two answers
- **L23942**: 5. Copies over time: validity and freshness
- **L24099**: 6. Where code may run: places, client files and packages
- **L24261**: 7. Reaction speed: the one measure
- **L24339**: 8. Loading ahead
- **L24433**: 9. Trips
- **L24585**: 10. Privacy: nothing of one visitor reaches another
- **L24675**: 11. Failures: where they show
- **L24811**: 12. Streams, Stop and built-in components
- **L24907**: 13. Forms, passwords and drafts
- **L25024**: 14. Offline, the service worker, push, install and workers
- **L25155**: 15. Download size, browsers and dates
- **L25275**: 16. Errors: one rule
- **L25442**: 17. Lifecycles
- **L25584**: 18. Hover, laros inspect and the build report
- **L25744**: 19. Where the graph sits in the pipeline
- **L25768**: 20. Nodes and bodies
- **L25831**: 21. Links
- **L25867**: 22. Facts
- **L26172**: 23. What links become: the mechanism table
- **L26325**: 24. Server code: the schedule
- **L26423**: 25. Building it, and keeping it current
- **L26480**: 26. The items marked later

## L26674: Compiler
- **L26680**: Sections
- **L26705**: Related topics in other tabs
- **L26717**: 1. What this tab is
- **L26750**: 2. The pipeline
- **L26806**: 3. Five details
- **L26882**: 4. Error nodes
- **L26907**: 5. The graph, as a stage
- **L26928**: 6. What the compiler reads from outside
- **L26956**: 7. Lowering and the emitters: the two output forms
- **L27998**: 8. The language server
- **L28059**: 9. Incremental builds and the 50 ms target
- **L28835**: 10. The front end
- **L29815**: 11. Type checking
- **L30607**: 12. Diagnostics
- **L31110**: 13. The fact engine
- **L32107**: 14. Keys and the route graph
- **L33021**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34075**: 16. Styles and content
- **L34965**: 17. The server runtime: how a server builds and sends a page
- **L36312**: 18. The browser runtime, and the other modules
- **L37591**: 19. The tools built on the compiler
- **L38586**: 20. The parse-back check

## L39411: Runtime
- **L39429**: Sections
- **L39446**: Related topics in other tabs
- **L39462**: Tasks, lifetimes and modules
- **L39542**: Calls and the envelope
- **L39712**: The wire format
- **L39908**: Frames
- **L40074**: The browser runtime: attaching and updating
- **L40237**: Failures and retries
- **L40457**: Writes and idempotency
- **L40642**: The outbox
- **L40690**: Jobs
- **L40788**: Identity in the runtime
- **L40913**: The service worker and the device store
- **L41039**: The server process

## L41120: Security
- **L41126**: Sections
- **L41142**: Related topics in other tabs
- **L41155**: What it protects against
- **L41210**: Trust boundaries
- **L41264**: Providers
- **L41409**: Endpoints and authority
- **L41490**: Page gates
- **L41595**: Owners
- **L41682**: Sensitive data
- **L41768**: Requests from other sites
- **L41871**: Output and the Content Security Policy
- **L41969**: Outside services and webhooks
- **L42062**: What isn't covered yet

## L42116: Deployment
- **L42122**: Sections
- **L42136**: Related topics in other tabs
- **L42149**: What outlives a build
- **L42173**: Hosts and their places
- **L42246**: Place properties
- **L42291**: The manifest
- **L42495**: The compatibility window
- **L42723**: The update flow
- **L42730**: Stored data and time
- **L42749**: Build output
- **L42791**: The build report

## L42903: Technology we reuse
- **L42909**: What Laros builds
- **L42924**: Compiler and editor tools
- **L42954**: Build and server
- **L42970**: Browser runtime
- **L42988**: Data, jobs and storage
- **L42999**: Assets, content and translations
- **L43015**: Quality, testing and observability
- **L43028**: Browser features
- **L43047**: Standards
- **L43061**: Where each tool runs
- **L43083**: Hosts
- **L43089**: Rules for reused tools

## L43164: Roadmap and open questions
- **L43168**: Sections
- **L43179**: What ships when
- **L43275**: Known gaps
- **L43344**: Awaiting confirmation
- **L43364**: Open questions, in blocking order
- **L43386**: Known risks
- **L43459**: Settle while building
