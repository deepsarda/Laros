# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43100 lines). Use exact line numbers with `read_file`.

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
- **L561**: The language
- **L1538**: Pages
- **L2623**: Data
- **L5476**: Delivery
- **L5984**: More features
- **L6571**: Shipping

## L7127: Language specification
- **L7135**: Sections
- **L7153**: Related topics in other tabs
- **L7168**: How to read this specification
- **L7262**: Lexical structure
- **L7835**: Types
- **L8964**: Declarations
- **L9631**: Expressions
- **L10242**: Statements
- **L10609**: Patterns
- **L10820**: Errors
- **L11013**: Markup
- **L11621**: Styles
- **L11846**: Effects and contexts
- **L12288**: Modules
- **L12763**: Attributes

## L12910: API reference
- **L12918**: Sections
- **L12948**: Related topics in other tabs
- **L12960**: How to read an entry
- **L12983**: The rules every API follows
- **L13013**: One name for one concept
- **L13047**: The example app
- **L13173**: 1. Values: the built-in types and their members
- **L13775**: 2. Failures: results, errors, statuses and deadlines
- **L14047**: 3. The common modules
- **L14348**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14611**: 5. Server functions, endpoints and raw routes
- **L15246**: 6. Sign-in, providers and cookies
- **L16216**: 7. Other services: `http` and npm packages
- **L16733**: 8. Data: the database, tags and freshness
- **L16798**: 9. Live values: reads, streams and their states
- **L16884**: 10. Actions, saves and streams
- **L17561**: 11. Forms, drafts and uploads
- **L17968**: 12. Components, state and the browser
- **L18199**: 13. Pages, navigation, the head, and files
- **L18664**: 14. Markup, built-in components, bindings and styling
- **L18876**: 15. The platform: new builds, offline, workers, web push and installing
- **L19406**: 16. Observability: logs, metrics, traces and browser logs
- **L19538**: 17. Configuration, setting by setting
- **L19838**: 18. Hosts, browsers, downloads and the wire
- **L20230**: 19. Tests
- **L20406**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20854**: The names table

## L22436: The graph
- **L22453**: Sections
- **L22491**: Related topics in other tabs
- **L22506**: 1. The idea on one page
- **L22726**: 2. Words
- **L22806**: 3. Inputs and keys
- **L22959**: 4. Pages: copies and the two answers
- **L23622**: 5. Copies over time: validity and freshness
- **L23779**: 6. Where code may run: places, client files and packages
- **L23941**: 7. Reaction speed: the one measure
- **L24019**: 8. Loading ahead
- **L24113**: 9. Trips
- **L24265**: 10. Privacy: nothing of one visitor reaches another
- **L24355**: 11. Failures: where they show
- **L24491**: 12. Streams, Stop and built-in components
- **L24587**: 13. Forms, passwords and drafts
- **L24704**: 14. Offline, the service worker, push, install and workers
- **L24835**: 15. Download size, browsers and dates
- **L24955**: 16. Errors: one rule
- **L25122**: 17. Lifecycles
- **L25264**: 18. Hover, laros inspect and the build report
- **L25424**: 19. Where the graph sits in the pipeline
- **L25448**: 20. Nodes and bodies
- **L25511**: 21. Links
- **L25547**: 22. Facts
- **L25852**: 23. What links become: the mechanism table
- **L26005**: 24. Server code: the schedule
- **L26103**: 25. Building it, and keeping it current
- **L26160**: 26. The items marked later

## L26354: Compiler
- **L26360**: Sections
- **L26385**: Related topics in other tabs
- **L26397**: 1. What this tab is
- **L26430**: 2. The pipeline
- **L26486**: 3. Five details
- **L26562**: 4. Error nodes
- **L26587**: 5. The graph, as a stage
- **L26608**: 6. What the compiler reads from outside
- **L26636**: 7. Lowering and the emitters: the two output forms
- **L27678**: 8. The language server
- **L27739**: 9. Incremental builds and the 50 ms target
- **L28513**: 10. The front end
- **L29477**: 11. Type checking
- **L30269**: 12. Diagnostics
- **L30747**: 13. The fact engine
- **L31744**: 14. Keys and the route graph
- **L32658**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33712**: 16. Styles and content
- **L34602**: 17. The server runtime: how a server builds and sends a page
- **L35949**: 18. The browser runtime, and the other modules
- **L37227**: 19. The tools built on the compiler
- **L38225**: 20. The parse-back check

## L39035: Runtime
- **L39053**: Sections
- **L39070**: Related topics in other tabs
- **L39086**: Tasks, lifetimes and modules
- **L39166**: Calls and the envelope
- **L39336**: The wire format
- **L39532**: Frames
- **L39698**: The browser runtime: attaching and updating
- **L39861**: Failures and retries
- **L40081**: Writes and idempotency
- **L40266**: The outbox
- **L40314**: Jobs
- **L40412**: Identity in the runtime
- **L40537**: The service worker and the device store
- **L40663**: The server process

## L40744: Security
- **L40750**: Sections
- **L40766**: Related topics in other tabs
- **L40779**: What it protects against
- **L40834**: Trust boundaries
- **L40888**: Providers
- **L41033**: Endpoints and authority
- **L41114**: Page gates
- **L41219**: Owners
- **L41306**: Sensitive data
- **L41392**: Requests from other sites
- **L41495**: Output and the Content Security Policy
- **L41593**: Outside services and webhooks
- **L41686**: What isn't covered yet

## L41740: Deployment
- **L41746**: Sections
- **L41760**: Related topics in other tabs
- **L41773**: What outlives a build
- **L41797**: Hosts and their places
- **L41870**: Place properties
- **L41915**: The manifest
- **L42119**: The compatibility window
- **L42347**: The update flow
- **L42354**: Stored data and time
- **L42373**: Build output
- **L42415**: The build report

## L42527: Technology we reuse
- **L42533**: What Laros builds
- **L42548**: Compiler and editor tools
- **L42578**: Build and server
- **L42594**: Browser runtime
- **L42612**: Data, jobs and storage
- **L42623**: Assets, content and translations
- **L42639**: Quality, testing and observability
- **L42652**: Browser features
- **L42671**: Standards
- **L42685**: Where each tool runs
- **L42707**: Hosts
- **L42713**: Rules for reused tools

## L42788: Roadmap and open questions
- **L42792**: Sections
- **L42803**: What ships when
- **L42899**: Known gaps
- **L42968**: Awaiting confirmation
- **L42988**: Open questions, in blocking order
- **L43010**: Known risks
- **L43083**: Settle while building
