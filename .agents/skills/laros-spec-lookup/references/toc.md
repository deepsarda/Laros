# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43607 lines). Use exact line numbers with `read_file`.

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
- **L1556**: Pages
- **L2642**: Data
- **L5510**: Delivery
- **L6020**: More features
- **L6613**: Shipping

## L7169: Language specification
- **L7177**: Sections
- **L7195**: Related topics in other tabs
- **L7210**: How to read this specification
- **L7306**: Lexical structure
- **L7977**: Types
- **L9118**: Declarations
- **L9843**: Expressions
- **L10474**: Statements
- **L10843**: Patterns
- **L11065**: Errors
- **L11259**: Markup
- **L11938**: Styles
- **L12163**: Effects and contexts
- **L12607**: Modules
- **L13075**: Attributes

## L13222: API reference
- **L13230**: Sections
- **L13260**: Related topics in other tabs
- **L13272**: How to read an entry
- **L13295**: The rules every API follows
- **L13325**: One name for one concept
- **L13359**: The example app
- **L13485**: 1. Values: the built-in types and their members
- **L14107**: 2. Failures: results, errors, statuses and deadlines
- **L14380**: 3. The common modules
- **L14690**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14959**: 5. Server functions, endpoints and raw routes
- **L15598**: 6. Sign-in, providers and cookies
- **L16568**: 7. Other services: `http` and npm packages
- **L17125**: 8. Data: the database, tags and freshness
- **L17190**: 9. Live values: reads, streams and their states
- **L17276**: 10. Actions, saves and streams
- **L17984**: 11. Forms, drafts and uploads
- **L18392**: 12. Components, state and the browser
- **L18623**: 13. Pages, navigation, the head, and files
- **L19099**: 14. Markup, built-in components, bindings and styling
- **L19313**: 15. The platform: new builds, offline, workers, web push and installing
- **L19853**: 16. Observability: logs, metrics, traces and browser logs
- **L19985**: 17. Configuration, setting by setting
- **L20303**: 18. Hosts, browsers, downloads and the wire
- **L20695**: 19. Tests
- **L20884**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21349**: The names table

## L22956: The graph
- **L22973**: Sections
- **L23011**: Related topics in other tabs
- **L23026**: 1. The idea on one page
- **L23246**: 2. Words
- **L23326**: 3. Inputs and keys
- **L23479**: 4. Pages: copies and the two answers
- **L24142**: 5. Copies over time: validity and freshness
- **L24299**: 6. Where code may run: places, client files and packages
- **L24461**: 7. Reaction speed: the one measure
- **L24539**: 8. Loading ahead
- **L24633**: 9. Trips
- **L24785**: 10. Privacy: nothing of one visitor reaches another
- **L24875**: 11. Failures: where they show
- **L25011**: 12. Streams, Stop and built-in components
- **L25107**: 13. Forms, passwords and drafts
- **L25224**: 14. Offline, the service worker, push, install and workers
- **L25355**: 15. Download size, browsers and dates
- **L25475**: 16. Errors: one rule
- **L25642**: 17. Lifecycles
- **L25784**: 18. Hover, laros inspect and the build report
- **L25944**: 19. Where the graph sits in the pipeline
- **L25968**: 20. Nodes and bodies
- **L26031**: 21. Links
- **L26067**: 22. Facts
- **L26372**: 23. What links become: the mechanism table
- **L26525**: 24. Server code: the schedule
- **L26623**: 25. Building it, and keeping it current
- **L26680**: 26. The items marked later

## L26874: Compiler
- **L26880**: Sections
- **L26905**: Related topics in other tabs
- **L26917**: 1. What this tab is
- **L26950**: 2. The pipeline
- **L27006**: 3. Five details
- **L27083**: 4. Error nodes
- **L27108**: 5. The graph, as a stage
- **L27129**: 6. What the compiler reads from outside
- **L27159**: 7. Lowering and the emitters: the two output forms
- **L28201**: 8. The language server
- **L28262**: 9. Incremental builds and the 50 ms target
- **L29037**: 10. The front end
- **L30019**: 11. Type checking
- **L30797**: 12. Diagnostics
- **L31298**: 13. The fact engine
- **L32295**: 14. Keys and the route graph
- **L33209**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34263**: 16. Styles and content
- **L35153**: 17. The server runtime: how a server builds and sends a page
- **L36500**: 18. The browser runtime, and the other modules
- **L37779**: 19. The tools built on the compiler
- **L38777**: 20. The parse-back check

## L39544: Runtime
- **L39562**: Sections
- **L39579**: Related topics in other tabs
- **L39595**: Tasks, lifetimes and modules
- **L39675**: Calls and the envelope
- **L39845**: The wire format
- **L40041**: Frames
- **L40207**: The browser runtime: attaching and updating
- **L40370**: Failures and retries
- **L40590**: Writes and idempotency
- **L40775**: The outbox
- **L40823**: Jobs
- **L40921**: Identity in the runtime
- **L41046**: The service worker and the device store
- **L41172**: The server process

## L41253: Security
- **L41259**: Sections
- **L41275**: Related topics in other tabs
- **L41288**: What it protects against
- **L41343**: Trust boundaries
- **L41397**: Providers
- **L41542**: Endpoints and authority
- **L41623**: Page gates
- **L41728**: Owners
- **L41815**: Sensitive data
- **L41901**: Requests from other sites
- **L42004**: Output and the Content Security Policy
- **L42102**: Outside services and webhooks
- **L42195**: What isn't covered yet

## L42249: Deployment
- **L42255**: Sections
- **L42269**: Related topics in other tabs
- **L42282**: What outlives a build
- **L42306**: Hosts and their places
- **L42379**: Place properties
- **L42424**: The manifest
- **L42628**: The compatibility window
- **L42856**: The update flow
- **L42863**: Stored data and time
- **L42882**: Build output
- **L42924**: The build report

## L43036: Technology we reuse
- **L43042**: What Laros builds
- **L43057**: Compiler and editor tools
- **L43086**: Build and server
- **L43102**: Browser runtime
- **L43120**: Data, jobs and storage
- **L43131**: Assets, content and translations
- **L43147**: Quality, testing and observability
- **L43160**: Browser features
- **L43179**: Standards
- **L43193**: Where each tool runs
- **L43215**: Hosts
- **L43221**: Rules for reused tools

## L43295: Roadmap and open questions
- **L43299**: Sections
- **L43310**: What ships when
- **L43406**: Known gaps
- **L43475**: Awaiting confirmation
- **L43495**: Open questions, in blocking order
- **L43517**: Known risks
- **L43590**: Settle while building
