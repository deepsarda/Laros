# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43543 lines). Use exact line numbers with `read_file`.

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
- **L11889**: Styles
- **L12114**: Effects and contexts
- **L12556**: Modules
- **L13052**: Attributes

## L13199: API reference
- **L13207**: Sections
- **L13237**: Related topics in other tabs
- **L13249**: How to read an entry
- **L13272**: The rules every API follows
- **L13302**: One name for one concept
- **L13336**: The example app
- **L13462**: 1. Values: the built-in types and their members
- **L14066**: 2. Failures: results, errors, statuses and deadlines
- **L14338**: 3. The common modules
- **L14647**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14913**: 5. Server functions, endpoints and raw routes
- **L15549**: 6. Sign-in, providers and cookies
- **L16519**: 7. Other services: `http` and npm packages
- **L17058**: 8. Data: the database, tags and freshness
- **L17123**: 9. Live values: reads, streams and their states
- **L17209**: 10. Actions, saves and streams
- **L17903**: 11. Forms, drafts and uploads
- **L18310**: 12. Components, state and the browser
- **L18541**: 13. Pages, navigation, the head, and files
- **L19006**: 14. Markup, built-in components, bindings and styling
- **L19220**: 15. The platform: new builds, offline, workers, web push and installing
- **L19751**: 16. Observability: logs, metrics, traces and browser logs
- **L19883**: 17. Configuration, setting by setting
- **L20201**: 18. Hosts, browsers, downloads and the wire
- **L20593**: 19. Tests
- **L20769**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21234**: The names table

## L22831: The graph
- **L22848**: Sections
- **L22886**: Related topics in other tabs
- **L22901**: 1. The idea on one page
- **L23121**: 2. Words
- **L23201**: 3. Inputs and keys
- **L23354**: 4. Pages: copies and the two answers
- **L24017**: 5. Copies over time: validity and freshness
- **L24174**: 6. Where code may run: places, client files and packages
- **L24336**: 7. Reaction speed: the one measure
- **L24414**: 8. Loading ahead
- **L24508**: 9. Trips
- **L24660**: 10. Privacy: nothing of one visitor reaches another
- **L24750**: 11. Failures: where they show
- **L24886**: 12. Streams, Stop and built-in components
- **L24982**: 13. Forms, passwords and drafts
- **L25099**: 14. Offline, the service worker, push, install and workers
- **L25230**: 15. Download size, browsers and dates
- **L25350**: 16. Errors: one rule
- **L25517**: 17. Lifecycles
- **L25659**: 18. Hover, laros inspect and the build report
- **L25819**: 19. Where the graph sits in the pipeline
- **L25843**: 20. Nodes and bodies
- **L25906**: 21. Links
- **L25942**: 22. Facts
- **L26247**: 23. What links become: the mechanism table
- **L26400**: 24. Server code: the schedule
- **L26498**: 25. Building it, and keeping it current
- **L26555**: 26. The items marked later

## L26749: Compiler
- **L26755**: Sections
- **L26780**: Related topics in other tabs
- **L26792**: 1. What this tab is
- **L26825**: 2. The pipeline
- **L26881**: 3. Five details
- **L26957**: 4. Error nodes
- **L26982**: 5. The graph, as a stage
- **L27003**: 6. What the compiler reads from outside
- **L27033**: 7. Lowering and the emitters: the two output forms
- **L28075**: 8. The language server
- **L28136**: 9. Incremental builds and the 50 ms target
- **L28912**: 10. The front end
- **L29892**: 11. Type checking
- **L30688**: 12. Diagnostics
- **L31191**: 13. The fact engine
- **L32188**: 14. Keys and the route graph
- **L33102**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34156**: 16. Styles and content
- **L35046**: 17. The server runtime: how a server builds and sends a page
- **L36393**: 18. The browser runtime, and the other modules
- **L37672**: 19. The tools built on the compiler
- **L38670**: 20. The parse-back check

## L39480: Runtime
- **L39498**: Sections
- **L39515**: Related topics in other tabs
- **L39531**: Tasks, lifetimes and modules
- **L39611**: Calls and the envelope
- **L39781**: The wire format
- **L39977**: Frames
- **L40143**: The browser runtime: attaching and updating
- **L40306**: Failures and retries
- **L40526**: Writes and idempotency
- **L40711**: The outbox
- **L40759**: Jobs
- **L40857**: Identity in the runtime
- **L40982**: The service worker and the device store
- **L41108**: The server process

## L41189: Security
- **L41195**: Sections
- **L41211**: Related topics in other tabs
- **L41224**: What it protects against
- **L41279**: Trust boundaries
- **L41333**: Providers
- **L41478**: Endpoints and authority
- **L41559**: Page gates
- **L41664**: Owners
- **L41751**: Sensitive data
- **L41837**: Requests from other sites
- **L41940**: Output and the Content Security Policy
- **L42038**: Outside services and webhooks
- **L42131**: What isn't covered yet

## L42185: Deployment
- **L42191**: Sections
- **L42205**: Related topics in other tabs
- **L42218**: What outlives a build
- **L42242**: Hosts and their places
- **L42315**: Place properties
- **L42360**: The manifest
- **L42564**: The compatibility window
- **L42792**: The update flow
- **L42799**: Stored data and time
- **L42818**: Build output
- **L42860**: The build report

## L42972: Technology we reuse
- **L42978**: What Laros builds
- **L42993**: Compiler and editor tools
- **L43022**: Build and server
- **L43038**: Browser runtime
- **L43056**: Data, jobs and storage
- **L43067**: Assets, content and translations
- **L43083**: Quality, testing and observability
- **L43096**: Browser features
- **L43115**: Standards
- **L43129**: Where each tool runs
- **L43151**: Hosts
- **L43157**: Rules for reused tools

## L43231: Roadmap and open questions
- **L43235**: Sections
- **L43246**: What ships when
- **L43342**: Known gaps
- **L43411**: Awaiting confirmation
- **L43431**: Open questions, in blocking order
- **L43453**: Known risks
- **L43526**: Settle while building
