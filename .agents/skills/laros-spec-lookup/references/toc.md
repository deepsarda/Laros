# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43240 lines). Use exact line numbers with `read_file`.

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
- **L7882**: Types
- **L9012**: Declarations
- **L9705**: Expressions
- **L10316**: Statements
- **L10683**: Patterns
- **L10894**: Errors
- **L11087**: Markup
- **L11726**: Styles
- **L11951**: Effects and contexts
- **L12393**: Modules
- **L12881**: Attributes

## L13028: API reference
- **L13036**: Sections
- **L13066**: Related topics in other tabs
- **L13078**: How to read an entry
- **L13101**: The rules every API follows
- **L13131**: One name for one concept
- **L13165**: The example app
- **L13291**: 1. Values: the built-in types and their members
- **L13893**: 2. Failures: results, errors, statuses and deadlines
- **L14165**: 3. The common modules
- **L14471**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14734**: 5. Server functions, endpoints and raw routes
- **L15370**: 6. Sign-in, providers and cookies
- **L16340**: 7. Other services: `http` and npm packages
- **L16857**: 8. Data: the database, tags and freshness
- **L16922**: 9. Live values: reads, streams and their states
- **L17008**: 10. Actions, saves and streams
- **L17685**: 11. Forms, drafts and uploads
- **L18092**: 12. Components, state and the browser
- **L18323**: 13. Pages, navigation, the head, and files
- **L18788**: 14. Markup, built-in components, bindings and styling
- **L19000**: 15. The platform: new builds, offline, workers, web push and installing
- **L19530**: 16. Observability: logs, metrics, traces and browser logs
- **L19662**: 17. Configuration, setting by setting
- **L19962**: 18. Hosts, browsers, downloads and the wire
- **L20354**: 19. Tests
- **L20530**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20981**: The names table

## L22563: The graph
- **L22580**: Sections
- **L22618**: Related topics in other tabs
- **L22633**: 1. The idea on one page
- **L22853**: 2. Words
- **L22933**: 3. Inputs and keys
- **L23086**: 4. Pages: copies and the two answers
- **L23749**: 5. Copies over time: validity and freshness
- **L23906**: 6. Where code may run: places, client files and packages
- **L24068**: 7. Reaction speed: the one measure
- **L24146**: 8. Loading ahead
- **L24240**: 9. Trips
- **L24392**: 10. Privacy: nothing of one visitor reaches another
- **L24482**: 11. Failures: where they show
- **L24618**: 12. Streams, Stop and built-in components
- **L24714**: 13. Forms, passwords and drafts
- **L24831**: 14. Offline, the service worker, push, install and workers
- **L24962**: 15. Download size, browsers and dates
- **L25082**: 16. Errors: one rule
- **L25249**: 17. Lifecycles
- **L25391**: 18. Hover, laros inspect and the build report
- **L25551**: 19. Where the graph sits in the pipeline
- **L25575**: 20. Nodes and bodies
- **L25638**: 21. Links
- **L25674**: 22. Facts
- **L25979**: 23. What links become: the mechanism table
- **L26132**: 24. Server code: the schedule
- **L26230**: 25. Building it, and keeping it current
- **L26287**: 26. The items marked later

## L26481: Compiler
- **L26487**: Sections
- **L26512**: Related topics in other tabs
- **L26524**: 1. What this tab is
- **L26557**: 2. The pipeline
- **L26613**: 3. Five details
- **L26689**: 4. Error nodes
- **L26714**: 5. The graph, as a stage
- **L26735**: 6. What the compiler reads from outside
- **L26763**: 7. Lowering and the emitters: the two output forms
- **L27805**: 8. The language server
- **L27866**: 9. Incremental builds and the 50 ms target
- **L28640**: 10. The front end
- **L29610**: 11. Type checking
- **L30402**: 12. Diagnostics
- **L30887**: 13. The fact engine
- **L31884**: 14. Keys and the route graph
- **L32798**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33852**: 16. Styles and content
- **L34742**: 17. The server runtime: how a server builds and sends a page
- **L36089**: 18. The browser runtime, and the other modules
- **L37367**: 19. The tools built on the compiler
- **L38365**: 20. The parse-back check

## L39175: Runtime
- **L39193**: Sections
- **L39210**: Related topics in other tabs
- **L39226**: Tasks, lifetimes and modules
- **L39306**: Calls and the envelope
- **L39476**: The wire format
- **L39672**: Frames
- **L39838**: The browser runtime: attaching and updating
- **L40001**: Failures and retries
- **L40221**: Writes and idempotency
- **L40406**: The outbox
- **L40454**: Jobs
- **L40552**: Identity in the runtime
- **L40677**: The service worker and the device store
- **L40803**: The server process

## L40884: Security
- **L40890**: Sections
- **L40906**: Related topics in other tabs
- **L40919**: What it protects against
- **L40974**: Trust boundaries
- **L41028**: Providers
- **L41173**: Endpoints and authority
- **L41254**: Page gates
- **L41359**: Owners
- **L41446**: Sensitive data
- **L41532**: Requests from other sites
- **L41635**: Output and the Content Security Policy
- **L41733**: Outside services and webhooks
- **L41826**: What isn't covered yet

## L41880: Deployment
- **L41886**: Sections
- **L41900**: Related topics in other tabs
- **L41913**: What outlives a build
- **L41937**: Hosts and their places
- **L42010**: Place properties
- **L42055**: The manifest
- **L42259**: The compatibility window
- **L42487**: The update flow
- **L42494**: Stored data and time
- **L42513**: Build output
- **L42555**: The build report

## L42667: Technology we reuse
- **L42673**: What Laros builds
- **L42688**: Compiler and editor tools
- **L42718**: Build and server
- **L42734**: Browser runtime
- **L42752**: Data, jobs and storage
- **L42763**: Assets, content and translations
- **L42779**: Quality, testing and observability
- **L42792**: Browser features
- **L42811**: Standards
- **L42825**: Where each tool runs
- **L42847**: Hosts
- **L42853**: Rules for reused tools

## L42928: Roadmap and open questions
- **L42932**: Sections
- **L42943**: What ships when
- **L43039**: Known gaps
- **L43108**: Awaiting confirmation
- **L43128**: Open questions, in blocking order
- **L43150**: Known risks
- **L43223**: Settle while building
