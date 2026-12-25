# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43211 lines). Use exact line numbers with `read_file`.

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
- **L7870**: Types
- **L8999**: Declarations
- **L9678**: Expressions
- **L10289**: Statements
- **L10656**: Patterns
- **L10867**: Errors
- **L11060**: Markup
- **L11699**: Styles
- **L11924**: Effects and contexts
- **L12366**: Modules
- **L12854**: Attributes

## L13001: API reference
- **L13009**: Sections
- **L13039**: Related topics in other tabs
- **L13051**: How to read an entry
- **L13074**: The rules every API follows
- **L13104**: One name for one concept
- **L13138**: The example app
- **L13264**: 1. Values: the built-in types and their members
- **L13866**: 2. Failures: results, errors, statuses and deadlines
- **L14138**: 3. The common modules
- **L14444**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14707**: 5. Server functions, endpoints and raw routes
- **L15343**: 6. Sign-in, providers and cookies
- **L16313**: 7. Other services: `http` and npm packages
- **L16830**: 8. Data: the database, tags and freshness
- **L16895**: 9. Live values: reads, streams and their states
- **L16981**: 10. Actions, saves and streams
- **L17658**: 11. Forms, drafts and uploads
- **L18065**: 12. Components, state and the browser
- **L18296**: 13. Pages, navigation, the head, and files
- **L18761**: 14. Markup, built-in components, bindings and styling
- **L18973**: 15. The platform: new builds, offline, workers, web push and installing
- **L19503**: 16. Observability: logs, metrics, traces and browser logs
- **L19635**: 17. Configuration, setting by setting
- **L19935**: 18. Hosts, browsers, downloads and the wire
- **L20327**: 19. Tests
- **L20503**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20953**: The names table

## L22535: The graph
- **L22552**: Sections
- **L22590**: Related topics in other tabs
- **L22605**: 1. The idea on one page
- **L22825**: 2. Words
- **L22905**: 3. Inputs and keys
- **L23058**: 4. Pages: copies and the two answers
- **L23721**: 5. Copies over time: validity and freshness
- **L23878**: 6. Where code may run: places, client files and packages
- **L24040**: 7. Reaction speed: the one measure
- **L24118**: 8. Loading ahead
- **L24212**: 9. Trips
- **L24364**: 10. Privacy: nothing of one visitor reaches another
- **L24454**: 11. Failures: where they show
- **L24590**: 12. Streams, Stop and built-in components
- **L24686**: 13. Forms, passwords and drafts
- **L24803**: 14. Offline, the service worker, push, install and workers
- **L24934**: 15. Download size, browsers and dates
- **L25054**: 16. Errors: one rule
- **L25221**: 17. Lifecycles
- **L25363**: 18. Hover, laros inspect and the build report
- **L25523**: 19. Where the graph sits in the pipeline
- **L25547**: 20. Nodes and bodies
- **L25610**: 21. Links
- **L25646**: 22. Facts
- **L25951**: 23. What links become: the mechanism table
- **L26104**: 24. Server code: the schedule
- **L26202**: 25. Building it, and keeping it current
- **L26259**: 26. The items marked later

## L26453: Compiler
- **L26459**: Sections
- **L26484**: Related topics in other tabs
- **L26496**: 1. What this tab is
- **L26529**: 2. The pipeline
- **L26585**: 3. Five details
- **L26661**: 4. Error nodes
- **L26686**: 5. The graph, as a stage
- **L26707**: 6. What the compiler reads from outside
- **L26735**: 7. Lowering and the emitters: the two output forms
- **L27777**: 8. The language server
- **L27838**: 9. Incremental builds and the 50 ms target
- **L28612**: 10. The front end
- **L29582**: 11. Type checking
- **L30374**: 12. Diagnostics
- **L30858**: 13. The fact engine
- **L31855**: 14. Keys and the route graph
- **L32769**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33823**: 16. Styles and content
- **L34713**: 17. The server runtime: how a server builds and sends a page
- **L36060**: 18. The browser runtime, and the other modules
- **L37338**: 19. The tools built on the compiler
- **L38336**: 20. The parse-back check

## L39146: Runtime
- **L39164**: Sections
- **L39181**: Related topics in other tabs
- **L39197**: Tasks, lifetimes and modules
- **L39277**: Calls and the envelope
- **L39447**: The wire format
- **L39643**: Frames
- **L39809**: The browser runtime: attaching and updating
- **L39972**: Failures and retries
- **L40192**: Writes and idempotency
- **L40377**: The outbox
- **L40425**: Jobs
- **L40523**: Identity in the runtime
- **L40648**: The service worker and the device store
- **L40774**: The server process

## L40855: Security
- **L40861**: Sections
- **L40877**: Related topics in other tabs
- **L40890**: What it protects against
- **L40945**: Trust boundaries
- **L40999**: Providers
- **L41144**: Endpoints and authority
- **L41225**: Page gates
- **L41330**: Owners
- **L41417**: Sensitive data
- **L41503**: Requests from other sites
- **L41606**: Output and the Content Security Policy
- **L41704**: Outside services and webhooks
- **L41797**: What isn't covered yet

## L41851: Deployment
- **L41857**: Sections
- **L41871**: Related topics in other tabs
- **L41884**: What outlives a build
- **L41908**: Hosts and their places
- **L41981**: Place properties
- **L42026**: The manifest
- **L42230**: The compatibility window
- **L42458**: The update flow
- **L42465**: Stored data and time
- **L42484**: Build output
- **L42526**: The build report

## L42638: Technology we reuse
- **L42644**: What Laros builds
- **L42659**: Compiler and editor tools
- **L42689**: Build and server
- **L42705**: Browser runtime
- **L42723**: Data, jobs and storage
- **L42734**: Assets, content and translations
- **L42750**: Quality, testing and observability
- **L42763**: Browser features
- **L42782**: Standards
- **L42796**: Where each tool runs
- **L42818**: Hosts
- **L42824**: Rules for reused tools

## L42899: Roadmap and open questions
- **L42903**: Sections
- **L42914**: What ships when
- **L43010**: Known gaps
- **L43079**: Awaiting confirmation
- **L43099**: Open questions, in blocking order
- **L43121**: Known risks
- **L43194**: Settle while building
