# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43629 lines). Use exact line numbers with `read_file`.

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
- **L1559**: Pages
- **L2645**: Data
- **L5513**: Delivery
- **L6023**: More features
- **L6616**: Shipping

## L7172: Language specification
- **L7180**: Sections
- **L7198**: Related topics in other tabs
- **L7213**: How to read this specification
- **L7309**: Lexical structure
- **L7980**: Types
- **L9139**: Declarations
- **L9864**: Expressions
- **L10495**: Statements
- **L10864**: Patterns
- **L11087**: Errors
- **L11281**: Markup
- **L11960**: Styles
- **L12185**: Effects and contexts
- **L12629**: Modules
- **L13097**: Attributes

## L13244: API reference
- **L13252**: Sections
- **L13282**: Related topics in other tabs
- **L13294**: How to read an entry
- **L13317**: The rules every API follows
- **L13347**: One name for one concept
- **L13381**: The example app
- **L13507**: 1. Values: the built-in types and their members
- **L14129**: 2. Failures: results, errors, statuses and deadlines
- **L14402**: 3. The common modules
- **L14712**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14981**: 5. Server functions, endpoints and raw routes
- **L15620**: 6. Sign-in, providers and cookies
- **L16590**: 7. Other services: `http` and npm packages
- **L17147**: 8. Data: the database, tags and freshness
- **L17212**: 9. Live values: reads, streams and their states
- **L17298**: 10. Actions, saves and streams
- **L18006**: 11. Forms, drafts and uploads
- **L18414**: 12. Components, state and the browser
- **L18645**: 13. Pages, navigation, the head, and files
- **L19121**: 14. Markup, built-in components, bindings and styling
- **L19335**: 15. The platform: new builds, offline, workers, web push and installing
- **L19875**: 16. Observability: logs, metrics, traces and browser logs
- **L20007**: 17. Configuration, setting by setting
- **L20325**: 18. Hosts, browsers, downloads and the wire
- **L20717**: 19. Tests
- **L20906**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21371**: The names table

## L22977: The graph
- **L22994**: Sections
- **L23032**: Related topics in other tabs
- **L23047**: 1. The idea on one page
- **L23267**: 2. Words
- **L23347**: 3. Inputs and keys
- **L23500**: 4. Pages: copies and the two answers
- **L24163**: 5. Copies over time: validity and freshness
- **L24320**: 6. Where code may run: places, client files and packages
- **L24482**: 7. Reaction speed: the one measure
- **L24560**: 8. Loading ahead
- **L24654**: 9. Trips
- **L24806**: 10. Privacy: nothing of one visitor reaches another
- **L24896**: 11. Failures: where they show
- **L25032**: 12. Streams, Stop and built-in components
- **L25128**: 13. Forms, passwords and drafts
- **L25245**: 14. Offline, the service worker, push, install and workers
- **L25376**: 15. Download size, browsers and dates
- **L25496**: 16. Errors: one rule
- **L25663**: 17. Lifecycles
- **L25805**: 18. Hover, laros inspect and the build report
- **L25965**: 19. Where the graph sits in the pipeline
- **L25989**: 20. Nodes and bodies
- **L26052**: 21. Links
- **L26088**: 22. Facts
- **L26393**: 23. What links become: the mechanism table
- **L26546**: 24. Server code: the schedule
- **L26644**: 25. Building it, and keeping it current
- **L26701**: 26. The items marked later

## L26895: Compiler
- **L26901**: Sections
- **L26926**: Related topics in other tabs
- **L26938**: 1. What this tab is
- **L26971**: 2. The pipeline
- **L27027**: 3. Five details
- **L27104**: 4. Error nodes
- **L27129**: 5. The graph, as a stage
- **L27150**: 6. What the compiler reads from outside
- **L27180**: 7. Lowering and the emitters: the two output forms
- **L28223**: 8. The language server
- **L28284**: 9. Incremental builds and the 50 ms target
- **L29059**: 10. The front end
- **L30041**: 11. Type checking
- **L30819**: 12. Diagnostics
- **L31320**: 13. The fact engine
- **L32317**: 14. Keys and the route graph
- **L33231**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34285**: 16. Styles and content
- **L35175**: 17. The server runtime: how a server builds and sends a page
- **L36522**: 18. The browser runtime, and the other modules
- **L37801**: 19. The tools built on the compiler
- **L38799**: 20. The parse-back check

## L39566: Runtime
- **L39584**: Sections
- **L39601**: Related topics in other tabs
- **L39617**: Tasks, lifetimes and modules
- **L39697**: Calls and the envelope
- **L39867**: The wire format
- **L40063**: Frames
- **L40229**: The browser runtime: attaching and updating
- **L40392**: Failures and retries
- **L40612**: Writes and idempotency
- **L40797**: The outbox
- **L40845**: Jobs
- **L40943**: Identity in the runtime
- **L41068**: The service worker and the device store
- **L41194**: The server process

## L41275: Security
- **L41281**: Sections
- **L41297**: Related topics in other tabs
- **L41310**: What it protects against
- **L41365**: Trust boundaries
- **L41419**: Providers
- **L41564**: Endpoints and authority
- **L41645**: Page gates
- **L41750**: Owners
- **L41837**: Sensitive data
- **L41923**: Requests from other sites
- **L42026**: Output and the Content Security Policy
- **L42124**: Outside services and webhooks
- **L42217**: What isn't covered yet

## L42271: Deployment
- **L42277**: Sections
- **L42291**: Related topics in other tabs
- **L42304**: What outlives a build
- **L42328**: Hosts and their places
- **L42401**: Place properties
- **L42446**: The manifest
- **L42650**: The compatibility window
- **L42878**: The update flow
- **L42885**: Stored data and time
- **L42904**: Build output
- **L42946**: The build report

## L43058: Technology we reuse
- **L43064**: What Laros builds
- **L43079**: Compiler and editor tools
- **L43108**: Build and server
- **L43124**: Browser runtime
- **L43142**: Data, jobs and storage
- **L43153**: Assets, content and translations
- **L43169**: Quality, testing and observability
- **L43182**: Browser features
- **L43201**: Standards
- **L43215**: Where each tool runs
- **L43237**: Hosts
- **L43243**: Rules for reused tools

## L43317: Roadmap and open questions
- **L43321**: Sections
- **L43332**: What ships when
- **L43428**: Known gaps
- **L43497**: Awaiting confirmation
- **L43517**: Open questions, in blocking order
- **L43539**: Known risks
- **L43612**: Settle while building
