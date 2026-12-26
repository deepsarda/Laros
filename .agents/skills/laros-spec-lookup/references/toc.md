# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43267 lines). Use exact line numbers with `read_file`.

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
- **L7881**: Types
- **L9012**: Declarations
- **L9724**: Expressions
- **L10334**: Statements
- **L10699**: Patterns
- **L10911**: Errors
- **L11104**: Markup
- **L11743**: Styles
- **L11968**: Effects and contexts
- **L12410**: Modules
- **L12905**: Attributes

## L13052: API reference
- **L13060**: Sections
- **L13090**: Related topics in other tabs
- **L13102**: How to read an entry
- **L13125**: The rules every API follows
- **L13155**: One name for one concept
- **L13189**: The example app
- **L13315**: 1. Values: the built-in types and their members
- **L13917**: 2. Failures: results, errors, statuses and deadlines
- **L14189**: 3. The common modules
- **L14497**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14760**: 5. Server functions, endpoints and raw routes
- **L15396**: 6. Sign-in, providers and cookies
- **L16366**: 7. Other services: `http` and npm packages
- **L16883**: 8. Data: the database, tags and freshness
- **L16948**: 9. Live values: reads, streams and their states
- **L17034**: 10. Actions, saves and streams
- **L17711**: 11. Forms, drafts and uploads
- **L18118**: 12. Components, state and the browser
- **L18349**: 13. Pages, navigation, the head, and files
- **L18814**: 14. Markup, built-in components, bindings and styling
- **L19026**: 15. The platform: new builds, offline, workers, web push and installing
- **L19556**: 16. Observability: logs, metrics, traces and browser logs
- **L19688**: 17. Configuration, setting by setting
- **L19988**: 18. Hosts, browsers, downloads and the wire
- **L20380**: 19. Tests
- **L20556**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21007**: The names table

## L22589: The graph
- **L22606**: Sections
- **L22644**: Related topics in other tabs
- **L22659**: 1. The idea on one page
- **L22879**: 2. Words
- **L22959**: 3. Inputs and keys
- **L23112**: 4. Pages: copies and the two answers
- **L23775**: 5. Copies over time: validity and freshness
- **L23932**: 6. Where code may run: places, client files and packages
- **L24094**: 7. Reaction speed: the one measure
- **L24172**: 8. Loading ahead
- **L24266**: 9. Trips
- **L24418**: 10. Privacy: nothing of one visitor reaches another
- **L24508**: 11. Failures: where they show
- **L24644**: 12. Streams, Stop and built-in components
- **L24740**: 13. Forms, passwords and drafts
- **L24857**: 14. Offline, the service worker, push, install and workers
- **L24988**: 15. Download size, browsers and dates
- **L25108**: 16. Errors: one rule
- **L25275**: 17. Lifecycles
- **L25417**: 18. Hover, laros inspect and the build report
- **L25577**: 19. Where the graph sits in the pipeline
- **L25601**: 20. Nodes and bodies
- **L25664**: 21. Links
- **L25700**: 22. Facts
- **L26005**: 23. What links become: the mechanism table
- **L26158**: 24. Server code: the schedule
- **L26256**: 25. Building it, and keeping it current
- **L26313**: 26. The items marked later

## L26507: Compiler
- **L26513**: Sections
- **L26538**: Related topics in other tabs
- **L26550**: 1. What this tab is
- **L26583**: 2. The pipeline
- **L26639**: 3. Five details
- **L26715**: 4. Error nodes
- **L26740**: 5. The graph, as a stage
- **L26761**: 6. What the compiler reads from outside
- **L26789**: 7. Lowering and the emitters: the two output forms
- **L27831**: 8. The language server
- **L27892**: 9. Incremental builds and the 50 ms target
- **L28666**: 10. The front end
- **L29637**: 11. Type checking
- **L30429**: 12. Diagnostics
- **L30914**: 13. The fact engine
- **L31911**: 14. Keys and the route graph
- **L32825**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33879**: 16. Styles and content
- **L34769**: 17. The server runtime: how a server builds and sends a page
- **L36116**: 18. The browser runtime, and the other modules
- **L37394**: 19. The tools built on the compiler
- **L38392**: 20. The parse-back check

## L39202: Runtime
- **L39220**: Sections
- **L39237**: Related topics in other tabs
- **L39253**: Tasks, lifetimes and modules
- **L39333**: Calls and the envelope
- **L39503**: The wire format
- **L39699**: Frames
- **L39865**: The browser runtime: attaching and updating
- **L40028**: Failures and retries
- **L40248**: Writes and idempotency
- **L40433**: The outbox
- **L40481**: Jobs
- **L40579**: Identity in the runtime
- **L40704**: The service worker and the device store
- **L40830**: The server process

## L40911: Security
- **L40917**: Sections
- **L40933**: Related topics in other tabs
- **L40946**: What it protects against
- **L41001**: Trust boundaries
- **L41055**: Providers
- **L41200**: Endpoints and authority
- **L41281**: Page gates
- **L41386**: Owners
- **L41473**: Sensitive data
- **L41559**: Requests from other sites
- **L41662**: Output and the Content Security Policy
- **L41760**: Outside services and webhooks
- **L41853**: What isn't covered yet

## L41907: Deployment
- **L41913**: Sections
- **L41927**: Related topics in other tabs
- **L41940**: What outlives a build
- **L41964**: Hosts and their places
- **L42037**: Place properties
- **L42082**: The manifest
- **L42286**: The compatibility window
- **L42514**: The update flow
- **L42521**: Stored data and time
- **L42540**: Build output
- **L42582**: The build report

## L42694: Technology we reuse
- **L42700**: What Laros builds
- **L42715**: Compiler and editor tools
- **L42745**: Build and server
- **L42761**: Browser runtime
- **L42779**: Data, jobs and storage
- **L42790**: Assets, content and translations
- **L42806**: Quality, testing and observability
- **L42819**: Browser features
- **L42838**: Standards
- **L42852**: Where each tool runs
- **L42874**: Hosts
- **L42880**: Rules for reused tools

## L42955: Roadmap and open questions
- **L42959**: Sections
- **L42970**: What ships when
- **L43066**: Known gaps
- **L43135**: Awaiting confirmation
- **L43155**: Open questions, in blocking order
- **L43177**: Known risks
- **L43250**: Settle while building
