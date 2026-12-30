# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43563 lines). Use exact line numbers with `read_file`.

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
- **L1545**: Pages
- **L2630**: Data
- **L5492**: Delivery
- **L6002**: More features
- **L6595**: Shipping

## L7151: Language specification
- **L7159**: Sections
- **L7177**: Related topics in other tabs
- **L7192**: How to read this specification
- **L7288**: Lexical structure
- **L7958**: Types
- **L9091**: Declarations
- **L9814**: Expressions
- **L10442**: Statements
- **L10810**: Patterns
- **L11032**: Errors
- **L11225**: Markup
- **L11890**: Styles
- **L12115**: Effects and contexts
- **L12557**: Modules
- **L13054**: Attributes

## L13201: API reference
- **L13209**: Sections
- **L13239**: Related topics in other tabs
- **L13251**: How to read an entry
- **L13274**: The rules every API follows
- **L13304**: One name for one concept
- **L13338**: The example app
- **L13464**: 1. Values: the built-in types and their members
- **L14078**: 2. Failures: results, errors, statuses and deadlines
- **L14350**: 3. The common modules
- **L14659**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14925**: 5. Server functions, endpoints and raw routes
- **L15561**: 6. Sign-in, providers and cookies
- **L16531**: 7. Other services: `http` and npm packages
- **L17074**: 8. Data: the database, tags and freshness
- **L17139**: 9. Live values: reads, streams and their states
- **L17225**: 10. Actions, saves and streams
- **L17930**: 11. Forms, drafts and uploads
- **L18337**: 12. Components, state and the browser
- **L18568**: 13. Pages, navigation, the head, and files
- **L19033**: 14. Markup, built-in components, bindings and styling
- **L19247**: 15. The platform: new builds, offline, workers, web push and installing
- **L19787**: 16. Observability: logs, metrics, traces and browser logs
- **L19919**: 17. Configuration, setting by setting
- **L20237**: 18. Hosts, browsers, downloads and the wire
- **L20629**: 19. Tests
- **L20818**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21283**: The names table

## L22889: The graph
- **L22906**: Sections
- **L22944**: Related topics in other tabs
- **L22959**: 1. The idea on one page
- **L23179**: 2. Words
- **L23259**: 3. Inputs and keys
- **L23412**: 4. Pages: copies and the two answers
- **L24075**: 5. Copies over time: validity and freshness
- **L24232**: 6. Where code may run: places, client files and packages
- **L24394**: 7. Reaction speed: the one measure
- **L24472**: 8. Loading ahead
- **L24566**: 9. Trips
- **L24718**: 10. Privacy: nothing of one visitor reaches another
- **L24808**: 11. Failures: where they show
- **L24944**: 12. Streams, Stop and built-in components
- **L25040**: 13. Forms, passwords and drafts
- **L25157**: 14. Offline, the service worker, push, install and workers
- **L25288**: 15. Download size, browsers and dates
- **L25408**: 16. Errors: one rule
- **L25575**: 17. Lifecycles
- **L25717**: 18. Hover, laros inspect and the build report
- **L25877**: 19. Where the graph sits in the pipeline
- **L25901**: 20. Nodes and bodies
- **L25964**: 21. Links
- **L26000**: 22. Facts
- **L26305**: 23. What links become: the mechanism table
- **L26458**: 24. Server code: the schedule
- **L26556**: 25. Building it, and keeping it current
- **L26613**: 26. The items marked later

## L26807: Compiler
- **L26813**: Sections
- **L26838**: Related topics in other tabs
- **L26850**: 1. What this tab is
- **L26883**: 2. The pipeline
- **L26939**: 3. Five details
- **L27016**: 4. Error nodes
- **L27041**: 5. The graph, as a stage
- **L27062**: 6. What the compiler reads from outside
- **L27092**: 7. Lowering and the emitters: the two output forms
- **L28134**: 8. The language server
- **L28195**: 9. Incremental builds and the 50 ms target
- **L28971**: 10. The front end
- **L29953**: 11. Type checking
- **L30751**: 12. Diagnostics
- **L31254**: 13. The fact engine
- **L32251**: 14. Keys and the route graph
- **L33165**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34219**: 16. Styles and content
- **L35109**: 17. The server runtime: how a server builds and sends a page
- **L36456**: 18. The browser runtime, and the other modules
- **L37735**: 19. The tools built on the compiler
- **L38733**: 20. The parse-back check

## L39500: Runtime
- **L39518**: Sections
- **L39535**: Related topics in other tabs
- **L39551**: Tasks, lifetimes and modules
- **L39631**: Calls and the envelope
- **L39801**: The wire format
- **L39997**: Frames
- **L40163**: The browser runtime: attaching and updating
- **L40326**: Failures and retries
- **L40546**: Writes and idempotency
- **L40731**: The outbox
- **L40779**: Jobs
- **L40877**: Identity in the runtime
- **L41002**: The service worker and the device store
- **L41128**: The server process

## L41209: Security
- **L41215**: Sections
- **L41231**: Related topics in other tabs
- **L41244**: What it protects against
- **L41299**: Trust boundaries
- **L41353**: Providers
- **L41498**: Endpoints and authority
- **L41579**: Page gates
- **L41684**: Owners
- **L41771**: Sensitive data
- **L41857**: Requests from other sites
- **L41960**: Output and the Content Security Policy
- **L42058**: Outside services and webhooks
- **L42151**: What isn't covered yet

## L42205: Deployment
- **L42211**: Sections
- **L42225**: Related topics in other tabs
- **L42238**: What outlives a build
- **L42262**: Hosts and their places
- **L42335**: Place properties
- **L42380**: The manifest
- **L42584**: The compatibility window
- **L42812**: The update flow
- **L42819**: Stored data and time
- **L42838**: Build output
- **L42880**: The build report

## L42992: Technology we reuse
- **L42998**: What Laros builds
- **L43013**: Compiler and editor tools
- **L43042**: Build and server
- **L43058**: Browser runtime
- **L43076**: Data, jobs and storage
- **L43087**: Assets, content and translations
- **L43103**: Quality, testing and observability
- **L43116**: Browser features
- **L43135**: Standards
- **L43149**: Where each tool runs
- **L43171**: Hosts
- **L43177**: Rules for reused tools

## L43251: Roadmap and open questions
- **L43255**: Sections
- **L43266**: What ships when
- **L43362**: Known gaps
- **L43431**: Awaiting confirmation
- **L43451**: Open questions, in blocking order
- **L43473**: Known risks
- **L43546**: Settle while building
