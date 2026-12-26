# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43334 lines). Use exact line numbers with `read_file`.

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
- **L9788**: Expressions
- **L10398**: Statements
- **L10766**: Patterns
- **L10978**: Errors
- **L11171**: Markup
- **L11810**: Styles
- **L12035**: Effects and contexts
- **L12477**: Modules
- **L12972**: Attributes

## L13119: API reference
- **L13127**: Sections
- **L13157**: Related topics in other tabs
- **L13169**: How to read an entry
- **L13192**: The rules every API follows
- **L13222**: One name for one concept
- **L13256**: The example app
- **L13382**: 1. Values: the built-in types and their members
- **L13984**: 2. Failures: results, errors, statuses and deadlines
- **L14256**: 3. The common modules
- **L14564**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14827**: 5. Server functions, endpoints and raw routes
- **L15463**: 6. Sign-in, providers and cookies
- **L16433**: 7. Other services: `http` and npm packages
- **L16950**: 8. Data: the database, tags and freshness
- **L17015**: 9. Live values: reads, streams and their states
- **L17101**: 10. Actions, saves and streams
- **L17778**: 11. Forms, drafts and uploads
- **L18185**: 12. Components, state and the browser
- **L18416**: 13. Pages, navigation, the head, and files
- **L18881**: 14. Markup, built-in components, bindings and styling
- **L19093**: 15. The platform: new builds, offline, workers, web push and installing
- **L19623**: 16. Observability: logs, metrics, traces and browser logs
- **L19755**: 17. Configuration, setting by setting
- **L20055**: 18. Hosts, browsers, downloads and the wire
- **L20447**: 19. Tests
- **L20623**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21074**: The names table

## L22656: The graph
- **L22673**: Sections
- **L22711**: Related topics in other tabs
- **L22726**: 1. The idea on one page
- **L22946**: 2. Words
- **L23026**: 3. Inputs and keys
- **L23179**: 4. Pages: copies and the two answers
- **L23842**: 5. Copies over time: validity and freshness
- **L23999**: 6. Where code may run: places, client files and packages
- **L24161**: 7. Reaction speed: the one measure
- **L24239**: 8. Loading ahead
- **L24333**: 9. Trips
- **L24485**: 10. Privacy: nothing of one visitor reaches another
- **L24575**: 11. Failures: where they show
- **L24711**: 12. Streams, Stop and built-in components
- **L24807**: 13. Forms, passwords and drafts
- **L24924**: 14. Offline, the service worker, push, install and workers
- **L25055**: 15. Download size, browsers and dates
- **L25175**: 16. Errors: one rule
- **L25342**: 17. Lifecycles
- **L25484**: 18. Hover, laros inspect and the build report
- **L25644**: 19. Where the graph sits in the pipeline
- **L25668**: 20. Nodes and bodies
- **L25731**: 21. Links
- **L25767**: 22. Facts
- **L26072**: 23. What links become: the mechanism table
- **L26225**: 24. Server code: the schedule
- **L26323**: 25. Building it, and keeping it current
- **L26380**: 26. The items marked later

## L26574: Compiler
- **L26580**: Sections
- **L26605**: Related topics in other tabs
- **L26617**: 1. What this tab is
- **L26650**: 2. The pipeline
- **L26706**: 3. Five details
- **L26782**: 4. Error nodes
- **L26807**: 5. The graph, as a stage
- **L26828**: 6. What the compiler reads from outside
- **L26856**: 7. Lowering and the emitters: the two output forms
- **L27898**: 8. The language server
- **L27959**: 9. Incremental builds and the 50 ms target
- **L28733**: 10. The front end
- **L29704**: 11. Type checking
- **L30496**: 12. Diagnostics
- **L30981**: 13. The fact engine
- **L31978**: 14. Keys and the route graph
- **L32892**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33946**: 16. Styles and content
- **L34836**: 17. The server runtime: how a server builds and sends a page
- **L36183**: 18. The browser runtime, and the other modules
- **L37461**: 19. The tools built on the compiler
- **L38459**: 20. The parse-back check

## L39269: Runtime
- **L39287**: Sections
- **L39304**: Related topics in other tabs
- **L39320**: Tasks, lifetimes and modules
- **L39400**: Calls and the envelope
- **L39570**: The wire format
- **L39766**: Frames
- **L39932**: The browser runtime: attaching and updating
- **L40095**: Failures and retries
- **L40315**: Writes and idempotency
- **L40500**: The outbox
- **L40548**: Jobs
- **L40646**: Identity in the runtime
- **L40771**: The service worker and the device store
- **L40897**: The server process

## L40978: Security
- **L40984**: Sections
- **L41000**: Related topics in other tabs
- **L41013**: What it protects against
- **L41068**: Trust boundaries
- **L41122**: Providers
- **L41267**: Endpoints and authority
- **L41348**: Page gates
- **L41453**: Owners
- **L41540**: Sensitive data
- **L41626**: Requests from other sites
- **L41729**: Output and the Content Security Policy
- **L41827**: Outside services and webhooks
- **L41920**: What isn't covered yet

## L41974: Deployment
- **L41980**: Sections
- **L41994**: Related topics in other tabs
- **L42007**: What outlives a build
- **L42031**: Hosts and their places
- **L42104**: Place properties
- **L42149**: The manifest
- **L42353**: The compatibility window
- **L42581**: The update flow
- **L42588**: Stored data and time
- **L42607**: Build output
- **L42649**: The build report

## L42761: Technology we reuse
- **L42767**: What Laros builds
- **L42782**: Compiler and editor tools
- **L42812**: Build and server
- **L42828**: Browser runtime
- **L42846**: Data, jobs and storage
- **L42857**: Assets, content and translations
- **L42873**: Quality, testing and observability
- **L42886**: Browser features
- **L42905**: Standards
- **L42919**: Where each tool runs
- **L42941**: Hosts
- **L42947**: Rules for reused tools

## L43022: Roadmap and open questions
- **L43026**: Sections
- **L43037**: What ships when
- **L43133**: Known gaps
- **L43202**: Awaiting confirmation
- **L43222**: Open questions, in blocking order
- **L43244**: Known risks
- **L43317**: Settle while building
