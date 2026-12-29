# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43529 lines). Use exact line numbers with `read_file`.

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

## L22804: The graph
- **L22821**: Sections
- **L22859**: Related topics in other tabs
- **L22874**: 1. The idea on one page
- **L23094**: 2. Words
- **L23174**: 3. Inputs and keys
- **L23327**: 4. Pages: copies and the two answers
- **L23990**: 5. Copies over time: validity and freshness
- **L24147**: 6. Where code may run: places, client files and packages
- **L24309**: 7. Reaction speed: the one measure
- **L24387**: 8. Loading ahead
- **L24481**: 9. Trips
- **L24633**: 10. Privacy: nothing of one visitor reaches another
- **L24723**: 11. Failures: where they show
- **L24859**: 12. Streams, Stop and built-in components
- **L24955**: 13. Forms, passwords and drafts
- **L25072**: 14. Offline, the service worker, push, install and workers
- **L25203**: 15. Download size, browsers and dates
- **L25323**: 16. Errors: one rule
- **L25490**: 17. Lifecycles
- **L25632**: 18. Hover, laros inspect and the build report
- **L25792**: 19. Where the graph sits in the pipeline
- **L25816**: 20. Nodes and bodies
- **L25879**: 21. Links
- **L25915**: 22. Facts
- **L26220**: 23. What links become: the mechanism table
- **L26373**: 24. Server code: the schedule
- **L26471**: 25. Building it, and keeping it current
- **L26528**: 26. The items marked later

## L26722: Compiler
- **L26728**: Sections
- **L26753**: Related topics in other tabs
- **L26765**: 1. What this tab is
- **L26798**: 2. The pipeline
- **L26854**: 3. Five details
- **L26930**: 4. Error nodes
- **L26955**: 5. The graph, as a stage
- **L26976**: 6. What the compiler reads from outside
- **L27006**: 7. Lowering and the emitters: the two output forms
- **L28048**: 8. The language server
- **L28109**: 9. Incremental builds and the 50 ms target
- **L28885**: 10. The front end
- **L29865**: 11. Type checking
- **L30657**: 12. Diagnostics
- **L31160**: 13. The fact engine
- **L32157**: 14. Keys and the route graph
- **L33071**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34125**: 16. Styles and content
- **L35015**: 17. The server runtime: how a server builds and sends a page
- **L36362**: 18. The browser runtime, and the other modules
- **L37641**: 19. The tools built on the compiler
- **L38639**: 20. The parse-back check

## L39464: Runtime
- **L39482**: Sections
- **L39499**: Related topics in other tabs
- **L39515**: Tasks, lifetimes and modules
- **L39595**: Calls and the envelope
- **L39765**: The wire format
- **L39961**: Frames
- **L40127**: The browser runtime: attaching and updating
- **L40290**: Failures and retries
- **L40510**: Writes and idempotency
- **L40695**: The outbox
- **L40743**: Jobs
- **L40841**: Identity in the runtime
- **L40966**: The service worker and the device store
- **L41092**: The server process

## L41173: Security
- **L41179**: Sections
- **L41195**: Related topics in other tabs
- **L41208**: What it protects against
- **L41263**: Trust boundaries
- **L41317**: Providers
- **L41462**: Endpoints and authority
- **L41543**: Page gates
- **L41648**: Owners
- **L41735**: Sensitive data
- **L41821**: Requests from other sites
- **L41924**: Output and the Content Security Policy
- **L42022**: Outside services and webhooks
- **L42115**: What isn't covered yet

## L42169: Deployment
- **L42175**: Sections
- **L42189**: Related topics in other tabs
- **L42202**: What outlives a build
- **L42226**: Hosts and their places
- **L42299**: Place properties
- **L42344**: The manifest
- **L42548**: The compatibility window
- **L42776**: The update flow
- **L42783**: Stored data and time
- **L42802**: Build output
- **L42844**: The build report

## L42956: Technology we reuse
- **L42962**: What Laros builds
- **L42977**: Compiler and editor tools
- **L43007**: Build and server
- **L43023**: Browser runtime
- **L43041**: Data, jobs and storage
- **L43052**: Assets, content and translations
- **L43068**: Quality, testing and observability
- **L43081**: Browser features
- **L43100**: Standards
- **L43114**: Where each tool runs
- **L43136**: Hosts
- **L43142**: Rules for reused tools

## L43217: Roadmap and open questions
- **L43221**: Sections
- **L43232**: What ships when
- **L43328**: Known gaps
- **L43397**: Awaiting confirmation
- **L43417**: Open questions, in blocking order
- **L43439**: Known risks
- **L43512**: Settle while building
