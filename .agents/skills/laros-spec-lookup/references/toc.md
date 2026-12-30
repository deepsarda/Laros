# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43638 lines). Use exact line numbers with `read_file`.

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
- **L9838**: Expressions
- **L10468**: Statements
- **L10837**: Patterns
- **L11059**: Errors
- **L11253**: Markup
- **L11929**: Styles
- **L12154**: Effects and contexts
- **L12598**: Modules
- **L13096**: Attributes

## L13243: API reference
- **L13251**: Sections
- **L13281**: Related topics in other tabs
- **L13293**: How to read an entry
- **L13316**: The rules every API follows
- **L13346**: One name for one concept
- **L13380**: The example app
- **L13506**: 1. Values: the built-in types and their members
- **L14127**: 2. Failures: results, errors, statuses and deadlines
- **L14399**: 3. The common modules
- **L14709**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14978**: 5. Server functions, endpoints and raw routes
- **L15617**: 6. Sign-in, providers and cookies
- **L16587**: 7. Other services: `http` and npm packages
- **L17135**: 8. Data: the database, tags and freshness
- **L17200**: 9. Live values: reads, streams and their states
- **L17286**: 10. Actions, saves and streams
- **L17994**: 11. Forms, drafts and uploads
- **L18402**: 12. Components, state and the browser
- **L18633**: 13. Pages, navigation, the head, and files
- **L19109**: 14. Markup, built-in components, bindings and styling
- **L19323**: 15. The platform: new builds, offline, workers, web push and installing
- **L19863**: 16. Observability: logs, metrics, traces and browser logs
- **L19995**: 17. Configuration, setting by setting
- **L20313**: 18. Hosts, browsers, downloads and the wire
- **L20705**: 19. Tests
- **L20894**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21359**: The names table

## L22965: The graph
- **L22982**: Sections
- **L23020**: Related topics in other tabs
- **L23035**: 1. The idea on one page
- **L23255**: 2. Words
- **L23335**: 3. Inputs and keys
- **L23488**: 4. Pages: copies and the two answers
- **L24151**: 5. Copies over time: validity and freshness
- **L24308**: 6. Where code may run: places, client files and packages
- **L24470**: 7. Reaction speed: the one measure
- **L24548**: 8. Loading ahead
- **L24642**: 9. Trips
- **L24794**: 10. Privacy: nothing of one visitor reaches another
- **L24884**: 11. Failures: where they show
- **L25020**: 12. Streams, Stop and built-in components
- **L25116**: 13. Forms, passwords and drafts
- **L25233**: 14. Offline, the service worker, push, install and workers
- **L25364**: 15. Download size, browsers and dates
- **L25484**: 16. Errors: one rule
- **L25651**: 17. Lifecycles
- **L25793**: 18. Hover, laros inspect and the build report
- **L25953**: 19. Where the graph sits in the pipeline
- **L25977**: 20. Nodes and bodies
- **L26040**: 21. Links
- **L26076**: 22. Facts
- **L26381**: 23. What links become: the mechanism table
- **L26534**: 24. Server code: the schedule
- **L26632**: 25. Building it, and keeping it current
- **L26689**: 26. The items marked later

## L26883: Compiler
- **L26889**: Sections
- **L26914**: Related topics in other tabs
- **L26926**: 1. What this tab is
- **L26959**: 2. The pipeline
- **L27015**: 3. Five details
- **L27092**: 4. Error nodes
- **L27117**: 5. The graph, as a stage
- **L27138**: 6. What the compiler reads from outside
- **L27168**: 7. Lowering and the emitters: the two output forms
- **L28210**: 8. The language server
- **L28271**: 9. Incremental builds and the 50 ms target
- **L29047**: 10. The front end
- **L30029**: 11. Type checking
- **L30827**: 12. Diagnostics
- **L31329**: 13. The fact engine
- **L32326**: 14. Keys and the route graph
- **L33240**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34294**: 16. Styles and content
- **L35184**: 17. The server runtime: how a server builds and sends a page
- **L36531**: 18. The browser runtime, and the other modules
- **L37810**: 19. The tools built on the compiler
- **L38808**: 20. The parse-back check

## L39575: Runtime
- **L39593**: Sections
- **L39610**: Related topics in other tabs
- **L39626**: Tasks, lifetimes and modules
- **L39706**: Calls and the envelope
- **L39876**: The wire format
- **L40072**: Frames
- **L40238**: The browser runtime: attaching and updating
- **L40401**: Failures and retries
- **L40621**: Writes and idempotency
- **L40806**: The outbox
- **L40854**: Jobs
- **L40952**: Identity in the runtime
- **L41077**: The service worker and the device store
- **L41203**: The server process

## L41284: Security
- **L41290**: Sections
- **L41306**: Related topics in other tabs
- **L41319**: What it protects against
- **L41374**: Trust boundaries
- **L41428**: Providers
- **L41573**: Endpoints and authority
- **L41654**: Page gates
- **L41759**: Owners
- **L41846**: Sensitive data
- **L41932**: Requests from other sites
- **L42035**: Output and the Content Security Policy
- **L42133**: Outside services and webhooks
- **L42226**: What isn't covered yet

## L42280: Deployment
- **L42286**: Sections
- **L42300**: Related topics in other tabs
- **L42313**: What outlives a build
- **L42337**: Hosts and their places
- **L42410**: Place properties
- **L42455**: The manifest
- **L42659**: The compatibility window
- **L42887**: The update flow
- **L42894**: Stored data and time
- **L42913**: Build output
- **L42955**: The build report

## L43067: Technology we reuse
- **L43073**: What Laros builds
- **L43088**: Compiler and editor tools
- **L43117**: Build and server
- **L43133**: Browser runtime
- **L43151**: Data, jobs and storage
- **L43162**: Assets, content and translations
- **L43178**: Quality, testing and observability
- **L43191**: Browser features
- **L43210**: Standards
- **L43224**: Where each tool runs
- **L43246**: Hosts
- **L43252**: Rules for reused tools

## L43326: Roadmap and open questions
- **L43330**: Sections
- **L43341**: What ships when
- **L43437**: Known gaps
- **L43506**: Awaiting confirmation
- **L43526**: Open questions, in blocking order
- **L43548**: Known risks
- **L43621**: Settle while building
