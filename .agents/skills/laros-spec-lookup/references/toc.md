# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43243 lines). Use exact line numbers with `read_file`.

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
- **L9012**: Declarations
- **L9705**: Expressions
- **L10316**: Statements
- **L10678**: Patterns
- **L10890**: Errors
- **L11083**: Markup
- **L11722**: Styles
- **L11947**: Effects and contexts
- **L12389**: Modules
- **L12884**: Attributes

## L13031: API reference
- **L13039**: Sections
- **L13069**: Related topics in other tabs
- **L13081**: How to read an entry
- **L13104**: The rules every API follows
- **L13134**: One name for one concept
- **L13168**: The example app
- **L13294**: 1. Values: the built-in types and their members
- **L13896**: 2. Failures: results, errors, statuses and deadlines
- **L14168**: 3. The common modules
- **L14474**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14737**: 5. Server functions, endpoints and raw routes
- **L15373**: 6. Sign-in, providers and cookies
- **L16343**: 7. Other services: `http` and npm packages
- **L16860**: 8. Data: the database, tags and freshness
- **L16925**: 9. Live values: reads, streams and their states
- **L17011**: 10. Actions, saves and streams
- **L17688**: 11. Forms, drafts and uploads
- **L18095**: 12. Components, state and the browser
- **L18326**: 13. Pages, navigation, the head, and files
- **L18791**: 14. Markup, built-in components, bindings and styling
- **L19003**: 15. The platform: new builds, offline, workers, web push and installing
- **L19533**: 16. Observability: logs, metrics, traces and browser logs
- **L19665**: 17. Configuration, setting by setting
- **L19965**: 18. Hosts, browsers, downloads and the wire
- **L20357**: 19. Tests
- **L20533**: 20. Tooling: the `laros` command, diagnostics and translations
- **L20984**: The names table

## L22566: The graph
- **L22583**: Sections
- **L22621**: Related topics in other tabs
- **L22636**: 1. The idea on one page
- **L22856**: 2. Words
- **L22936**: 3. Inputs and keys
- **L23089**: 4. Pages: copies and the two answers
- **L23752**: 5. Copies over time: validity and freshness
- **L23909**: 6. Where code may run: places, client files and packages
- **L24071**: 7. Reaction speed: the one measure
- **L24149**: 8. Loading ahead
- **L24243**: 9. Trips
- **L24395**: 10. Privacy: nothing of one visitor reaches another
- **L24485**: 11. Failures: where they show
- **L24621**: 12. Streams, Stop and built-in components
- **L24717**: 13. Forms, passwords and drafts
- **L24834**: 14. Offline, the service worker, push, install and workers
- **L24965**: 15. Download size, browsers and dates
- **L25085**: 16. Errors: one rule
- **L25252**: 17. Lifecycles
- **L25394**: 18. Hover, laros inspect and the build report
- **L25554**: 19. Where the graph sits in the pipeline
- **L25578**: 20. Nodes and bodies
- **L25641**: 21. Links
- **L25677**: 22. Facts
- **L25982**: 23. What links become: the mechanism table
- **L26135**: 24. Server code: the schedule
- **L26233**: 25. Building it, and keeping it current
- **L26290**: 26. The items marked later

## L26484: Compiler
- **L26490**: Sections
- **L26515**: Related topics in other tabs
- **L26527**: 1. What this tab is
- **L26560**: 2. The pipeline
- **L26616**: 3. Five details
- **L26692**: 4. Error nodes
- **L26717**: 5. The graph, as a stage
- **L26738**: 6. What the compiler reads from outside
- **L26766**: 7. Lowering and the emitters: the two output forms
- **L27808**: 8. The language server
- **L27869**: 9. Incremental builds and the 50 ms target
- **L28643**: 10. The front end
- **L29613**: 11. Type checking
- **L30405**: 12. Diagnostics
- **L30890**: 13. The fact engine
- **L31887**: 14. Keys and the route graph
- **L32801**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33855**: 16. Styles and content
- **L34745**: 17. The server runtime: how a server builds and sends a page
- **L36092**: 18. The browser runtime, and the other modules
- **L37370**: 19. The tools built on the compiler
- **L38368**: 20. The parse-back check

## L39178: Runtime
- **L39196**: Sections
- **L39213**: Related topics in other tabs
- **L39229**: Tasks, lifetimes and modules
- **L39309**: Calls and the envelope
- **L39479**: The wire format
- **L39675**: Frames
- **L39841**: The browser runtime: attaching and updating
- **L40004**: Failures and retries
- **L40224**: Writes and idempotency
- **L40409**: The outbox
- **L40457**: Jobs
- **L40555**: Identity in the runtime
- **L40680**: The service worker and the device store
- **L40806**: The server process

## L40887: Security
- **L40893**: Sections
- **L40909**: Related topics in other tabs
- **L40922**: What it protects against
- **L40977**: Trust boundaries
- **L41031**: Providers
- **L41176**: Endpoints and authority
- **L41257**: Page gates
- **L41362**: Owners
- **L41449**: Sensitive data
- **L41535**: Requests from other sites
- **L41638**: Output and the Content Security Policy
- **L41736**: Outside services and webhooks
- **L41829**: What isn't covered yet

## L41883: Deployment
- **L41889**: Sections
- **L41903**: Related topics in other tabs
- **L41916**: What outlives a build
- **L41940**: Hosts and their places
- **L42013**: Place properties
- **L42058**: The manifest
- **L42262**: The compatibility window
- **L42490**: The update flow
- **L42497**: Stored data and time
- **L42516**: Build output
- **L42558**: The build report

## L42670: Technology we reuse
- **L42676**: What Laros builds
- **L42691**: Compiler and editor tools
- **L42721**: Build and server
- **L42737**: Browser runtime
- **L42755**: Data, jobs and storage
- **L42766**: Assets, content and translations
- **L42782**: Quality, testing and observability
- **L42795**: Browser features
- **L42814**: Standards
- **L42828**: Where each tool runs
- **L42850**: Hosts
- **L42856**: Rules for reused tools

## L42931: Roadmap and open questions
- **L42935**: Sections
- **L42946**: What ships when
- **L43042**: Known gaps
- **L43111**: Awaiting confirmation
- **L43131**: Open questions, in blocking order
- **L43153**: Known risks
- **L43226**: Settle while building
