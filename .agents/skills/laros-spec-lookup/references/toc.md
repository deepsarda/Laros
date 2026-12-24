# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43116 lines). Use exact line numbers with `read_file`.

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
- **L563**: The language
- **L1542**: Pages
- **L2627**: Data
- **L5480**: Delivery
- **L5988**: More features
- **L6575**: Shipping

## L7131: Language specification
- **L7139**: Sections
- **L7157**: Related topics in other tabs
- **L7172**: How to read this specification
- **L7266**: Lexical structure
- **L7840**: Types
- **L8969**: Declarations
- **L9637**: Expressions
- **L10248**: Statements
- **L10615**: Patterns
- **L10826**: Errors
- **L11019**: Markup
- **L11633**: Styles
- **L11858**: Effects and contexts
- **L12300**: Modules
- **L12775**: Attributes

## L12922: API reference
- **L12930**: Sections
- **L12960**: Related topics in other tabs
- **L12972**: How to read an entry
- **L12995**: The rules every API follows
- **L13025**: One name for one concept
- **L13059**: The example app
- **L13185**: 1. Values: the built-in types and their members
- **L13787**: 2. Failures: results, errors, statuses and deadlines
- **L14059**: 3. The common modules
- **L14360**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14623**: 5. Server functions, endpoints and raw routes
- **L15258**: 6. Sign-in, providers and cookies
- **L16228**: 7. Other services: `http` and npm packages
- **L16745**: 8. Data: the database, tags and freshness
- **L16810**: 9. Live values: reads, streams and their states
- **L16896**: 10. Actions, saves and streams
- **L17573**: 11. Forms, drafts and uploads
- **L17980**: 12. Components, state and the browser
- **L18211**: 13. Pages, navigation, the head, and files
- **L18676**: 14. Markup, built-in components, bindings and styling
- **L18888**: 15. The platform: new builds, offline, workers, web push and installing
- **L19418**: 16. Observability: logs, metrics, traces and browser logs
- **L19550**: 17. Configuration, setting by setting
- **L19850**: 18. Hosts, browsers, downloads and the wire
- **L20242**: 19. Tests
- **L20418**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20868**: The names table

## L22450: The graph
- **L22467**: Sections
- **L22505**: Related topics in other tabs
- **L22520**: 1. The idea on one page
- **L22740**: 2. Words
- **L22820**: 3. Inputs and keys
- **L22973**: 4. Pages: copies and the two answers
- **L23636**: 5. Copies over time: validity and freshness
- **L23793**: 6. Where code may run: places, client files and packages
- **L23955**: 7. Reaction speed: the one measure
- **L24033**: 8. Loading ahead
- **L24127**: 9. Trips
- **L24279**: 10. Privacy: nothing of one visitor reaches another
- **L24369**: 11. Failures: where they show
- **L24505**: 12. Streams, Stop and built-in components
- **L24601**: 13. Forms, passwords and drafts
- **L24718**: 14. Offline, the service worker, push, install and workers
- **L24849**: 15. Download size, browsers and dates
- **L24969**: 16. Errors: one rule
- **L25136**: 17. Lifecycles
- **L25278**: 18. Hover, laros inspect and the build report
- **L25438**: 19. Where the graph sits in the pipeline
- **L25462**: 20. Nodes and bodies
- **L25525**: 21. Links
- **L25561**: 22. Facts
- **L25866**: 23. What links become: the mechanism table
- **L26019**: 24. Server code: the schedule
- **L26117**: 25. Building it, and keeping it current
- **L26174**: 26. The items marked later

## L26368: Compiler
- **L26374**: Sections
- **L26399**: Related topics in other tabs
- **L26411**: 1. What this tab is
- **L26444**: 2. The pipeline
- **L26500**: 3. Five details
- **L26576**: 4. Error nodes
- **L26601**: 5. The graph, as a stage
- **L26622**: 6. What the compiler reads from outside
- **L26650**: 7. Lowering and the emitters: the two output forms
- **L27692**: 8. The language server
- **L27753**: 9. Incremental builds and the 50 ms target
- **L28527**: 10. The front end
- **L29491**: 11. Type checking
- **L30283**: 12. Diagnostics
- **L30763**: 13. The fact engine
- **L31760**: 14. Keys and the route graph
- **L32674**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33728**: 16. Styles and content
- **L34618**: 17. The server runtime: how a server builds and sends a page
- **L35965**: 18. The browser runtime, and the other modules
- **L37243**: 19. The tools built on the compiler
- **L38241**: 20. The parse-back check

## L39051: Runtime
- **L39069**: Sections
- **L39086**: Related topics in other tabs
- **L39102**: Tasks, lifetimes and modules
- **L39182**: Calls and the envelope
- **L39352**: The wire format
- **L39548**: Frames
- **L39714**: The browser runtime: attaching and updating
- **L39877**: Failures and retries
- **L40097**: Writes and idempotency
- **L40282**: The outbox
- **L40330**: Jobs
- **L40428**: Identity in the runtime
- **L40553**: The service worker and the device store
- **L40679**: The server process

## L40760: Security
- **L40766**: Sections
- **L40782**: Related topics in other tabs
- **L40795**: What it protects against
- **L40850**: Trust boundaries
- **L40904**: Providers
- **L41049**: Endpoints and authority
- **L41130**: Page gates
- **L41235**: Owners
- **L41322**: Sensitive data
- **L41408**: Requests from other sites
- **L41511**: Output and the Content Security Policy
- **L41609**: Outside services and webhooks
- **L41702**: What isn't covered yet

## L41756: Deployment
- **L41762**: Sections
- **L41776**: Related topics in other tabs
- **L41789**: What outlives a build
- **L41813**: Hosts and their places
- **L41886**: Place properties
- **L41931**: The manifest
- **L42135**: The compatibility window
- **L42363**: The update flow
- **L42370**: Stored data and time
- **L42389**: Build output
- **L42431**: The build report

## L42543: Technology we reuse
- **L42549**: What Laros builds
- **L42564**: Compiler and editor tools
- **L42594**: Build and server
- **L42610**: Browser runtime
- **L42628**: Data, jobs and storage
- **L42639**: Assets, content and translations
- **L42655**: Quality, testing and observability
- **L42668**: Browser features
- **L42687**: Standards
- **L42701**: Where each tool runs
- **L42723**: Hosts
- **L42729**: Rules for reused tools

## L42804: Roadmap and open questions
- **L42808**: Sections
- **L42819**: What ships when
- **L42915**: Known gaps
- **L42984**: Awaiting confirmation
- **L43004**: Open questions, in blocking order
- **L43026**: Known risks
- **L43099**: Settle while building
