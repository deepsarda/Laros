# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43349 lines). Use exact line numbers with `read_file`.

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
- **L7269**: Lexical structure
- **L7939**: Types
- **L9070**: Declarations
- **L9789**: Expressions
- **L10399**: Statements
- **L10767**: Patterns
- **L10979**: Errors
- **L11172**: Markup
- **L11825**: Styles
- **L12050**: Effects and contexts
- **L12492**: Modules
- **L12988**: Attributes

## L13135: API reference
- **L13143**: Sections
- **L13173**: Related topics in other tabs
- **L13185**: How to read an entry
- **L13208**: The rules every API follows
- **L13238**: One name for one concept
- **L13272**: The example app
- **L13398**: 1. Values: the built-in types and their members
- **L14000**: 2. Failures: results, errors, statuses and deadlines
- **L14272**: 3. The common modules
- **L14580**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14843**: 5. Server functions, endpoints and raw routes
- **L15479**: 6. Sign-in, providers and cookies
- **L16449**: 7. Other services: `http` and npm packages
- **L16966**: 8. Data: the database, tags and freshness
- **L17031**: 9. Live values: reads, streams and their states
- **L17117**: 10. Actions, saves and streams
- **L17794**: 11. Forms, drafts and uploads
- **L18201**: 12. Components, state and the browser
- **L18432**: 13. Pages, navigation, the head, and files
- **L18897**: 14. Markup, built-in components, bindings and styling
- **L19109**: 15. The platform: new builds, offline, workers, web push and installing
- **L19639**: 16. Observability: logs, metrics, traces and browser logs
- **L19771**: 17. Configuration, setting by setting
- **L20071**: 18. Hosts, browsers, downloads and the wire
- **L20463**: 19. Tests
- **L20639**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21090**: The names table

## L22672: The graph
- **L22689**: Sections
- **L22727**: Related topics in other tabs
- **L22742**: 1. The idea on one page
- **L22962**: 2. Words
- **L23042**: 3. Inputs and keys
- **L23195**: 4. Pages: copies and the two answers
- **L23858**: 5. Copies over time: validity and freshness
- **L24015**: 6. Where code may run: places, client files and packages
- **L24177**: 7. Reaction speed: the one measure
- **L24255**: 8. Loading ahead
- **L24349**: 9. Trips
- **L24501**: 10. Privacy: nothing of one visitor reaches another
- **L24591**: 11. Failures: where they show
- **L24727**: 12. Streams, Stop and built-in components
- **L24823**: 13. Forms, passwords and drafts
- **L24940**: 14. Offline, the service worker, push, install and workers
- **L25071**: 15. Download size, browsers and dates
- **L25191**: 16. Errors: one rule
- **L25358**: 17. Lifecycles
- **L25500**: 18. Hover, laros inspect and the build report
- **L25660**: 19. Where the graph sits in the pipeline
- **L25684**: 20. Nodes and bodies
- **L25747**: 21. Links
- **L25783**: 22. Facts
- **L26088**: 23. What links become: the mechanism table
- **L26241**: 24. Server code: the schedule
- **L26339**: 25. Building it, and keeping it current
- **L26396**: 26. The items marked later

## L26590: Compiler
- **L26596**: Sections
- **L26621**: Related topics in other tabs
- **L26633**: 1. What this tab is
- **L26666**: 2. The pipeline
- **L26722**: 3. Five details
- **L26798**: 4. Error nodes
- **L26823**: 5. The graph, as a stage
- **L26844**: 6. What the compiler reads from outside
- **L26872**: 7. Lowering and the emitters: the two output forms
- **L27914**: 8. The language server
- **L27975**: 9. Incremental builds and the 50 ms target
- **L28749**: 10. The front end
- **L29722**: 11. Type checking
- **L30514**: 12. Diagnostics
- **L30999**: 13. The fact engine
- **L31996**: 14. Keys and the route graph
- **L32910**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33964**: 16. Styles and content
- **L34854**: 17. The server runtime: how a server builds and sends a page
- **L36201**: 18. The browser runtime, and the other modules
- **L37479**: 19. The tools built on the compiler
- **L38474**: 20. The parse-back check

## L39284: Runtime
- **L39302**: Sections
- **L39319**: Related topics in other tabs
- **L39335**: Tasks, lifetimes and modules
- **L39415**: Calls and the envelope
- **L39585**: The wire format
- **L39781**: Frames
- **L39947**: The browser runtime: attaching and updating
- **L40110**: Failures and retries
- **L40330**: Writes and idempotency
- **L40515**: The outbox
- **L40563**: Jobs
- **L40661**: Identity in the runtime
- **L40786**: The service worker and the device store
- **L40912**: The server process

## L40993: Security
- **L40999**: Sections
- **L41015**: Related topics in other tabs
- **L41028**: What it protects against
- **L41083**: Trust boundaries
- **L41137**: Providers
- **L41282**: Endpoints and authority
- **L41363**: Page gates
- **L41468**: Owners
- **L41555**: Sensitive data
- **L41641**: Requests from other sites
- **L41744**: Output and the Content Security Policy
- **L41842**: Outside services and webhooks
- **L41935**: What isn't covered yet

## L41989: Deployment
- **L41995**: Sections
- **L42009**: Related topics in other tabs
- **L42022**: What outlives a build
- **L42046**: Hosts and their places
- **L42119**: Place properties
- **L42164**: The manifest
- **L42368**: The compatibility window
- **L42596**: The update flow
- **L42603**: Stored data and time
- **L42622**: Build output
- **L42664**: The build report

## L42776: Technology we reuse
- **L42782**: What Laros builds
- **L42797**: Compiler and editor tools
- **L42827**: Build and server
- **L42843**: Browser runtime
- **L42861**: Data, jobs and storage
- **L42872**: Assets, content and translations
- **L42888**: Quality, testing and observability
- **L42901**: Browser features
- **L42920**: Standards
- **L42934**: Where each tool runs
- **L42956**: Hosts
- **L42962**: Rules for reused tools

## L43037: Roadmap and open questions
- **L43041**: Sections
- **L43052**: What ships when
- **L43148**: Known gaps
- **L43217**: Awaiting confirmation
- **L43237**: Open questions, in blocking order
- **L43259**: Known risks
- **L43332**: Settle while building
