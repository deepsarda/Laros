# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43409 lines). Use exact line numbers with `read_file`.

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
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9087**: Declarations
- **L9809**: Expressions
- **L10420**: Statements
- **L10788**: Patterns
- **L11000**: Errors
- **L11193**: Markup
- **L11856**: Styles
- **L12081**: Effects and contexts
- **L12523**: Modules
- **L13019**: Attributes

## L13166: API reference
- **L13174**: Sections
- **L13204**: Related topics in other tabs
- **L13216**: How to read an entry
- **L13239**: The rules every API follows
- **L13269**: One name for one concept
- **L13303**: The example app
- **L13429**: 1. Values: the built-in types and their members
- **L14031**: 2. Failures: results, errors, statuses and deadlines
- **L14303**: 3. The common modules
- **L14611**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14877**: 5. Server functions, endpoints and raw routes
- **L15513**: 6. Sign-in, providers and cookies
- **L16483**: 7. Other services: `http` and npm packages
- **L17000**: 8. Data: the database, tags and freshness
- **L17065**: 9. Live values: reads, streams and their states
- **L17151**: 10. Actions, saves and streams
- **L17828**: 11. Forms, drafts and uploads
- **L18235**: 12. Components, state and the browser
- **L18466**: 13. Pages, navigation, the head, and files
- **L18931**: 14. Markup, built-in components, bindings and styling
- **L19143**: 15. The platform: new builds, offline, workers, web push and installing
- **L19673**: 16. Observability: logs, metrics, traces and browser logs
- **L19805**: 17. Configuration, setting by setting
- **L20105**: 18. Hosts, browsers, downloads and the wire
- **L20497**: 19. Tests
- **L20673**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21124**: The names table

## L22706: The graph
- **L22723**: Sections
- **L22761**: Related topics in other tabs
- **L22776**: 1. The idea on one page
- **L22996**: 2. Words
- **L23076**: 3. Inputs and keys
- **L23229**: 4. Pages: copies and the two answers
- **L23892**: 5. Copies over time: validity and freshness
- **L24049**: 6. Where code may run: places, client files and packages
- **L24211**: 7. Reaction speed: the one measure
- **L24289**: 8. Loading ahead
- **L24383**: 9. Trips
- **L24535**: 10. Privacy: nothing of one visitor reaches another
- **L24625**: 11. Failures: where they show
- **L24761**: 12. Streams, Stop and built-in components
- **L24857**: 13. Forms, passwords and drafts
- **L24974**: 14. Offline, the service worker, push, install and workers
- **L25105**: 15. Download size, browsers and dates
- **L25225**: 16. Errors: one rule
- **L25392**: 17. Lifecycles
- **L25534**: 18. Hover, laros inspect and the build report
- **L25694**: 19. Where the graph sits in the pipeline
- **L25718**: 20. Nodes and bodies
- **L25781**: 21. Links
- **L25817**: 22. Facts
- **L26122**: 23. What links become: the mechanism table
- **L26275**: 24. Server code: the schedule
- **L26373**: 25. Building it, and keeping it current
- **L26430**: 26. The items marked later

## L26624: Compiler
- **L26630**: Sections
- **L26655**: Related topics in other tabs
- **L26667**: 1. What this tab is
- **L26700**: 2. The pipeline
- **L26756**: 3. Five details
- **L26832**: 4. Error nodes
- **L26857**: 5. The graph, as a stage
- **L26878**: 6. What the compiler reads from outside
- **L26906**: 7. Lowering and the emitters: the two output forms
- **L27948**: 8. The language server
- **L28009**: 9. Incremental builds and the 50 ms target
- **L28785**: 10. The front end
- **L29764**: 11. Type checking
- **L30556**: 12. Diagnostics
- **L31059**: 13. The fact engine
- **L32056**: 14. Keys and the route graph
- **L32970**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34024**: 16. Styles and content
- **L34914**: 17. The server runtime: how a server builds and sends a page
- **L36261**: 18. The browser runtime, and the other modules
- **L37539**: 19. The tools built on the compiler
- **L38534**: 20. The parse-back check

## L39344: Runtime
- **L39362**: Sections
- **L39379**: Related topics in other tabs
- **L39395**: Tasks, lifetimes and modules
- **L39475**: Calls and the envelope
- **L39645**: The wire format
- **L39841**: Frames
- **L40007**: The browser runtime: attaching and updating
- **L40170**: Failures and retries
- **L40390**: Writes and idempotency
- **L40575**: The outbox
- **L40623**: Jobs
- **L40721**: Identity in the runtime
- **L40846**: The service worker and the device store
- **L40972**: The server process

## L41053: Security
- **L41059**: Sections
- **L41075**: Related topics in other tabs
- **L41088**: What it protects against
- **L41143**: Trust boundaries
- **L41197**: Providers
- **L41342**: Endpoints and authority
- **L41423**: Page gates
- **L41528**: Owners
- **L41615**: Sensitive data
- **L41701**: Requests from other sites
- **L41804**: Output and the Content Security Policy
- **L41902**: Outside services and webhooks
- **L41995**: What isn't covered yet

## L42049: Deployment
- **L42055**: Sections
- **L42069**: Related topics in other tabs
- **L42082**: What outlives a build
- **L42106**: Hosts and their places
- **L42179**: Place properties
- **L42224**: The manifest
- **L42428**: The compatibility window
- **L42656**: The update flow
- **L42663**: Stored data and time
- **L42682**: Build output
- **L42724**: The build report

## L42836: Technology we reuse
- **L42842**: What Laros builds
- **L42857**: Compiler and editor tools
- **L42887**: Build and server
- **L42903**: Browser runtime
- **L42921**: Data, jobs and storage
- **L42932**: Assets, content and translations
- **L42948**: Quality, testing and observability
- **L42961**: Browser features
- **L42980**: Standards
- **L42994**: Where each tool runs
- **L43016**: Hosts
- **L43022**: Rules for reused tools

## L43097: Roadmap and open questions
- **L43101**: Sections
- **L43112**: What ships when
- **L43208**: Known gaps
- **L43277**: Awaiting confirmation
- **L43297**: Open questions, in blocking order
- **L43319**: Known risks
- **L43392**: Settle while building
