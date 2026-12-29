# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43388 lines). Use exact line numbers with `read_file`.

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
- **L6580**: Shipping

## L7136: Language specification
- **L7144**: Sections
- **L7162**: Related topics in other tabs
- **L7177**: How to read this specification
- **L7273**: Lexical structure
- **L7943**: Types
- **L9074**: Declarations
- **L9793**: Expressions
- **L10404**: Statements
- **L10772**: Patterns
- **L10984**: Errors
- **L11177**: Markup
- **L11840**: Styles
- **L12065**: Effects and contexts
- **L12507**: Modules
- **L13003**: Attributes

## L13150: API reference
- **L13158**: Sections
- **L13188**: Related topics in other tabs
- **L13200**: How to read an entry
- **L13223**: The rules every API follows
- **L13253**: One name for one concept
- **L13287**: The example app
- **L13413**: 1. Values: the built-in types and their members
- **L14015**: 2. Failures: results, errors, statuses and deadlines
- **L14287**: 3. The common modules
- **L14595**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14858**: 5. Server functions, endpoints and raw routes
- **L15494**: 6. Sign-in, providers and cookies
- **L16464**: 7. Other services: `http` and npm packages
- **L16981**: 8. Data: the database, tags and freshness
- **L17046**: 9. Live values: reads, streams and their states
- **L17132**: 10. Actions, saves and streams
- **L17809**: 11. Forms, drafts and uploads
- **L18216**: 12. Components, state and the browser
- **L18447**: 13. Pages, navigation, the head, and files
- **L18912**: 14. Markup, built-in components, bindings and styling
- **L19124**: 15. The platform: new builds, offline, workers, web push and installing
- **L19654**: 16. Observability: logs, metrics, traces and browser logs
- **L19786**: 17. Configuration, setting by setting
- **L20086**: 18. Hosts, browsers, downloads and the wire
- **L20478**: 19. Tests
- **L20654**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21105**: The names table

## L22687: The graph
- **L22704**: Sections
- **L22742**: Related topics in other tabs
- **L22757**: 1. The idea on one page
- **L22977**: 2. Words
- **L23057**: 3. Inputs and keys
- **L23210**: 4. Pages: copies and the two answers
- **L23873**: 5. Copies over time: validity and freshness
- **L24030**: 6. Where code may run: places, client files and packages
- **L24192**: 7. Reaction speed: the one measure
- **L24270**: 8. Loading ahead
- **L24364**: 9. Trips
- **L24516**: 10. Privacy: nothing of one visitor reaches another
- **L24606**: 11. Failures: where they show
- **L24742**: 12. Streams, Stop and built-in components
- **L24838**: 13. Forms, passwords and drafts
- **L24955**: 14. Offline, the service worker, push, install and workers
- **L25086**: 15. Download size, browsers and dates
- **L25206**: 16. Errors: one rule
- **L25373**: 17. Lifecycles
- **L25515**: 18. Hover, laros inspect and the build report
- **L25675**: 19. Where the graph sits in the pipeline
- **L25699**: 20. Nodes and bodies
- **L25762**: 21. Links
- **L25798**: 22. Facts
- **L26103**: 23. What links become: the mechanism table
- **L26256**: 24. Server code: the schedule
- **L26354**: 25. Building it, and keeping it current
- **L26411**: 26. The items marked later

## L26605: Compiler
- **L26611**: Sections
- **L26636**: Related topics in other tabs
- **L26648**: 1. What this tab is
- **L26681**: 2. The pipeline
- **L26737**: 3. Five details
- **L26813**: 4. Error nodes
- **L26838**: 5. The graph, as a stage
- **L26859**: 6. What the compiler reads from outside
- **L26887**: 7. Lowering and the emitters: the two output forms
- **L27929**: 8. The language server
- **L27990**: 9. Incremental builds and the 50 ms target
- **L28764**: 10. The front end
- **L29743**: 11. Type checking
- **L30535**: 12. Diagnostics
- **L31038**: 13. The fact engine
- **L32035**: 14. Keys and the route graph
- **L32949**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34003**: 16. Styles and content
- **L34893**: 17. The server runtime: how a server builds and sends a page
- **L36240**: 18. The browser runtime, and the other modules
- **L37518**: 19. The tools built on the compiler
- **L38513**: 20. The parse-back check

## L39323: Runtime
- **L39341**: Sections
- **L39358**: Related topics in other tabs
- **L39374**: Tasks, lifetimes and modules
- **L39454**: Calls and the envelope
- **L39624**: The wire format
- **L39820**: Frames
- **L39986**: The browser runtime: attaching and updating
- **L40149**: Failures and retries
- **L40369**: Writes and idempotency
- **L40554**: The outbox
- **L40602**: Jobs
- **L40700**: Identity in the runtime
- **L40825**: The service worker and the device store
- **L40951**: The server process

## L41032: Security
- **L41038**: Sections
- **L41054**: Related topics in other tabs
- **L41067**: What it protects against
- **L41122**: Trust boundaries
- **L41176**: Providers
- **L41321**: Endpoints and authority
- **L41402**: Page gates
- **L41507**: Owners
- **L41594**: Sensitive data
- **L41680**: Requests from other sites
- **L41783**: Output and the Content Security Policy
- **L41881**: Outside services and webhooks
- **L41974**: What isn't covered yet

## L42028: Deployment
- **L42034**: Sections
- **L42048**: Related topics in other tabs
- **L42061**: What outlives a build
- **L42085**: Hosts and their places
- **L42158**: Place properties
- **L42203**: The manifest
- **L42407**: The compatibility window
- **L42635**: The update flow
- **L42642**: Stored data and time
- **L42661**: Build output
- **L42703**: The build report

## L42815: Technology we reuse
- **L42821**: What Laros builds
- **L42836**: Compiler and editor tools
- **L42866**: Build and server
- **L42882**: Browser runtime
- **L42900**: Data, jobs and storage
- **L42911**: Assets, content and translations
- **L42927**: Quality, testing and observability
- **L42940**: Browser features
- **L42959**: Standards
- **L42973**: Where each tool runs
- **L42995**: Hosts
- **L43001**: Rules for reused tools

## L43076: Roadmap and open questions
- **L43080**: Sections
- **L43091**: What ships when
- **L43187**: Known gaps
- **L43256**: Awaiting confirmation
- **L43276**: Open questions, in blocking order
- **L43298**: Known risks
- **L43371**: Settle while building
