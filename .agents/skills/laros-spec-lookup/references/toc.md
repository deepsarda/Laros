# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43755 lines). Use exact line numbers with `read_file`.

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
- **L1574**: Pages
- **L2660**: Data
- **L5528**: Delivery
- **L6038**: More features
- **L6631**: Shipping

## L7187: Language specification
- **L7195**: Sections
- **L7213**: Related topics in other tabs
- **L7228**: How to read this specification
- **L7324**: Lexical structure
- **L7996**: Types
- **L9155**: Declarations
- **L9899**: Expressions
- **L10542**: Statements
- **L10911**: Patterns
- **L11133**: Errors
- **L11327**: Markup
- **L12006**: Styles
- **L12231**: Effects and contexts
- **L12677**: Modules
- **L13145**: Attributes

## L13292: API reference
- **L13300**: Sections
- **L13330**: Related topics in other tabs
- **L13342**: How to read an entry
- **L13365**: The rules every API follows
- **L13395**: One name for one concept
- **L13429**: The example app
- **L13555**: 1. Values: the built-in types and their members
- **L14178**: 2. Failures: results, errors, statuses and deadlines
- **L14451**: 3. The common modules
- **L14761**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15032**: 5. Server functions, endpoints and raw routes
- **L15671**: 6. Sign-in, providers and cookies
- **L16641**: 7. Other services: `http` and npm packages
- **L17198**: 8. Data: the database, tags and freshness
- **L17264**: 9. Live values: reads, streams and their states
- **L17350**: 10. Actions, saves and streams
- **L18058**: 11. Forms, drafts and uploads
- **L18466**: 12. Components, state and the browser
- **L18696**: 13. Pages, navigation, the head, and files
- **L19172**: 14. Markup, built-in components, bindings and styling
- **L19386**: 15. The platform: new builds, offline, workers, web push and installing
- **L19926**: 16. Observability: logs, metrics, traces and browser logs
- **L20058**: 17. Configuration, setting by setting
- **L20376**: 18. Hosts, browsers, downloads and the wire
- **L20768**: 19. Tests
- **L20957**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21422**: The names table

## L23029: The graph
- **L23046**: Sections
- **L23084**: Related topics in other tabs
- **L23099**: 1. The idea on one page
- **L23319**: 2. Words
- **L23399**: 3. Inputs and keys
- **L23551**: 4. Pages: copies and the two answers
- **L24208**: 5. Copies over time: validity and freshness
- **L24365**: 6. Where code may run: places, client files and packages
- **L24528**: 7. Reaction speed: the one measure
- **L24606**: 8. Loading ahead
- **L24700**: 9. Trips
- **L24852**: 10. Privacy: nothing of one visitor reaches another
- **L24942**: 11. Failures: where they show
- **L25078**: 12. Streams, Stop and built-in components
- **L25174**: 13. Forms, passwords and drafts
- **L25292**: 14. Offline, the service worker, push, install and workers
- **L25423**: 15. Download size, browsers and dates
- **L25543**: 16. Errors: one rule
- **L25700**: 17. Lifecycles
- **L25842**: 18. Hover, laros inspect and the build report
- **L26002**: 19. Where the graph sits in the pipeline
- **L26026**: 20. Nodes and bodies
- **L26089**: 21. Links
- **L26125**: 22. Facts
- **L26431**: 23. What links become: the mechanism table
- **L26584**: 24. Server code: the schedule
- **L26682**: 25. Building it, and keeping it current
- **L26738**: 26. The items marked later

## L26932: Compiler
- **L26938**: Sections
- **L26963**: Related topics in other tabs
- **L26975**: 1. What this tab is
- **L27008**: 2. The pipeline
- **L27064**: 3. Five details
- **L27141**: 4. Error nodes
- **L27166**: 5. The graph, as a stage
- **L27187**: 6. What the compiler reads from outside
- **L27217**: 7. Lowering and the emitters: the two output forms
- **L28260**: 8. The language server
- **L28321**: 9. Incremental builds and the 50 ms target
- **L29094**: 10. The front end
- **L30076**: 11. Type checking
- **L30863**: 12. Diagnostics
- **L31365**: 13. The fact engine
- **L32428**: 14. Keys and the route graph
- **L33359**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34409**: 16. Styles and content
- **L35299**: 17. The server runtime: how a server builds and sends a page
- **L36646**: 18. The browser runtime, and the other modules
- **L37927**: 19. The tools built on the compiler
- **L38925**: 20. The parse-back check

## L39692: Runtime
- **L39710**: Sections
- **L39727**: Related topics in other tabs
- **L39743**: Tasks, lifetimes and modules
- **L39823**: Calls and the envelope
- **L39993**: The wire format
- **L40189**: Frames
- **L40355**: The browser runtime: attaching and updating
- **L40518**: Failures and retries
- **L40738**: Writes and idempotency
- **L40923**: The outbox
- **L40971**: Jobs
- **L41069**: Identity in the runtime
- **L41194**: The service worker and the device store
- **L41320**: The server process

## L41401: Security
- **L41407**: Sections
- **L41423**: Related topics in other tabs
- **L41436**: What it protects against
- **L41491**: Trust boundaries
- **L41545**: Providers
- **L41690**: Endpoints and authority
- **L41771**: Page gates
- **L41876**: Owners
- **L41963**: Sensitive data
- **L42049**: Requests from other sites
- **L42152**: Output and the Content Security Policy
- **L42250**: Outside services and webhooks
- **L42343**: What isn't covered yet

## L42397: Deployment
- **L42403**: Sections
- **L42417**: Related topics in other tabs
- **L42430**: What outlives a build
- **L42454**: Hosts and their places
- **L42527**: Place properties
- **L42572**: The manifest
- **L42776**: The compatibility window
- **L43004**: The update flow
- **L43011**: Stored data and time
- **L43030**: Build output
- **L43072**: The build report

## L43184: Technology we reuse
- **L43190**: What Laros builds
- **L43205**: Compiler and editor tools
- **L43234**: Build and server
- **L43250**: Browser runtime
- **L43268**: Data, jobs and storage
- **L43279**: Assets, content and translations
- **L43295**: Quality, testing and observability
- **L43308**: Browser features
- **L43327**: Standards
- **L43341**: Where each tool runs
- **L43363**: Hosts
- **L43369**: Rules for reused tools

## L43443: Roadmap and open questions
- **L43447**: Sections
- **L43458**: What ships when
- **L43554**: Known gaps
- **L43623**: Awaiting confirmation
- **L43643**: Open questions, in blocking order
- **L43665**: Known risks
- **L43738**: Settle while building
