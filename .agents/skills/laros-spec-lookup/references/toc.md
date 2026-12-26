# Laros Design Document — Indexed Table of Contents

Generated from `docs/design.md` (43291 lines). Use exact line numbers with `read_file`.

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
- **L7905**: Types
- **L9036**: Declarations
- **L9748**: Expressions
- **L10358**: Statements
- **L10723**: Patterns
- **L10935**: Errors
- **L11128**: Markup
- **L11767**: Styles
- **L11992**: Effects and contexts
- **L12434**: Modules
- **L12929**: Attributes

## L13076: API reference
- **L13084**: Sections
- **L13114**: Related topics in other tabs
- **L13126**: How to read an entry
- **L13149**: The rules every API follows
- **L13179**: One name for one concept
- **L13213**: The example app
- **L13339**: 1. Values: the built-in types and their members
- **L13941**: 2. Failures: results, errors, statuses and deadlines
- **L14213**: 3. The common modules
- **L14521**: 4. Sensitive data: `Pii`, `Password` and masked keys
- **L14784**: 5. Server functions, endpoints and raw routes
- **L15420**: 6. Sign-in, providers and cookies
- **L16390**: 7. Other services: `http` and npm packages
- **L16907**: 8. Data: the database, tags and freshness
- **L16972**: 9. Live values: reads, streams and their states
- **L17058**: 10. Actions, saves and streams
- **L17735**: 11. Forms, drafts and uploads
- **L18142**: 12. Components, state and the browser
- **L18373**: 13. Pages, navigation, the head, and files
- **L18838**: 14. Markup, built-in components, bindings and styling
- **L19050**: 15. The platform: new builds, offline, workers, web push and installing
- **L19580**: 16. Observability: logs, metrics, traces and browser logs
- **L19712**: 17. Configuration, setting by setting
- **L20012**: 18. Hosts, browsers, downloads and the wire
- **L20404**: 19. Tests
- **L20580**: 20. Tooling: the `laros` command, diagnostics and translations
- **L21031**: The names table

## L22613: The graph
- **L22630**: Sections
- **L22668**: Related topics in other tabs
- **L22683**: 1. The idea on one page
- **L22903**: 2. Words
- **L22983**: 3. Inputs and keys
- **L23136**: 4. Pages: copies and the two answers
- **L23799**: 5. Copies over time: validity and freshness
- **L23956**: 6. Where code may run: places, client files and packages
- **L24118**: 7. Reaction speed: the one measure
- **L24196**: 8. Loading ahead
- **L24290**: 9. Trips
- **L24442**: 10. Privacy: nothing of one visitor reaches another
- **L24532**: 11. Failures: where they show
- **L24668**: 12. Streams, Stop and built-in components
- **L24764**: 13. Forms, passwords and drafts
- **L24881**: 14. Offline, the service worker, push, install and workers
- **L25012**: 15. Download size, browsers and dates
- **L25132**: 16. Errors: one rule
- **L25299**: 17. Lifecycles
- **L25441**: 18. Hover, laros inspect and the build report
- **L25601**: 19. Where the graph sits in the pipeline
- **L25625**: 20. Nodes and bodies
- **L25688**: 21. Links
- **L25724**: 22. Facts
- **L26029**: 23. What links become: the mechanism table
- **L26182**: 24. Server code: the schedule
- **L26280**: 25. Building it, and keeping it current
- **L26337**: 26. The items marked later

## L26531: Compiler
- **L26537**: Sections
- **L26562**: Related topics in other tabs
- **L26574**: 1. What this tab is
- **L26607**: 2. The pipeline
- **L26663**: 3. Five details
- **L26739**: 4. Error nodes
- **L26764**: 5. The graph, as a stage
- **L26785**: 6. What the compiler reads from outside
- **L26813**: 7. Lowering and the emitters: the two output forms
- **L27855**: 8. The language server
- **L27916**: 9. Incremental builds and the 50 ms target
- **L28690**: 10. The front end
- **L29661**: 11. Type checking
- **L30453**: 12. Diagnostics
- **L30938**: 13. The fact engine
- **L31935**: 14. Keys and the route graph
- **L32849**: 15. The page plan, the schedule, and markers and ids in the HTML
- **L33903**: 16. Styles and content
- **L34793**: 17. The server runtime: how a server builds and sends a page
- **L36140**: 18. The browser runtime, and the other modules
- **L37418**: 19. The tools built on the compiler
- **L38416**: 20. The parse-back check

## L39226: Runtime
- **L39244**: Sections
- **L39261**: Related topics in other tabs
- **L39277**: Tasks, lifetimes and modules
- **L39357**: Calls and the envelope
- **L39527**: The wire format
- **L39723**: Frames
- **L39889**: The browser runtime: attaching and updating
- **L40052**: Failures and retries
- **L40272**: Writes and idempotency
- **L40457**: The outbox
- **L40505**: Jobs
- **L40603**: Identity in the runtime
- **L40728**: The service worker and the device store
- **L40854**: The server process

## L40935: Security
- **L40941**: Sections
- **L40957**: Related topics in other tabs
- **L40970**: What it protects against
- **L41025**: Trust boundaries
- **L41079**: Providers
- **L41224**: Endpoints and authority
- **L41305**: Page gates
- **L41410**: Owners
- **L41497**: Sensitive data
- **L41583**: Requests from other sites
- **L41686**: Output and the Content Security Policy
- **L41784**: Outside services and webhooks
- **L41877**: What isn't covered yet

## L41931: Deployment
- **L41937**: Sections
- **L41951**: Related topics in other tabs
- **L41964**: What outlives a build
- **L41988**: Hosts and their places
- **L42061**: Place properties
- **L42106**: The manifest
- **L42310**: The compatibility window
- **L42538**: The update flow
- **L42545**: Stored data and time
- **L42564**: Build output
- **L42606**: The build report

## L42718: Technology we reuse
- **L42724**: What Laros builds
- **L42739**: Compiler and editor tools
- **L42769**: Build and server
- **L42785**: Browser runtime
- **L42803**: Data, jobs and storage
- **L42814**: Assets, content and translations
- **L42830**: Quality, testing and observability
- **L42843**: Browser features
- **L42862**: Standards
- **L42876**: Where each tool runs
- **L42898**: Hosts
- **L42904**: Rules for reused tools

## L42979: Roadmap and open questions
- **L42983**: Sections
- **L42994**: What ships when
- **L43090**: Known gaps
- **L43159**: Awaiting confirmation
- **L43179**: Open questions, in blocking order
- **L43201**: Known risks
- **L43274**: Settle while building
