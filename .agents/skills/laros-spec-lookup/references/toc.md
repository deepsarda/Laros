# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43856 lines). Use exact line numbers with `read_file`.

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
- **L33442**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34497**: 16. Styles and content
- **L35387**: 17. The server runtime: how a server builds and sends a page
- **L36735**: 18. The browser runtime, and the other modules
- **L38016**: 19. The tools built on the compiler
- **L39026**: 20. The parse-back check

## L39793: Runtime
- **L39811**: Sections
- **L39828**: Related topics in other tabs
- **L39844**: Tasks, lifetimes and modules
- **L39924**: Calls and the envelope
- **L40094**: The wire format
- **L40290**: Frames
- **L40456**: The browser runtime: attaching and updating
- **L40619**: Failures and retries
- **L40839**: Writes and idempotency
- **L41024**: The outbox
- **L41072**: Jobs
- **L41170**: Identity in the runtime
- **L41295**: The service worker and the device store
- **L41421**: The server process

## L41502: Security
- **L41508**: Sections
- **L41524**: Related topics in other tabs
- **L41537**: What it protects against
- **L41592**: Trust boundaries
- **L41646**: Providers
- **L41791**: Endpoints and authority
- **L41872**: Page gates
- **L41977**: Owners
- **L42064**: Sensitive data
- **L42150**: Requests from other sites
- **L42253**: Output and the Content Security Policy
- **L42351**: Outside services and webhooks
- **L42444**: What isn't covered yet

## L42498: Deployment
- **L42504**: Sections
- **L42518**: Related topics in other tabs
- **L42531**: What outlives a build
- **L42555**: Hosts and their places
- **L42628**: Place properties
- **L42673**: The manifest
- **L42877**: The compatibility window
- **L43105**: The update flow
- **L43112**: Stored data and time
- **L43131**: Build output
- **L43173**: The build report

## L43285: Technology we reuse
- **L43291**: What Laros builds
- **L43306**: Compiler and editor tools
- **L43335**: Build and server
- **L43351**: Browser runtime
- **L43369**: Data, jobs and storage
- **L43380**: Assets, content and translations
- **L43396**: Quality, testing and observability
- **L43409**: Browser features
- **L43428**: Standards
- **L43442**: Where each tool runs
- **L43464**: Hosts
- **L43470**: Rules for reused tools

## L43544: Roadmap and open questions
- **L43548**: Sections
- **L43559**: What ships when
- **L43655**: Known gaps
- **L43724**: Awaiting confirmation
- **L43744**: Open questions, in blocking order
- **L43766**: Known risks
- **L43839**: Settle while building
