# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43103 lines). Use exact line numbers with `read_file`.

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
- **L7836**: Types
- **L8965**: Declarations
- **L9632**: Expressions
- **L10243**: Statements
- **L10610**: Patterns
- **L10821**: Errors
- **L11014**: Markup
- **L11622**: Styles
- **L11847**: Effects and contexts
- **L12289**: Modules
- **L12764**: Attributes

## L12911: API reference
- **L12919**: Sections
- **L12949**: Related topics in other tabs
- **L12961**: How to read an entry
- **L12984**: The rules every API follows
- **L13014**: One name for one concept
- **L13048**: The example app
- **L13174**: 1. Values: the built-in types and their members
- **L13776**: 2. Failures: results, errors, statuses and deadlines
- **L14048**: 3. The common modules
- **L14349**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14612**: 5. Server functions, endpoints and raw routes
- **L15247**: 6. Sign-in, providers and cookies
- **L16217**: 7. Other services: `http` and npm packages
- **L16734**: 8. Data: the database, tags and freshness
- **L16799**: 9. Live values: reads, streams and their states
- **L16885**: 10. Actions, saves and streams
- **L17562**: 11. Forms, drafts and uploads
- **L17969**: 12. Components, state and the browser
- **L18200**: 13. Pages, navigation, the head, and files
- **L18665**: 14. Markup, built-in components, bindings and styling
- **L18877**: 15. The platform: new builds, offline, workers, web push and installing
- **L19407**: 16. Observability: logs, metrics, traces and browser logs
- **L19539**: 17. Configuration, setting by setting
- **L19839**: 18. Hosts, browsers, downloads and the wire
- **L20231**: 19. Tests
- **L20407**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20855**: The names table

## L22437: The graph
- **L22454**: Sections
- **L22492**: Related topics in other tabs
- **L22507**: 1. The idea on one page
- **L22727**: 2. Words
- **L22807**: 3. Inputs and keys
- **L22960**: 4. Pages: copies and the two answers
- **L23623**: 5. Copies over time: validity and freshness
- **L23780**: 6. Where code may run: places, client files and packages
- **L23942**: 7. Reaction speed: the one measure
- **L24020**: 8. Loading ahead
- **L24114**: 9. Trips
- **L24266**: 10. Privacy: nothing of one visitor reaches another
- **L24356**: 11. Failures: where they show
- **L24492**: 12. Streams, Stop and built-in components
- **L24588**: 13. Forms, passwords and drafts
- **L24705**: 14. Offline, the service worker, push, install and workers
- **L24836**: 15. Download size, browsers and dates
- **L24956**: 16. Errors: one rule
- **L25123**: 17. Lifecycles
- **L25265**: 18. Hover, laros inspect and the build report
- **L25425**: 19. Where the graph sits in the pipeline
- **L25449**: 20. Nodes and bodies
- **L25512**: 21. Links
- **L25548**: 22. Facts
- **L25853**: 23. What links become: the mechanism table
- **L26006**: 24. Server code: the schedule
- **L26104**: 25. Building it, and keeping it current
- **L26161**: 26. The items marked later

## L26355: Compiler
- **L26361**: Sections
- **L26386**: Related topics in other tabs
- **L26398**: 1. What this tab is
- **L26431**: 2. The pipeline
- **L26487**: 3. Five details
- **L26563**: 4. Error nodes
- **L26588**: 5. The graph, as a stage
- **L26609**: 6. What the compiler reads from outside
- **L26637**: 7. Lowering and the emitters: the two output forms
- **L27679**: 8. The language server
- **L27740**: 9. Incremental builds and the 50 ms target
- **L28514**: 10. The front end
- **L29478**: 11. Type checking
- **L30270**: 12. Diagnostics
- **L30750**: 13. The fact engine
- **L31747**: 14. Keys and the route graph
- **L32661**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33715**: 16. Styles and content
- **L34605**: 17. The server runtime: how a server builds and sends a page
- **L35952**: 18. The browser runtime, and the other modules
- **L37230**: 19. The tools built on the compiler
- **L38228**: 20. The parse-back check

## L39038: Runtime
- **L39056**: Sections
- **L39073**: Related topics in other tabs
- **L39089**: Tasks, lifetimes and modules
- **L39169**: Calls and the envelope
- **L39339**: The wire format
- **L39535**: Frames
- **L39701**: The browser runtime: attaching and updating
- **L39864**: Failures and retries
- **L40084**: Writes and idempotency
- **L40269**: The outbox
- **L40317**: Jobs
- **L40415**: Identity in the runtime
- **L40540**: The service worker and the device store
- **L40666**: The server process

## L40747: Security
- **L40753**: Sections
- **L40769**: Related topics in other tabs
- **L40782**: What it protects against
- **L40837**: Trust boundaries
- **L40891**: Providers
- **L41036**: Endpoints and authority
- **L41117**: Page gates
- **L41222**: Owners
- **L41309**: Sensitive data
- **L41395**: Requests from other sites
- **L41498**: Output and the Content Security Policy
- **L41596**: Outside services and webhooks
- **L41689**: What isn't covered yet

## L41743: Deployment
- **L41749**: Sections
- **L41763**: Related topics in other tabs
- **L41776**: What outlives a build
- **L41800**: Hosts and their places
- **L41873**: Place properties
- **L41918**: The manifest
- **L42122**: The compatibility window
- **L42350**: The update flow
- **L42357**: Stored data and time
- **L42376**: Build output
- **L42418**: The build report

## L42530: Technology we reuse
- **L42536**: What Laros builds
- **L42551**: Compiler and editor tools
- **L42581**: Build and server
- **L42597**: Browser runtime
- **L42615**: Data, jobs and storage
- **L42626**: Assets, content and translations
- **L42642**: Quality, testing and observability
- **L42655**: Browser features
- **L42674**: Standards
- **L42688**: Where each tool runs
- **L42710**: Hosts
- **L42716**: Rules for reused tools

## L42791: Roadmap and open questions
- **L42795**: Sections
- **L42806**: What ships when
- **L42902**: Known gaps
- **L42971**: Awaiting confirmation
- **L42991**: Open questions, in blocking order
- **L43013**: Known risks
- **L43086**: Settle while building
