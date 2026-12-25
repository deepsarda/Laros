# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43154 lines). Use exact line numbers with `read_file`.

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
- **L563**: The language
- **L1542**: Pages
- **L2627**: Data
- **L5480**: Delivery
- **L5988**: More features
- **L6575**: Shipping

## L7131: Language specification
- **L7139**: Sections
- **L7157**: Related topics in other tabs
- **L7172**: How to read this specification
- **L7266**: Lexical structure
- **L7840**: Types
- **L8969**: Declarations
- **L9637**: Expressions
- **L10248**: Statements
- **L10615**: Patterns
- **L10826**: Errors
- **L11019**: Markup
- **L11662**: Styles
- **L11887**: Effects and contexts
- **L12329**: Modules
- **L12805**: Attributes

## L12952: API reference
- **L12960**: Sections
- **L12990**: Related topics in other tabs
- **L13002**: How to read an entry
- **L13025**: The rules every API follows
- **L13055**: One name for one concept
- **L13089**: The example app
- **L13215**: 1. Values: the built-in types and their members
- **L13817**: 2. Failures: results, errors, statuses and deadlines
- **L14089**: 3. The common modules
- **L14395**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14658**: 5. Server functions, endpoints and raw routes
- **L15293**: 6. Sign-in, providers and cookies
- **L16263**: 7. Other services: `http` and npm packages
- **L16780**: 8. Data: the database, tags and freshness
- **L16845**: 9. Live values: reads, streams and their states
- **L16931**: 10. Actions, saves and streams
- **L17608**: 11. Forms, drafts and uploads
- **L18015**: 12. Components, state and the browser
- **L18246**: 13. Pages, navigation, the head, and files
- **L18711**: 14. Markup, built-in components, bindings and styling
- **L18923**: 15. The platform: new builds, offline, workers, web push and installing
- **L19453**: 16. Observability: logs, metrics, traces and browser logs
- **L19585**: 17. Configuration, setting by setting
- **L19885**: 18. Hosts, browsers, downloads and the wire
- **L20277**: 19. Tests
- **L20453**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20903**: The names table

## L22485: The graph
- **L22502**: Sections
- **L22540**: Related topics in other tabs
- **L22555**: 1. The idea on one page
- **L22775**: 2. Words
- **L22855**: 3. Inputs and keys
- **L23008**: 4. Pages: copies and the two answers
- **L23671**: 5. Copies over time: validity and freshness
- **L23828**: 6. Where code may run: places, client files and packages
- **L23990**: 7. Reaction speed: the one measure
- **L24068**: 8. Loading ahead
- **L24162**: 9. Trips
- **L24314**: 10. Privacy: nothing of one visitor reaches another
- **L24404**: 11. Failures: where they show
- **L24540**: 12. Streams, Stop and built-in components
- **L24636**: 13. Forms, passwords and drafts
- **L24753**: 14. Offline, the service worker, push, install and workers
- **L24884**: 15. Download size, browsers and dates
- **L25004**: 16. Errors: one rule
- **L25171**: 17. Lifecycles
- **L25313**: 18. Hover, laros inspect and the build report
- **L25473**: 19. Where the graph sits in the pipeline
- **L25497**: 20. Nodes and bodies
- **L25560**: 21. Links
- **L25596**: 22. Facts
- **L25901**: 23. What links become: the mechanism table
- **L26054**: 24. Server code: the schedule
- **L26152**: 25. Building it, and keeping it current
- **L26209**: 26. The items marked later

## L26403: Compiler
- **L26409**: Sections
- **L26434**: Related topics in other tabs
- **L26446**: 1. What this tab is
- **L26479**: 2. The pipeline
- **L26535**: 3. Five details
- **L26611**: 4. Error nodes
- **L26636**: 5. The graph, as a stage
- **L26657**: 6. What the compiler reads from outside
- **L26685**: 7. Lowering and the emitters: the two output forms
- **L27727**: 8. The language server
- **L27788**: 9. Incremental builds and the 50 ms target
- **L28562**: 10. The front end
- **L29527**: 11. Type checking
- **L30319**: 12. Diagnostics
- **L30801**: 13. The fact engine
- **L31798**: 14. Keys and the route graph
- **L32712**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33766**: 16. Styles and content
- **L34656**: 17. The server runtime: how a server builds and sends a page
- **L36003**: 18. The browser runtime, and the other modules
- **L37281**: 19. The tools built on the compiler
- **L38279**: 20. The parse-back check

## L39089: Runtime
- **L39107**: Sections
- **L39124**: Related topics in other tabs
- **L39140**: Tasks, lifetimes and modules
- **L39220**: Calls and the envelope
- **L39390**: The wire format
- **L39586**: Frames
- **L39752**: The browser runtime: attaching and updating
- **L39915**: Failures and retries
- **L40135**: Writes and idempotency
- **L40320**: The outbox
- **L40368**: Jobs
- **L40466**: Identity in the runtime
- **L40591**: The service worker and the device store
- **L40717**: The server process

## L40798: Security
- **L40804**: Sections
- **L40820**: Related topics in other tabs
- **L40833**: What it protects against
- **L40888**: Trust boundaries
- **L40942**: Providers
- **L41087**: Endpoints and authority
- **L41168**: Page gates
- **L41273**: Owners
- **L41360**: Sensitive data
- **L41446**: Requests from other sites
- **L41549**: Output and the Content Security Policy
- **L41647**: Outside services and webhooks
- **L41740**: What isn't covered yet

## L41794: Deployment
- **L41800**: Sections
- **L41814**: Related topics in other tabs
- **L41827**: What outlives a build
- **L41851**: Hosts and their places
- **L41924**: Place properties
- **L41969**: The manifest
- **L42173**: The compatibility window
- **L42401**: The update flow
- **L42408**: Stored data and time
- **L42427**: Build output
- **L42469**: The build report

## L42581: Technology we reuse
- **L42587**: What Laros builds
- **L42602**: Compiler and editor tools
- **L42632**: Build and server
- **L42648**: Browser runtime
- **L42666**: Data, jobs and storage
- **L42677**: Assets, content and translations
- **L42693**: Quality, testing and observability
- **L42706**: Browser features
- **L42725**: Standards
- **L42739**: Where each tool runs
- **L42761**: Hosts
- **L42767**: Rules for reused tools

## L42842: Roadmap and open questions
- **L42846**: Sections
- **L42857**: What ships when
- **L42953**: Known gaps
- **L43022**: Awaiting confirmation
- **L43042**: Open questions, in blocking order
- **L43064**: Known risks
- **L43137**: Settle while building
