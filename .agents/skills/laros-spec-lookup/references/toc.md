# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43843 lines). Use exact line numbers with `read_file`.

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
- **L1574**: Pages
- **L2660**: Data
- **L5528**: Delivery
- **L6038**: More features
- **L6631**: Shipping

## L7187: Language specification
- **L7195**: Sections
- **L7213**: Related topics in other tabs
- **L7228**: How to read this specification
- **L7324**: Lexical structure
- **L7996**: Types
- **L9155**: Declarations
- **L9899**: Expressions
- **L10542**: Statements
- **L10911**: Patterns
- **L11133**: Errors
- **L11327**: Markup
- **L12006**: Styles
- **L12231**: Effects and contexts
- **L12677**: Modules
- **L13145**: Attributes

## L13292: API reference
- **L13300**: Sections
- **L13330**: Related topics in other tabs
- **L13342**: How to read an entry
- **L13365**: The rules every API follows
- **L13395**: One name for one concept
- **L13429**: The example app
- **L13555**: 1. Values: the built-in types and their members
- **L14178**: 2. Failures: results, errors, statuses and deadlines
- **L14451**: 3. The common modules
- **L14761**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L15032**: 5. Server functions, endpoints and raw routes
- **L15672**: 6. Sign-in, providers and cookies
- **L16642**: 7. Other services: `http` and npm packages
- **L17199**: 8. Data: the database, tags and freshness
- **L17265**: 9. Live values: reads, streams and their states
- **L17351**: 10. Actions, saves and streams
- **L18059**: 11. Forms, drafts and uploads
- **L18467**: 12. Components, state and the browser
- **L18697**: 13. Pages, navigation, the head, and files
- **L19173**: 14. Markup, built-in components, bindings and styling
- **L19387**: 15. The platform: new builds, offline, workers, web push and installing
- **L19927**: 16. Observability: logs, metrics, traces and browser logs
- **L20059**: 17. Configuration, setting by setting
- **L20377**: 18. Hosts, browsers, downloads and the wire
- **L20769**: 19. Tests
- **L20958**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21423**: The names table

## L23030: The graph
- **L23047**: Sections
- **L23085**: Related topics in other tabs
- **L23100**: 1. The idea on one page
- **L23320**: 2. Words
- **L23400**: 3. Inputs and keys
- **L23552**: 4. Pages: copies and the two answers
- **L24209**: 5. Copies over time: validity and freshness
- **L24366**: 6. Where code may run: places, client files and packages
- **L24529**: 7. Reaction speed: the one measure
- **L24607**: 8. Loading ahead
- **L24701**: 9. Trips
- **L24853**: 10. Privacy: nothing of one visitor reaches another
- **L24943**: 11. Failures: where they show
- **L25079**: 12. Streams, Stop and built-in components
- **L25175**: 13. Forms, passwords and drafts
- **L25293**: 14. Offline, the service worker, push, install and workers
- **L25424**: 15. Download size, browsers and dates
- **L25544**: 16. Errors: one rule
- **L25701**: 17. Lifecycles
- **L25843**: 18. Hover, laros inspect and the build report
- **L26003**: 19. Where the graph sits in the pipeline
- **L26027**: 20. Nodes and bodies
- **L26090**: 21. Links
- **L26126**: 22. Facts
- **L26432**: 23. What links become: the mechanism table
- **L26585**: 24. Server code: the schedule
- **L26683**: 25. Building it, and keeping it current
- **L26739**: 26. The items marked later

## L26933: Compiler
- **L26939**: Sections
- **L26964**: Related topics in other tabs
- **L26976**: 1. What this tab is
- **L27009**: 2. The pipeline
- **L27065**: 3. Five details
- **L27142**: 4. Error nodes
- **L27167**: 5. The graph, as a stage
- **L27188**: 6. What the compiler reads from outside
- **L27218**: 7. Lowering and the emitters: the two output forms
- **L28293**: 8. The language server
- **L28354**: 9. Incremental builds and the 50 ms target
- **L29127**: 10. The front end
- **L30109**: 11. Type checking
- **L30896**: 12. Diagnostics
- **L31398**: 13. The fact engine
- **L32483**: 14. Keys and the route graph
- **L33429**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L34484**: 16. Styles and content
- **L35374**: 17. The server runtime: how a server builds and sends a page
- **L36722**: 18. The browser runtime, and the other modules
- **L38003**: 19. The tools built on the compiler
- **L39013**: 20. The parse-back check

## L39780: Runtime
- **L39798**: Sections
- **L39815**: Related topics in other tabs
- **L39831**: Tasks, lifetimes and modules
- **L39911**: Calls and the envelope
- **L40081**: The wire format
- **L40277**: Frames
- **L40443**: The browser runtime: attaching and updating
- **L40606**: Failures and retries
- **L40826**: Writes and idempotency
- **L41011**: The outbox
- **L41059**: Jobs
- **L41157**: Identity in the runtime
- **L41282**: The service worker and the device store
- **L41408**: The server process

## L41489: Security
- **L41495**: Sections
- **L41511**: Related topics in other tabs
- **L41524**: What it protects against
- **L41579**: Trust boundaries
- **L41633**: Providers
- **L41778**: Endpoints and authority
- **L41859**: Page gates
- **L41964**: Owners
- **L42051**: Sensitive data
- **L42137**: Requests from other sites
- **L42240**: Output and the Content Security Policy
- **L42338**: Outside services and webhooks
- **L42431**: What isn't covered yet

## L42485: Deployment
- **L42491**: Sections
- **L42505**: Related topics in other tabs
- **L42518**: What outlives a build
- **L42542**: Hosts and their places
- **L42615**: Place properties
- **L42660**: The manifest
- **L42864**: The compatibility window
- **L43092**: The update flow
- **L43099**: Stored data and time
- **L43118**: Build output
- **L43160**: The build report

## L43272: Technology we reuse
- **L43278**: What Laros builds
- **L43293**: Compiler and editor tools
- **L43322**: Build and server
- **L43338**: Browser runtime
- **L43356**: Data, jobs and storage
- **L43367**: Assets, content and translations
- **L43383**: Quality, testing and observability
- **L43396**: Browser features
- **L43415**: Standards
- **L43429**: Where each tool runs
- **L43451**: Hosts
- **L43457**: Rules for reused tools

## L43531: Roadmap and open questions
- **L43535**: Sections
- **L43546**: What ships when
- **L43642**: Known gaps
- **L43711**: Awaiting confirmation
- **L43731**: Open questions, in blocking order
- **L43753**: Known risks
- **L43826**: Settle while building
