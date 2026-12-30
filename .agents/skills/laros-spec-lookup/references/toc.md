# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43664 lines). Use exact line numbers with `read_file`.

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
- **L11115**: Errors
- **L11309**: Markup
- **L11988**: Styles
- **L12213**: Effects and contexts
- **L12657**: Modules
- **L13125**: Attributes

## L13272: API reference
- **L13280**: Sections
- **L13310**: Related topics in other tabs
- **L13322**: How to read an entry
- **L13345**: The rules every API follows
- **L13375**: One name for one concept
- **L13409**: The example app
- **L13535**: 1. Values: the built-in types and their members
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
- **L30853**: 12. Diagnostics
- **L31354**: 13. The fact engine
- **L32351**: 14. Keys and the route graph
- **L33266**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34320**: 16. Styles and content
- **L35210**: 17. The server runtime: how a server builds and sends a page
- **L36557**: 18. The browser runtime, and the other modules
- **L37836**: 19. The tools built on the compiler
- **L38834**: 20. The parse-back check

## L39601: Runtime
- **L39619**: Sections
- **L39636**: Related topics in other tabs
- **L39652**: Tasks, lifetimes and modules
- **L39732**: Calls and the envelope
- **L39902**: The wire format
- **L40098**: Frames
- **L40264**: The browser runtime: attaching and updating
- **L40427**: Failures and retries
- **L40647**: Writes and idempotency
- **L40832**: The outbox
- **L40880**: Jobs
- **L40978**: Identity in the runtime
- **L41103**: The service worker and the device store
- **L41229**: The server process

## L41310: Security
- **L41316**: Sections
- **L41332**: Related topics in other tabs
- **L41345**: What it protects against
- **L41400**: Trust boundaries
- **L41454**: Providers
- **L41599**: Endpoints and authority
- **L41680**: Page gates
- **L41785**: Owners
- **L41872**: Sensitive data
- **L41958**: Requests from other sites
- **L42061**: Output and the Content Security Policy
- **L42159**: Outside services and webhooks
- **L42252**: What isn't covered yet

## L42306: Deployment
- **L42312**: Sections
- **L42326**: Related topics in other tabs
- **L42339**: What outlives a build
- **L42363**: Hosts and their places
- **L42436**: Place properties
- **L42481**: The manifest
- **L42685**: The compatibility window
- **L42913**: The update flow
- **L42920**: Stored data and time
- **L42939**: Build output
- **L42981**: The build report

## L43093: Technology we reuse
- **L43099**: What Laros builds
- **L43114**: Compiler and editor tools
- **L43143**: Build and server
- **L43159**: Browser runtime
- **L43177**: Data, jobs and storage
- **L43188**: Assets, content and translations
- **L43204**: Quality, testing and observability
- **L43217**: Browser features
- **L43236**: Standards
- **L43250**: Where each tool runs
- **L43272**: Hosts
- **L43278**: Rules for reused tools

## L43352: Roadmap and open questions
- **L43356**: Sections
- **L43367**: What ships when
- **L43463**: Known gaps
- **L43532**: Awaiting confirmation
- **L43552**: Open questions, in blocking order
- **L43574**: Known risks
- **L43647**: Settle while building
