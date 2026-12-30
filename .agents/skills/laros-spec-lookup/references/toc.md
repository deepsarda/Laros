# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43667 lines). Use exact line numbers with `read_file`.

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
- **L9880**: Expressions
- **L10523**: Statements
- **L10892**: Patterns
- **L11114**: Errors
- **L11308**: Markup
- **L11987**: Styles
- **L12212**: Effects and contexts
- **L12656**: Modules
- **L13124**: Attributes

## L13271: API reference
- **L13279**: Sections
- **L13309**: Related topics in other tabs
- **L13321**: How to read an entry
- **L13344**: The rules every API follows
- **L13374**: One name for one concept
- **L13408**: The example app
- **L13534**: 1. Values: the built-in types and their members
- **L14157**: 2. Failures: results, errors, statuses and deadlines
- **L14430**: 3. The common modules
- **L14740**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15009**: 5. Server functions, endpoints and raw routes
- **L15648**: 6. Sign-in, providers and cookies
- **L16618**: 7. Other services: `http` and npm packages
- **L17175**: 8. Data: the database, tags and freshness
- **L17240**: 9. Live values: reads, streams and their states
- **L17326**: 10. Actions, saves and streams
- **L18034**: 11. Forms, drafts and uploads
- **L18442**: 12. Components, state and the browser
- **L18673**: 13. Pages, navigation, the head, and files
- **L19149**: 14. Markup, built-in components, bindings and styling
- **L19363**: 15. The platform: new builds, offline, workers, web push and installing
- **L19903**: 16. Observability: logs, metrics, traces and browser logs
- **L20035**: 17. Configuration, setting by setting
- **L20353**: 18. Hosts, browsers, downloads and the wire
- **L20745**: 19. Tests
- **L20934**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21399**: The names table

## L23005: The graph
- **L23022**: Sections
- **L23060**: Related topics in other tabs
- **L23075**: 1. The idea on one page
- **L23295**: 2. Words
- **L23375**: 3. Inputs and keys
- **L23528**: 4. Pages: copies and the two answers
- **L24191**: 5. Copies over time: validity and freshness
- **L24348**: 6. Where code may run: places, client files and packages
- **L24510**: 7. Reaction speed: the one measure
- **L24588**: 8. Loading ahead
- **L24682**: 9. Trips
- **L24834**: 10. Privacy: nothing of one visitor reaches another
- **L24924**: 11. Failures: where they show
- **L25060**: 12. Streams, Stop and built-in components
- **L25156**: 13. Forms, passwords and drafts
- **L25273**: 14. Offline, the service worker, push, install and workers
- **L25404**: 15. Download size, browsers and dates
- **L25524**: 16. Errors: one rule
- **L25691**: 17. Lifecycles
- **L25833**: 18. Hover, laros inspect and the build report
- **L25993**: 19. Where the graph sits in the pipeline
- **L26017**: 20. Nodes and bodies
- **L26080**: 21. Links
- **L26116**: 22. Facts
- **L26421**: 23. What links become: the mechanism table
- **L26574**: 24. Server code: the schedule
- **L26672**: 25. Building it, and keeping it current
- **L26729**: 26. The items marked later

## L26923: Compiler
- **L26929**: Sections
- **L26954**: Related topics in other tabs
- **L26966**: 1. What this tab is
- **L26999**: 2. The pipeline
- **L27055**: 3. Five details
- **L27132**: 4. Error nodes
- **L27157**: 5. The graph, as a stage
- **L27178**: 6. What the compiler reads from outside
- **L27208**: 7. Lowering and the emitters: the two output forms
- **L28251**: 8. The language server
- **L28312**: 9. Incremental builds and the 50 ms target
- **L29087**: 10. The front end
- **L30069**: 11. Type checking
- **L30856**: 12. Diagnostics
- **L31357**: 13. The fact engine
- **L32354**: 14. Keys and the route graph
- **L33269**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34323**: 16. Styles and content
- **L35213**: 17. The server runtime: how a server builds and sends a page
- **L36560**: 18. The browser runtime, and the other modules
- **L37839**: 19. The tools built on the compiler
- **L38837**: 20. The parse-back check

## L39604: Runtime
- **L39622**: Sections
- **L39639**: Related topics in other tabs
- **L39655**: Tasks, lifetimes and modules
- **L39735**: Calls and the envelope
- **L39905**: The wire format
- **L40101**: Frames
- **L40267**: The browser runtime: attaching and updating
- **L40430**: Failures and retries
- **L40650**: Writes and idempotency
- **L40835**: The outbox
- **L40883**: Jobs
- **L40981**: Identity in the runtime
- **L41106**: The service worker and the device store
- **L41232**: The server process

## L41313: Security
- **L41319**: Sections
- **L41335**: Related topics in other tabs
- **L41348**: What it protects against
- **L41403**: Trust boundaries
- **L41457**: Providers
- **L41602**: Endpoints and authority
- **L41683**: Page gates
- **L41788**: Owners
- **L41875**: Sensitive data
- **L41961**: Requests from other sites
- **L42064**: Output and the Content Security Policy
- **L42162**: Outside services and webhooks
- **L42255**: What isn't covered yet

## L42309: Deployment
- **L42315**: Sections
- **L42329**: Related topics in other tabs
- **L42342**: What outlives a build
- **L42366**: Hosts and their places
- **L42439**: Place properties
- **L42484**: The manifest
- **L42688**: The compatibility window
- **L42916**: The update flow
- **L42923**: Stored data and time
- **L42942**: Build output
- **L42984**: The build report

## L43096: Technology we reuse
- **L43102**: What Laros builds
- **L43117**: Compiler and editor tools
- **L43146**: Build and server
- **L43162**: Browser runtime
- **L43180**: Data, jobs and storage
- **L43191**: Assets, content and translations
- **L43207**: Quality, testing and observability
- **L43220**: Browser features
- **L43239**: Standards
- **L43253**: Where each tool runs
- **L43275**: Hosts
- **L43281**: Rules for reused tools

## L43355: Roadmap and open questions
- **L43359**: Sections
- **L43370**: What ships when
- **L43466**: Known gaps
- **L43535**: Awaiting confirmation
- **L43555**: Open questions, in blocking order
- **L43577**: Known risks
- **L43650**: Settle while building
