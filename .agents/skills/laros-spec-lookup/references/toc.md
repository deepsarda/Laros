# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43324 lines). Use exact line numbers with `read_file`.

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
- **L7269**: Lexical structure
- **L7936**: Types
- **L9067**: Declarations
- **L9781**: Expressions
- **L10391**: Statements
- **L10756**: Patterns
- **L10968**: Errors
- **L11161**: Markup
- **L11800**: Styles
- **L12025**: Effects and contexts
- **L12467**: Modules
- **L12962**: Attributes

## L13109: API reference
- **L13117**: Sections
- **L13147**: Related topics in other tabs
- **L13159**: How to read an entry
- **L13182**: The rules every API follows
- **L13212**: One name for one concept
- **L13246**: The example app
- **L13372**: 1. Values: the built-in types and their members
- **L13974**: 2. Failures: results, errors, statuses and deadlines
- **L14246**: 3. The common modules
- **L14554**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14817**: 5. Server functions, endpoints and raw routes
- **L15453**: 6. Sign-in, providers and cookies
- **L16423**: 7. Other services: `http` and npm packages
- **L16940**: 8. Data: the database, tags and freshness
- **L17005**: 9. Live values: reads, streams and their states
- **L17091**: 10. Actions, saves and streams
- **L17768**: 11. Forms, drafts and uploads
- **L18175**: 12. Components, state and the browser
- **L18406**: 13. Pages, navigation, the head, and files
- **L18871**: 14. Markup, built-in components, bindings and styling
- **L19083**: 15. The platform: new builds, offline, workers, web push and installing
- **L19613**: 16. Observability: logs, metrics, traces and browser logs
- **L19745**: 17. Configuration, setting by setting
- **L20045**: 18. Hosts, browsers, downloads and the wire
- **L20437**: 19. Tests
- **L20613**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21064**: The names table

## L22646: The graph
- **L22663**: Sections
- **L22701**: Related topics in other tabs
- **L22716**: 1. The idea on one page
- **L22936**: 2. Words
- **L23016**: 3. Inputs and keys
- **L23169**: 4. Pages: copies and the two answers
- **L23832**: 5. Copies over time: validity and freshness
- **L23989**: 6. Where code may run: places, client files and packages
- **L24151**: 7. Reaction speed: the one measure
- **L24229**: 8. Loading ahead
- **L24323**: 9. Trips
- **L24475**: 10. Privacy: nothing of one visitor reaches another
- **L24565**: 11. Failures: where they show
- **L24701**: 12. Streams, Stop and built-in components
- **L24797**: 13. Forms, passwords and drafts
- **L24914**: 14. Offline, the service worker, push, install and workers
- **L25045**: 15. Download size, browsers and dates
- **L25165**: 16. Errors: one rule
- **L25332**: 17. Lifecycles
- **L25474**: 18. Hover, laros inspect and the build report
- **L25634**: 19. Where the graph sits in the pipeline
- **L25658**: 20. Nodes and bodies
- **L25721**: 21. Links
- **L25757**: 22. Facts
- **L26062**: 23. What links become: the mechanism table
- **L26215**: 24. Server code: the schedule
- **L26313**: 25. Building it, and keeping it current
- **L26370**: 26. The items marked later

## L26564: Compiler
- **L26570**: Sections
- **L26595**: Related topics in other tabs
- **L26607**: 1. What this tab is
- **L26640**: 2. The pipeline
- **L26696**: 3. Five details
- **L26772**: 4. Error nodes
- **L26797**: 5. The graph, as a stage
- **L26818**: 6. What the compiler reads from outside
- **L26846**: 7. Lowering and the emitters: the two output forms
- **L27888**: 8. The language server
- **L27949**: 9. Incremental builds and the 50 ms target
- **L28723**: 10. The front end
- **L29694**: 11. Type checking
- **L30486**: 12. Diagnostics
- **L30971**: 13. The fact engine
- **L31968**: 14. Keys and the route graph
- **L32882**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33936**: 16. Styles and content
- **L34826**: 17. The server runtime: how a server builds and sends a page
- **L36173**: 18. The browser runtime, and the other modules
- **L37451**: 19. The tools built on the compiler
- **L38449**: 20. The parse-back check

## L39259: Runtime
- **L39277**: Sections
- **L39294**: Related topics in other tabs
- **L39310**: Tasks, lifetimes and modules
- **L39390**: Calls and the envelope
- **L39560**: The wire format
- **L39756**: Frames
- **L39922**: The browser runtime: attaching and updating
- **L40085**: Failures and retries
- **L40305**: Writes and idempotency
- **L40490**: The outbox
- **L40538**: Jobs
- **L40636**: Identity in the runtime
- **L40761**: The service worker and the device store
- **L40887**: The server process

## L40968: Security
- **L40974**: Sections
- **L40990**: Related topics in other tabs
- **L41003**: What it protects against
- **L41058**: Trust boundaries
- **L41112**: Providers
- **L41257**: Endpoints and authority
- **L41338**: Page gates
- **L41443**: Owners
- **L41530**: Sensitive data
- **L41616**: Requests from other sites
- **L41719**: Output and the Content Security Policy
- **L41817**: Outside services and webhooks
- **L41910**: What isn't covered yet

## L41964: Deployment
- **L41970**: Sections
- **L41984**: Related topics in other tabs
- **L41997**: What outlives a build
- **L42021**: Hosts and their places
- **L42094**: Place properties
- **L42139**: The manifest
- **L42343**: The compatibility window
- **L42571**: The update flow
- **L42578**: Stored data and time
- **L42597**: Build output
- **L42639**: The build report

## L42751: Technology we reuse
- **L42757**: What Laros builds
- **L42772**: Compiler and editor tools
- **L42802**: Build and server
- **L42818**: Browser runtime
- **L42836**: Data, jobs and storage
- **L42847**: Assets, content and translations
- **L42863**: Quality, testing and observability
- **L42876**: Browser features
- **L42895**: Standards
- **L42909**: Where each tool runs
- **L42931**: Hosts
- **L42937**: Rules for reused tools

## L43012: Roadmap and open questions
- **L43016**: Sections
- **L43027**: What ships when
- **L43123**: Known gaps
- **L43192**: Awaiting confirmation
- **L43212**: Open questions, in blocking order
- **L43234**: Known risks
- **L43307**: Settle while building
