# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43599 lines). Use exact line numbers with `read_file`.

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
- **L9840**: Expressions
- **L10471**: Statements
- **L10840**: Patterns
- **L11062**: Errors
- **L11256**: Markup
- **L11932**: Styles
- **L12157**: Effects and contexts
- **L12601**: Modules
- **L13069**: Attributes

## L13216: API reference
- **L13224**: Sections
- **L13254**: Related topics in other tabs
- **L13266**: How to read an entry
- **L13289**: The rules every API follows
- **L13319**: One name for one concept
- **L13353**: The example app
- **L13479**: 1. Values: the built-in types and their members
- **L14101**: 2. Failures: results, errors, statuses and deadlines
- **L14374**: 3. The common modules
- **L14684**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14953**: 5. Server functions, endpoints and raw routes
- **L15592**: 6. Sign-in, providers and cookies
- **L16562**: 7. Other services: `http` and npm packages
- **L17119**: 8. Data: the database, tags and freshness
- **L17184**: 9. Live values: reads, streams and their states
- **L17270**: 10. Actions, saves and streams
- **L17978**: 11. Forms, drafts and uploads
- **L18386**: 12. Components, state and the browser
- **L18617**: 13. Pages, navigation, the head, and files
- **L19093**: 14. Markup, built-in components, bindings and styling
- **L19307**: 15. The platform: new builds, offline, workers, web push and installing
- **L19847**: 16. Observability: logs, metrics, traces and browser logs
- **L19979**: 17. Configuration, setting by setting
- **L20297**: 18. Hosts, browsers, downloads and the wire
- **L20689**: 19. Tests
- **L20878**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21343**: The names table

## L22950: The graph
- **L22967**: Sections
- **L23005**: Related topics in other tabs
- **L23020**: 1. The idea on one page
- **L23240**: 2. Words
- **L23320**: 3. Inputs and keys
- **L23473**: 4. Pages: copies and the two answers
- **L24136**: 5. Copies over time: validity and freshness
- **L24293**: 6. Where code may run: places, client files and packages
- **L24455**: 7. Reaction speed: the one measure
- **L24533**: 8. Loading ahead
- **L24627**: 9. Trips
- **L24779**: 10. Privacy: nothing of one visitor reaches another
- **L24869**: 11. Failures: where they show
- **L25005**: 12. Streams, Stop and built-in components
- **L25101**: 13. Forms, passwords and drafts
- **L25218**: 14. Offline, the service worker, push, install and workers
- **L25349**: 15. Download size, browsers and dates
- **L25469**: 16. Errors: one rule
- **L25636**: 17. Lifecycles
- **L25778**: 18. Hover, laros inspect and the build report
- **L25938**: 19. Where the graph sits in the pipeline
- **L25962**: 20. Nodes and bodies
- **L26025**: 21. Links
- **L26061**: 22. Facts
- **L26366**: 23. What links become: the mechanism table
- **L26519**: 24. Server code: the schedule
- **L26617**: 25. Building it, and keeping it current
- **L26674**: 26. The items marked later

## L26868: Compiler
- **L26874**: Sections
- **L26899**: Related topics in other tabs
- **L26911**: 1. What this tab is
- **L26944**: 2. The pipeline
- **L27000**: 3. Five details
- **L27077**: 4. Error nodes
- **L27102**: 5. The graph, as a stage
- **L27123**: 6. What the compiler reads from outside
- **L27153**: 7. Lowering and the emitters: the two output forms
- **L28195**: 8. The language server
- **L28256**: 9. Incremental builds and the 50 ms target
- **L29031**: 10. The front end
- **L30013**: 11. Type checking
- **L30789**: 12. Diagnostics
- **L31290**: 13. The fact engine
- **L32287**: 14. Keys and the route graph
- **L33201**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34255**: 16. Styles and content
- **L35145**: 17. The server runtime: how a server builds and sends a page
- **L36492**: 18. The browser runtime, and the other modules
- **L37771**: 19. The tools built on the compiler
- **L38769**: 20. The parse-back check

## L39536: Runtime
- **L39554**: Sections
- **L39571**: Related topics in other tabs
- **L39587**: Tasks, lifetimes and modules
- **L39667**: Calls and the envelope
- **L39837**: The wire format
- **L40033**: Frames
- **L40199**: The browser runtime: attaching and updating
- **L40362**: Failures and retries
- **L40582**: Writes and idempotency
- **L40767**: The outbox
- **L40815**: Jobs
- **L40913**: Identity in the runtime
- **L41038**: The service worker and the device store
- **L41164**: The server process

## L41245: Security
- **L41251**: Sections
- **L41267**: Related topics in other tabs
- **L41280**: What it protects against
- **L41335**: Trust boundaries
- **L41389**: Providers
- **L41534**: Endpoints and authority
- **L41615**: Page gates
- **L41720**: Owners
- **L41807**: Sensitive data
- **L41893**: Requests from other sites
- **L41996**: Output and the Content Security Policy
- **L42094**: Outside services and webhooks
- **L42187**: What isn't covered yet

## L42241: Deployment
- **L42247**: Sections
- **L42261**: Related topics in other tabs
- **L42274**: What outlives a build
- **L42298**: Hosts and their places
- **L42371**: Place properties
- **L42416**: The manifest
- **L42620**: The compatibility window
- **L42848**: The update flow
- **L42855**: Stored data and time
- **L42874**: Build output
- **L42916**: The build report

## L43028: Technology we reuse
- **L43034**: What Laros builds
- **L43049**: Compiler and editor tools
- **L43078**: Build and server
- **L43094**: Browser runtime
- **L43112**: Data, jobs and storage
- **L43123**: Assets, content and translations
- **L43139**: Quality, testing and observability
- **L43152**: Browser features
- **L43171**: Standards
- **L43185**: Where each tool runs
- **L43207**: Hosts
- **L43213**: Rules for reused tools

## L43287: Roadmap and open questions
- **L43291**: Sections
- **L43302**: What ships when
- **L43398**: Known gaps
- **L43467**: Awaiting confirmation
- **L43487**: Open questions, in blocking order
- **L43509**: Known risks
- **L43582**: Settle while building
