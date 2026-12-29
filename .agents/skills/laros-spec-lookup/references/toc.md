# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43410 lines). Use exact line numbers with `read_file`.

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
- **L9088**: Declarations
- **L9810**: Expressions
- **L10421**: Statements
- **L10789**: Patterns
- **L11001**: Errors
- **L11194**: Markup
- **L11857**: Styles
- **L12082**: Effects and contexts
- **L12524**: Modules
- **L13020**: Attributes

## L13167: API reference
- **L13175**: Sections
- **L13205**: Related topics in other tabs
- **L13217**: How to read an entry
- **L13240**: The rules every API follows
- **L13270**: One name for one concept
- **L13304**: The example app
- **L13430**: 1. Values: the built-in types and their members
- **L14032**: 2. Failures: results, errors, statuses and deadlines
- **L14304**: 3. The common modules
- **L14612**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14878**: 5. Server functions, endpoints and raw routes
- **L15514**: 6. Sign-in, providers and cookies
- **L16484**: 7. Other services: `http` and npm packages
- **L17001**: 8. Data: the database, tags and freshness
- **L17066**: 9. Live values: reads, streams and their states
- **L17152**: 10. Actions, saves and streams
- **L17829**: 11. Forms, drafts and uploads
- **L18236**: 12. Components, state and the browser
- **L18467**: 13. Pages, navigation, the head, and files
- **L18932**: 14. Markup, built-in components, bindings and styling
- **L19144**: 15. The platform: new builds, offline, workers, web push and installing
- **L19674**: 16. Observability: logs, metrics, traces and browser logs
- **L19806**: 17. Configuration, setting by setting
- **L20106**: 18. Hosts, browsers, downloads and the wire
- **L20498**: 19. Tests
- **L20674**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21125**: The names table

## L22707: The graph
- **L22724**: Sections
- **L22762**: Related topics in other tabs
- **L22777**: 1. The idea on one page
- **L22997**: 2. Words
- **L23077**: 3. Inputs and keys
- **L23230**: 4. Pages: copies and the two answers
- **L23893**: 5. Copies over time: validity and freshness
- **L24050**: 6. Where code may run: places, client files and packages
- **L24212**: 7. Reaction speed: the one measure
- **L24290**: 8. Loading ahead
- **L24384**: 9. Trips
- **L24536**: 10. Privacy: nothing of one visitor reaches another
- **L24626**: 11. Failures: where they show
- **L24762**: 12. Streams, Stop and built-in components
- **L24858**: 13. Forms, passwords and drafts
- **L24975**: 14. Offline, the service worker, push, install and workers
- **L25106**: 15. Download size, browsers and dates
- **L25226**: 16. Errors: one rule
- **L25393**: 17. Lifecycles
- **L25535**: 18. Hover, laros inspect and the build report
- **L25695**: 19. Where the graph sits in the pipeline
- **L25719**: 20. Nodes and bodies
- **L25782**: 21. Links
- **L25818**: 22. Facts
- **L26123**: 23. What links become: the mechanism table
- **L26276**: 24. Server code: the schedule
- **L26374**: 25. Building it, and keeping it current
- **L26431**: 26. The items marked later

## L26625: Compiler
- **L26631**: Sections
- **L26656**: Related topics in other tabs
- **L26668**: 1. What this tab is
- **L26701**: 2. The pipeline
- **L26757**: 3. Five details
- **L26833**: 4. Error nodes
- **L26858**: 5. The graph, as a stage
- **L26879**: 6. What the compiler reads from outside
- **L26907**: 7. Lowering and the emitters: the two output forms
- **L27949**: 8. The language server
- **L28010**: 9. Incremental builds and the 50 ms target
- **L28786**: 10. The front end
- **L29765**: 11. Type checking
- **L30557**: 12. Diagnostics
- **L31060**: 13. The fact engine
- **L32057**: 14. Keys and the route graph
- **L32971**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34025**: 16. Styles and content
- **L34915**: 17. The server runtime: how a server builds and sends a page
- **L36262**: 18. The browser runtime, and the other modules
- **L37540**: 19. The tools built on the compiler
- **L38535**: 20. The parse-back check

## L39345: Runtime
- **L39363**: Sections
- **L39380**: Related topics in other tabs
- **L39396**: Tasks, lifetimes and modules
- **L39476**: Calls and the envelope
- **L39646**: The wire format
- **L39842**: Frames
- **L40008**: The browser runtime: attaching and updating
- **L40171**: Failures and retries
- **L40391**: Writes and idempotency
- **L40576**: The outbox
- **L40624**: Jobs
- **L40722**: Identity in the runtime
- **L40847**: The service worker and the device store
- **L40973**: The server process

## L41054: Security
- **L41060**: Sections
- **L41076**: Related topics in other tabs
- **L41089**: What it protects against
- **L41144**: Trust boundaries
- **L41198**: Providers
- **L41343**: Endpoints and authority
- **L41424**: Page gates
- **L41529**: Owners
- **L41616**: Sensitive data
- **L41702**: Requests from other sites
- **L41805**: Output and the Content Security Policy
- **L41903**: Outside services and webhooks
- **L41996**: What isn't covered yet

## L42050: Deployment
- **L42056**: Sections
- **L42070**: Related topics in other tabs
- **L42083**: What outlives a build
- **L42107**: Hosts and their places
- **L42180**: Place properties
- **L42225**: The manifest
- **L42429**: The compatibility window
- **L42657**: The update flow
- **L42664**: Stored data and time
- **L42683**: Build output
- **L42725**: The build report

## L42837: Technology we reuse
- **L42843**: What Laros builds
- **L42858**: Compiler and editor tools
- **L42888**: Build and server
- **L42904**: Browser runtime
- **L42922**: Data, jobs and storage
- **L42933**: Assets, content and translations
- **L42949**: Quality, testing and observability
- **L42962**: Browser features
- **L42981**: Standards
- **L42995**: Where each tool runs
- **L43017**: Hosts
- **L43023**: Rules for reused tools

## L43098: Roadmap and open questions
- **L43102**: Sections
- **L43113**: What ships when
- **L43209**: Known gaps
- **L43278**: Awaiting confirmation
- **L43298**: Open questions, in blocking order
- **L43320**: Known risks
- **L43393**: Settle while building
