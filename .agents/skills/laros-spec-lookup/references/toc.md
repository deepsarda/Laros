# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43226 lines). Use exact line numbers with `read_file`.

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
- **L9011**: Declarations
- **L9691**: Expressions
- **L10302**: Statements
- **L10669**: Patterns
- **L10880**: Errors
- **L11073**: Markup
- **L11712**: Styles
- **L11937**: Effects and contexts
- **L12379**: Modules
- **L12867**: Attributes

## L13014: API reference
- **L13022**: Sections
- **L13052**: Related topics in other tabs
- **L13064**: How to read an entry
- **L13087**: The rules every API follows
- **L13117**: One name for one concept
- **L13151**: The example app
- **L13277**: 1. Values: the built-in types and their members
- **L13879**: 2. Failures: results, errors, statuses and deadlines
- **L14151**: 3. The common modules
- **L14457**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14720**: 5. Server functions, endpoints and raw routes
- **L15356**: 6. Sign-in, providers and cookies
- **L16326**: 7. Other services: `http` and npm packages
- **L16843**: 8. Data: the database, tags and freshness
- **L16908**: 9. Live values: reads, streams and their states
- **L16994**: 10. Actions, saves and streams
- **L17671**: 11. Forms, drafts and uploads
- **L18078**: 12. Components, state and the browser
- **L18309**: 13. Pages, navigation, the head, and files
- **L18774**: 14. Markup, built-in components, bindings and styling
- **L18986**: 15. The platform: new builds, offline, workers, web push and installing
- **L19516**: 16. Observability: logs, metrics, traces and browser logs
- **L19648**: 17. Configuration, setting by setting
- **L19948**: 18. Hosts, browsers, downloads and the wire
- **L20340**: 19. Tests
- **L20516**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20967**: The names table

## L22549: The graph
- **L22566**: Sections
- **L22604**: Related topics in other tabs
- **L22619**: 1. The idea on one page
- **L22839**: 2. Words
- **L22919**: 3. Inputs and keys
- **L23072**: 4. Pages: copies and the two answers
- **L23735**: 5. Copies over time: validity and freshness
- **L23892**: 6. Where code may run: places, client files and packages
- **L24054**: 7. Reaction speed: the one measure
- **L24132**: 8. Loading ahead
- **L24226**: 9. Trips
- **L24378**: 10. Privacy: nothing of one visitor reaches another
- **L24468**: 11. Failures: where they show
- **L24604**: 12. Streams, Stop and built-in components
- **L24700**: 13. Forms, passwords and drafts
- **L24817**: 14. Offline, the service worker, push, install and workers
- **L24948**: 15. Download size, browsers and dates
- **L25068**: 16. Errors: one rule
- **L25235**: 17. Lifecycles
- **L25377**: 18. Hover, laros inspect and the build report
- **L25537**: 19. Where the graph sits in the pipeline
- **L25561**: 20. Nodes and bodies
- **L25624**: 21. Links
- **L25660**: 22. Facts
- **L25965**: 23. What links become: the mechanism table
- **L26118**: 24. Server code: the schedule
- **L26216**: 25. Building it, and keeping it current
- **L26273**: 26. The items marked later

## L26467: Compiler
- **L26473**: Sections
- **L26498**: Related topics in other tabs
- **L26510**: 1. What this tab is
- **L26543**: 2. The pipeline
- **L26599**: 3. Five details
- **L26675**: 4. Error nodes
- **L26700**: 5. The graph, as a stage
- **L26721**: 6. What the compiler reads from outside
- **L26749**: 7. Lowering and the emitters: the two output forms
- **L27791**: 8. The language server
- **L27852**: 9. Incremental builds and the 50 ms target
- **L28626**: 10. The front end
- **L29596**: 11. Type checking
- **L30388**: 12. Diagnostics
- **L30873**: 13. The fact engine
- **L31870**: 14. Keys and the route graph
- **L32784**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33838**: 16. Styles and content
- **L34728**: 17. The server runtime: how a server builds and sends a page
- **L36075**: 18. The browser runtime, and the other modules
- **L37353**: 19. The tools built on the compiler
- **L38351**: 20. The parse-back check

## L39161: Runtime
- **L39179**: Sections
- **L39196**: Related topics in other tabs
- **L39212**: Tasks, lifetimes and modules
- **L39292**: Calls and the envelope
- **L39462**: The wire format
- **L39658**: Frames
- **L39824**: The browser runtime: attaching and updating
- **L39987**: Failures and retries
- **L40207**: Writes and idempotency
- **L40392**: The outbox
- **L40440**: Jobs
- **L40538**: Identity in the runtime
- **L40663**: The service worker and the device store
- **L40789**: The server process

## L40870: Security
- **L40876**: Sections
- **L40892**: Related topics in other tabs
- **L40905**: What it protects against
- **L40960**: Trust boundaries
- **L41014**: Providers
- **L41159**: Endpoints and authority
- **L41240**: Page gates
- **L41345**: Owners
- **L41432**: Sensitive data
- **L41518**: Requests from other sites
- **L41621**: Output and the Content Security Policy
- **L41719**: Outside services and webhooks
- **L41812**: What isn't covered yet

## L41866: Deployment
- **L41872**: Sections
- **L41886**: Related topics in other tabs
- **L41899**: What outlives a build
- **L41923**: Hosts and their places
- **L41996**: Place properties
- **L42041**: The manifest
- **L42245**: The compatibility window
- **L42473**: The update flow
- **L42480**: Stored data and time
- **L42499**: Build output
- **L42541**: The build report

## L42653: Technology we reuse
- **L42659**: What Laros builds
- **L42674**: Compiler and editor tools
- **L42704**: Build and server
- **L42720**: Browser runtime
- **L42738**: Data, jobs and storage
- **L42749**: Assets, content and translations
- **L42765**: Quality, testing and observability
- **L42778**: Browser features
- **L42797**: Standards
- **L42811**: Where each tool runs
- **L42833**: Hosts
- **L42839**: Rules for reused tools

## L42914: Roadmap and open questions
- **L42918**: Sections
- **L42929**: What ships when
- **L43025**: Known gaps
- **L43094**: Awaiting confirmation
- **L43114**: Open questions, in blocking order
- **L43136**: Known risks
- **L43209**: Settle while building
