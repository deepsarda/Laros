# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43429 lines). Use exact line numbers with `read_file`.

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
- **L5490**: Delivery
- **L6000**: More features
- **L6593**: Shipping

## L7149: Language specification
- **L7157**: Sections
- **L7175**: Related topics in other tabs
- **L7190**: How to read this specification
- **L7286**: Lexical structure
- **L7956**: Types
- **L9089**: Declarations
- **L9811**: Expressions
- **L10422**: Statements
- **L10790**: Patterns
- **L11004**: Errors
- **L11197**: Markup
- **L11860**: Styles
- **L12085**: Effects and contexts
- **L12527**: Modules
- **L13023**: Attributes

## L13170: API reference
- **L13178**: Sections
- **L13208**: Related topics in other tabs
- **L13220**: How to read an entry
- **L13243**: The rules every API follows
- **L13273**: One name for one concept
- **L13307**: The example app
- **L13433**: 1. Values: the built-in types and their members
- **L14035**: 2. Failures: results, errors, statuses and deadlines
- **L14307**: 3. The common modules
- **L14615**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14881**: 5. Server functions, endpoints and raw routes
- **L15517**: 6. Sign-in, providers and cookies
- **L16487**: 7. Other services: `http` and npm packages
- **L17004**: 8. Data: the database, tags and freshness
- **L17069**: 9. Live values: reads, streams and their states
- **L17155**: 10. Actions, saves and streams
- **L17832**: 11. Forms, drafts and uploads
- **L18239**: 12. Components, state and the browser
- **L18470**: 13. Pages, navigation, the head, and files
- **L18935**: 14. Markup, built-in components, bindings and styling
- **L19147**: 15. The platform: new builds, offline, workers, web push and installing
- **L19677**: 16. Observability: logs, metrics, traces and browser logs
- **L19809**: 17. Configuration, setting by setting
- **L20109**: 18. Hosts, browsers, downloads and the wire
- **L20501**: 19. Tests
- **L20677**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21128**: The names table

## L22710: The graph
- **L22727**: Sections
- **L22765**: Related topics in other tabs
- **L22780**: 1. The idea on one page
- **L23000**: 2. Words
- **L23080**: 3. Inputs and keys
- **L23233**: 4. Pages: copies and the two answers
- **L23896**: 5. Copies over time: validity and freshness
- **L24053**: 6. Where code may run: places, client files and packages
- **L24215**: 7. Reaction speed: the one measure
- **L24293**: 8. Loading ahead
- **L24387**: 9. Trips
- **L24539**: 10. Privacy: nothing of one visitor reaches another
- **L24629**: 11. Failures: where they show
- **L24765**: 12. Streams, Stop and built-in components
- **L24861**: 13. Forms, passwords and drafts
- **L24978**: 14. Offline, the service worker, push, install and workers
- **L25109**: 15. Download size, browsers and dates
- **L25229**: 16. Errors: one rule
- **L25396**: 17. Lifecycles
- **L25538**: 18. Hover, laros inspect and the build report
- **L25698**: 19. Where the graph sits in the pipeline
- **L25722**: 20. Nodes and bodies
- **L25785**: 21. Links
- **L25821**: 22. Facts
- **L26126**: 23. What links become: the mechanism table
- **L26279**: 24. Server code: the schedule
- **L26377**: 25. Building it, and keeping it current
- **L26434**: 26. The items marked later

## L26628: Compiler
- **L26634**: Sections
- **L26659**: Related topics in other tabs
- **L26671**: 1. What this tab is
- **L26704**: 2. The pipeline
- **L26760**: 3. Five details
- **L26836**: 4. Error nodes
- **L26861**: 5. The graph, as a stage
- **L26882**: 6. What the compiler reads from outside
- **L26910**: 7. Lowering and the emitters: the two output forms
- **L27952**: 8. The language server
- **L28013**: 9. Incremental builds and the 50 ms target
- **L28789**: 10. The front end
- **L29768**: 11. Type checking
- **L30560**: 12. Diagnostics
- **L31063**: 13. The fact engine
- **L32060**: 14. Keys and the route graph
- **L32974**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34028**: 16. Styles and content
- **L34918**: 17. The server runtime: how a server builds and sends a page
- **L36265**: 18. The browser runtime, and the other modules
- **L37544**: 19. The tools built on the compiler
- **L38539**: 20. The parse-back check

## L39364: Runtime
- **L39382**: Sections
- **L39399**: Related topics in other tabs
- **L39415**: Tasks, lifetimes and modules
- **L39495**: Calls and the envelope
- **L39665**: The wire format
- **L39861**: Frames
- **L40027**: The browser runtime: attaching and updating
- **L40190**: Failures and retries
- **L40410**: Writes and idempotency
- **L40595**: The outbox
- **L40643**: Jobs
- **L40741**: Identity in the runtime
- **L40866**: The service worker and the device store
- **L40992**: The server process

## L41073: Security
- **L41079**: Sections
- **L41095**: Related topics in other tabs
- **L41108**: What it protects against
- **L41163**: Trust boundaries
- **L41217**: Providers
- **L41362**: Endpoints and authority
- **L41443**: Page gates
- **L41548**: Owners
- **L41635**: Sensitive data
- **L41721**: Requests from other sites
- **L41824**: Output and the Content Security Policy
- **L41922**: Outside services and webhooks
- **L42015**: What isn't covered yet

## L42069: Deployment
- **L42075**: Sections
- **L42089**: Related topics in other tabs
- **L42102**: What outlives a build
- **L42126**: Hosts and their places
- **L42199**: Place properties
- **L42244**: The manifest
- **L42448**: The compatibility window
- **L42676**: The update flow
- **L42683**: Stored data and time
- **L42702**: Build output
- **L42744**: The build report

## L42856: Technology we reuse
- **L42862**: What Laros builds
- **L42877**: Compiler and editor tools
- **L42907**: Build and server
- **L42923**: Browser runtime
- **L42941**: Data, jobs and storage
- **L42952**: Assets, content and translations
- **L42968**: Quality, testing and observability
- **L42981**: Browser features
- **L43000**: Standards
- **L43014**: Where each tool runs
- **L43036**: Hosts
- **L43042**: Rules for reused tools

## L43117: Roadmap and open questions
- **L43121**: Sections
- **L43132**: What ships when
- **L43228**: Known gaps
- **L43297**: Awaiting confirmation
- **L43317**: Open questions, in blocking order
- **L43339**: Known risks
- **L43412**: Settle while building
