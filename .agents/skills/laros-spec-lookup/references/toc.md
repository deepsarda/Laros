# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43853 lines). Use exact line numbers with `read_file`.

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
- **L10912**: Patterns
- **L11134**: Errors
- **L11328**: Markup
- **L12007**: Styles
- **L12232**: Effects and contexts
- **L12678**: Modules
- **L13146**: Attributes

## L13293: API reference
- **L13301**: Sections
- **L13331**: Related topics in other tabs
- **L13343**: How to read an entry
- **L13366**: The rules every API follows
- **L13396**: One name for one concept
- **L13430**: The example app
- **L13556**: 1. Values: the built-in types and their members
- **L14179**: 2. Failures: results, errors, statuses and deadlines
- **L14452**: 3. The common modules
- **L14762**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15033**: 5. Server functions, endpoints and raw routes
- **L15675**: 6. Sign-in, providers and cookies
- **L16645**: 7. Other services: `http` and npm packages
- **L17202**: 8. Data: the database, tags and freshness
- **L17268**: 9. Live values: reads, streams and their states
- **L17354**: 10. Actions, saves and streams
- **L18062**: 11. Forms, drafts and uploads
- **L18470**: 12. Components, state and the browser
- **L18700**: 13. Pages, navigation, the head, and files
- **L19176**: 14. Markup, built-in components, bindings and styling
- **L19390**: 15. The platform: new builds, offline, workers, web push and installing
- **L19930**: 16. Observability: logs, metrics, traces and browser logs
- **L20062**: 17. Configuration, setting by setting
- **L20380**: 18. Hosts, browsers, downloads and the wire
- **L20772**: 19. Tests
- **L20961**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21426**: The names table

## L23033: The graph
- **L23050**: Sections
- **L23088**: Related topics in other tabs
- **L23103**: 1. The idea on one page
- **L23323**: 2. Words
- **L23403**: 3. Inputs and keys
- **L23555**: 4. Pages: copies and the two answers
- **L24212**: 5. Copies over time: validity and freshness
- **L24369**: 6. Where code may run: places, client files and packages
- **L24532**: 7. Reaction speed: the one measure
- **L24610**: 8. Loading ahead
- **L24704**: 9. Trips
- **L24856**: 10. Privacy: nothing of one visitor reaches another
- **L24946**: 11. Failures: where they show
- **L25082**: 12. Streams, Stop and built-in components
- **L25178**: 13. Forms, passwords and drafts
- **L25296**: 14. Offline, the service worker, push, install and workers
- **L25427**: 15. Download size, browsers and dates
- **L25547**: 16. Errors: one rule
- **L25704**: 17. Lifecycles
- **L25846**: 18. Hover, laros inspect and the build report
- **L26006**: 19. Where the graph sits in the pipeline
- **L26030**: 20. Nodes and bodies
- **L26093**: 21. Links
- **L26129**: 22. Facts
- **L26437**: 23. What links become: the mechanism table
- **L26590**: 24. Server code: the schedule
- **L26688**: 25. Building it, and keeping it current
- **L26744**: 26. The items marked later

## L26938: Compiler
- **L26944**: Sections
- **L26969**: Related topics in other tabs
- **L26981**: 1. What this tab is
- **L27014**: 2. The pipeline
- **L27070**: 3. Five details
- **L27147**: 4. Error nodes
- **L27172**: 5. The graph, as a stage
- **L27193**: 6. What the compiler reads from outside
- **L27223**: 7. Lowering and the emitters: the two output forms
- **L28298**: 8. The language server
- **L28359**: 9. Incremental builds and the 50 ms target
- **L29132**: 10. The front end
- **L30114**: 11. Type checking
- **L30900**: 12. Diagnostics
- **L31402**: 13. The fact engine
- **L32496**: 14. Keys and the route graph
- **L33439**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34494**: 16. Styles and content
- **L35384**: 17. The server runtime: how a server builds and sends a page
- **L36732**: 18. The browser runtime, and the other modules
- **L38013**: 19. The tools built on the compiler
- **L39023**: 20. The parse-back check

## L39790: Runtime
- **L39808**: Sections
- **L39825**: Related topics in other tabs
- **L39841**: Tasks, lifetimes and modules
- **L39921**: Calls and the envelope
- **L40091**: The wire format
- **L40287**: Frames
- **L40453**: The browser runtime: attaching and updating
- **L40616**: Failures and retries
- **L40836**: Writes and idempotency
- **L41021**: The outbox
- **L41069**: Jobs
- **L41167**: Identity in the runtime
- **L41292**: The service worker and the device store
- **L41418**: The server process

## L41499: Security
- **L41505**: Sections
- **L41521**: Related topics in other tabs
- **L41534**: What it protects against
- **L41589**: Trust boundaries
- **L41643**: Providers
- **L41788**: Endpoints and authority
- **L41869**: Page gates
- **L41974**: Owners
- **L42061**: Sensitive data
- **L42147**: Requests from other sites
- **L42250**: Output and the Content Security Policy
- **L42348**: Outside services and webhooks
- **L42441**: What isn't covered yet

## L42495: Deployment
- **L42501**: Sections
- **L42515**: Related topics in other tabs
- **L42528**: What outlives a build
- **L42552**: Hosts and their places
- **L42625**: Place properties
- **L42670**: The manifest
- **L42874**: The compatibility window
- **L43102**: The update flow
- **L43109**: Stored data and time
- **L43128**: Build output
- **L43170**: The build report

## L43282: Technology we reuse
- **L43288**: What Laros builds
- **L43303**: Compiler and editor tools
- **L43332**: Build and server
- **L43348**: Browser runtime
- **L43366**: Data, jobs and storage
- **L43377**: Assets, content and translations
- **L43393**: Quality, testing and observability
- **L43406**: Browser features
- **L43425**: Standards
- **L43439**: Where each tool runs
- **L43461**: Hosts
- **L43467**: Rules for reused tools

## L43541: Roadmap and open questions
- **L43545**: Sections
- **L43556**: What ships when
- **L43652**: Known gaps
- **L43721**: Awaiting confirmation
- **L43741**: Open questions, in blocking order
- **L43763**: Known risks
- **L43836**: Settle while building
