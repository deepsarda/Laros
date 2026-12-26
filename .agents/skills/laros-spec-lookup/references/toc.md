# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43268 lines). Use exact line numbers with `read_file`.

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
- **L6576**: Shipping

## L7132: Language specification
- **L7140**: Sections
- **L7158**: Related topics in other tabs
- **L7173**: How to read this specification
- **L7267**: Lexical structure
- **L7882**: Types
- **L9013**: Declarations
- **L9725**: Expressions
- **L10335**: Statements
- **L10700**: Patterns
- **L10912**: Errors
- **L11105**: Markup
- **L11744**: Styles
- **L11969**: Effects and contexts
- **L12411**: Modules
- **L12906**: Attributes

## L13053: API reference
- **L13061**: Sections
- **L13091**: Related topics in other tabs
- **L13103**: How to read an entry
- **L13126**: The rules every API follows
- **L13156**: One name for one concept
- **L13190**: The example app
- **L13316**: 1. Values: the built-in types and their members
- **L13918**: 2. Failures: results, errors, statuses and deadlines
- **L14190**: 3. The common modules
- **L14498**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14761**: 5. Server functions, endpoints and raw routes
- **L15397**: 6. Sign-in, providers and cookies
- **L16367**: 7. Other services: `http` and npm packages
- **L16884**: 8. Data: the database, tags and freshness
- **L16949**: 9. Live values: reads, streams and their states
- **L17035**: 10. Actions, saves and streams
- **L17712**: 11. Forms, drafts and uploads
- **L18119**: 12. Components, state and the browser
- **L18350**: 13. Pages, navigation, the head, and files
- **L18815**: 14. Markup, built-in components, bindings and styling
- **L19027**: 15. The platform: new builds, offline, workers, web push and installing
- **L19557**: 16. Observability: logs, metrics, traces and browser logs
- **L19689**: 17. Configuration, setting by setting
- **L19989**: 18. Hosts, browsers, downloads and the wire
- **L20381**: 19. Tests
- **L20557**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21008**: The names table

## L22590: The graph
- **L22607**: Sections
- **L22645**: Related topics in other tabs
- **L22660**: 1. The idea on one page
- **L22880**: 2. Words
- **L22960**: 3. Inputs and keys
- **L23113**: 4. Pages: copies and the two answers
- **L23776**: 5. Copies over time: validity and freshness
- **L23933**: 6. Where code may run: places, client files and packages
- **L24095**: 7. Reaction speed: the one measure
- **L24173**: 8. Loading ahead
- **L24267**: 9. Trips
- **L24419**: 10. Privacy: nothing of one visitor reaches another
- **L24509**: 11. Failures: where they show
- **L24645**: 12. Streams, Stop and built-in components
- **L24741**: 13. Forms, passwords and drafts
- **L24858**: 14. Offline, the service worker, push, install and workers
- **L24989**: 15. Download size, browsers and dates
- **L25109**: 16. Errors: one rule
- **L25276**: 17. Lifecycles
- **L25418**: 18. Hover, laros inspect and the build report
- **L25578**: 19. Where the graph sits in the pipeline
- **L25602**: 20. Nodes and bodies
- **L25665**: 21. Links
- **L25701**: 22. Facts
- **L26006**: 23. What links become: the mechanism table
- **L26159**: 24. Server code: the schedule
- **L26257**: 25. Building it, and keeping it current
- **L26314**: 26. The items marked later

## L26508: Compiler
- **L26514**: Sections
- **L26539**: Related topics in other tabs
- **L26551**: 1. What this tab is
- **L26584**: 2. The pipeline
- **L26640**: 3. Five details
- **L26716**: 4. Error nodes
- **L26741**: 5. The graph, as a stage
- **L26762**: 6. What the compiler reads from outside
- **L26790**: 7. Lowering and the emitters: the two output forms
- **L27832**: 8. The language server
- **L27893**: 9. Incremental builds and the 50 ms target
- **L28667**: 10. The front end
- **L29638**: 11. Type checking
- **L30430**: 12. Diagnostics
- **L30915**: 13. The fact engine
- **L31912**: 14. Keys and the route graph
- **L32826**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33880**: 16. Styles and content
- **L34770**: 17. The server runtime: how a server builds and sends a page
- **L36117**: 18. The browser runtime, and the other modules
- **L37395**: 19. The tools built on the compiler
- **L38393**: 20. The parse-back check

## L39203: Runtime
- **L39221**: Sections
- **L39238**: Related topics in other tabs
- **L39254**: Tasks, lifetimes and modules
- **L39334**: Calls and the envelope
- **L39504**: The wire format
- **L39700**: Frames
- **L39866**: The browser runtime: attaching and updating
- **L40029**: Failures and retries
- **L40249**: Writes and idempotency
- **L40434**: The outbox
- **L40482**: Jobs
- **L40580**: Identity in the runtime
- **L40705**: The service worker and the device store
- **L40831**: The server process

## L40912: Security
- **L40918**: Sections
- **L40934**: Related topics in other tabs
- **L40947**: What it protects against
- **L41002**: Trust boundaries
- **L41056**: Providers
- **L41201**: Endpoints and authority
- **L41282**: Page gates
- **L41387**: Owners
- **L41474**: Sensitive data
- **L41560**: Requests from other sites
- **L41663**: Output and the Content Security Policy
- **L41761**: Outside services and webhooks
- **L41854**: What isn't covered yet

## L41908: Deployment
- **L41914**: Sections
- **L41928**: Related topics in other tabs
- **L41941**: What outlives a build
- **L41965**: Hosts and their places
- **L42038**: Place properties
- **L42083**: The manifest
- **L42287**: The compatibility window
- **L42515**: The update flow
- **L42522**: Stored data and time
- **L42541**: Build output
- **L42583**: The build report

## L42695: Technology we reuse
- **L42701**: What Laros builds
- **L42716**: Compiler and editor tools
- **L42746**: Build and server
- **L42762**: Browser runtime
- **L42780**: Data, jobs and storage
- **L42791**: Assets, content and translations
- **L42807**: Quality, testing and observability
- **L42820**: Browser features
- **L42839**: Standards
- **L42853**: Where each tool runs
- **L42875**: Hosts
- **L42881**: Rules for reused tools

## L42956: Roadmap and open questions
- **L42960**: Sections
- **L42971**: What ships when
- **L43067**: Known gaps
- **L43136**: Awaiting confirmation
- **L43156**: Open questions, in blocking order
- **L43178**: Known risks
- **L43251**: Settle while building
