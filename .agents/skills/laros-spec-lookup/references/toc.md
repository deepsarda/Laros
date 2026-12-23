# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (42866 lines). Use exact line numbers with `read_file`.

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
- **L561**: The language
- **L1534**: Pages
- **L2619**: Data
- **L5472**: Delivery
- **L5980**: More features
- **L6567**: Shipping

## L7123: Language specification
- **L7131**: Sections
- **L7149**: Related topics in other tabs
- **L7164**: How to read this specification
- **L7258**: Lexical structure
- **L7798**: Types
- **L8926**: Declarations
- **L9553**: Expressions
- **L10131**: Statements
- **L10477**: Patterns
- **L10688**: Errors
- **L10881**: Markup
- **L11476**: Styles
- **L11701**: Effects and contexts
- **L12143**: Modules
- **L12580**: Attributes

## L12727: API reference
- **L12735**: Sections
- **L12765**: Related topics in other tabs
- **L12777**: How to read an entry
- **L12800**: The rules every API follows
- **L12830**: One name for one concept
- **L12864**: The example app
- **L12990**: 1. Values: the built-in types and their members
- **L13592**: 2. Failures: results, errors, statuses and deadlines
- **L13864**: 3. The common modules
- **L14126**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14389**: 5. Server functions, endpoints and raw routes
- **L15023**: 6. Sign-in, providers and cookies
- **L15993**: 7. Other services: `http` and npm packages
- **L16510**: 8. Data: the database, tags and freshness
- **L16575**: 9. Live values: reads, streams and their states
- **L16661**: 10. Actions, saves and streams
- **L17338**: 11. Forms, drafts and uploads
- **L17745**: 12. Components, state and the browser
- **L17976**: 13. Pages, navigation, the head, and files
- **L18441**: 14. Markup, built-in components, bindings and styling
- **L18653**: 15. The platform: new builds, offline, workers, web push and installing
- **L19183**: 16. Observability: logs, metrics, traces and browser logs
- **L19315**: 17. Configuration, setting by setting
- **L19615**: 18. Hosts, browsers, downloads and the wire
- **L20007**: 19. Tests
- **L20183**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20631**: The names table

## L22213: The graph
- **L22230**: Sections
- **L22268**: Related topics in other tabs
- **L22283**: 1. The idea on one page
- **L22503**: 2. Words
- **L22583**: 3. Inputs and keys
- **L22736**: 4. Pages: copies and the two answers
- **L23399**: 5. Copies over time: validity and freshness
- **L23556**: 6. Where code may run: places, client files and packages
- **L23718**: 7. Reaction speed: the one measure
- **L23796**: 8. Loading ahead
- **L23890**: 9. Trips
- **L24042**: 10. Privacy: nothing of one visitor reaches another
- **L24132**: 11. Failures: where they show
- **L24268**: 12. Streams, Stop and built-in components
- **L24364**: 13. Forms, passwords and drafts
- **L24481**: 14. Offline, the service worker, push, install and workers
- **L24612**: 15. Download size, browsers and dates
- **L24732**: 16. Errors: one rule
- **L24899**: 17. Lifecycles
- **L25041**: 18. Hover, laros inspect and the build report
- **L25201**: 19. Where the graph sits in the pipeline
- **L25225**: 20. Nodes and bodies
- **L25288**: 21. Links
- **L25324**: 22. Facts
- **L25629**: 23. What links become: the mechanism table
- **L25782**: 24. Server code: the schedule
- **L25880**: 25. Building it, and keeping it current
- **L25937**: 26. The items marked later

## L26131: Compiler
- **L26137**: Sections
- **L26162**: Related topics in other tabs
- **L26174**: 1. What this tab is
- **L26207**: 2. The pipeline
- **L26263**: 3. Five details
- **L26339**: 4. Error nodes
- **L26364**: 5. The graph, as a stage
- **L26385**: 6. What the compiler reads from outside
- **L26413**: 7. Lowering and the emitters: the two output forms
- **L27455**: 8. The language server
- **L27516**: 9. Incremental builds and the 50 ms target
- **L28290**: 10. The front end
- **L29246**: 11. Type checking
- **L30037**: 12. Diagnostics
- **L30513**: 13. The fact engine
- **L31510**: 14. Keys and the route graph
- **L32424**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33478**: 16. Styles and content
- **L34368**: 17. The server runtime: how a server builds and sends a page
- **L35715**: 18. The browser runtime, and the other modules
- **L36993**: 19. The tools built on the compiler
- **L37991**: 20. The parse-back check

## L38801: Runtime
- **L38819**: Sections
- **L38836**: Related topics in other tabs
- **L38852**: Tasks, lifetimes and modules
- **L38932**: Calls and the envelope
- **L39102**: The wire format
- **L39298**: Frames
- **L39464**: The browser runtime: attaching and updating
- **L39627**: Failures and retries
- **L39847**: Writes and idempotency
- **L40032**: The outbox
- **L40080**: Jobs
- **L40178**: Identity in the runtime
- **L40303**: The service worker and the device store
- **L40429**: The server process

## L40510: Security
- **L40516**: Sections
- **L40532**: Related topics in other tabs
- **L40545**: What it protects against
- **L40600**: Trust boundaries
- **L40654**: Providers
- **L40799**: Endpoints and authority
- **L40880**: Page gates
- **L40985**: Owners
- **L41072**: Sensitive data
- **L41158**: Requests from other sites
- **L41261**: Output and the Content Security Policy
- **L41359**: Outside services and webhooks
- **L41452**: What isn't covered yet

## L41506: Deployment
- **L41512**: Sections
- **L41526**: Related topics in other tabs
- **L41539**: What outlives a build
- **L41563**: Hosts and their places
- **L41636**: Place properties
- **L41681**: The manifest
- **L41885**: The compatibility window
- **L42113**: The update flow
- **L42120**: Stored data and time
- **L42139**: Build output
- **L42181**: The build report

## L42293: Technology we reuse
- **L42299**: What Laros builds
- **L42314**: Compiler and editor tools
- **L42344**: Build and server
- **L42360**: Browser runtime
- **L42378**: Data, jobs and storage
- **L42389**: Assets, content and translations
- **L42405**: Quality, testing and observability
- **L42418**: Browser features
- **L42437**: Standards
- **L42451**: Where each tool runs
- **L42473**: Hosts
- **L42479**: Rules for reused tools

## L42554: Roadmap and open questions
- **L42558**: Sections
- **L42569**: What ships when
- **L42665**: Known gaps
- **L42734**: Awaiting confirmation
- **L42754**: Open questions, in blocking order
- **L42776**: Known risks
- **L42849**: Settle while building
