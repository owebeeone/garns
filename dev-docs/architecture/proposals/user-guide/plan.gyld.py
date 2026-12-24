"""GARNS user guide • outline, delivery plan and implementation record.

Start with 1–2. Choose the general stream (3–5) or the database stream
(6–9). Both lead to 10. Brief and ReadingPaths define the original proposal.
Implementation records the subsequent owner instruction and the tested scope.
"""
from gyld import Component, model, use


class Brief(Component):
    """GARNS is a general-purpose, typed configuration system."""
    request = 'The owner wants a fresh guide, with an outline for review before drafting. The owner places general configuration first, keeps databases as the primary specialization and asks for two streams covering application startup, machine fleets, shared network configuration and databases. The worked scenarios and sequence are proposals.'
    premise = 'Describe settings once, combine them using reusable modules and validate the result before a consumer uses it. Libraries can use templates, including variadic templates, to define domain-specific options. Small configurations need only a few features.'
    audience = 'Start with someone who wants to set one application option. Give operators, schema authors and tool builders independent routes. Include structured examples for scripts and language models.'
    goal = 'Readers can identify the setting, its type, the rule that checks it and the tool that consumes the result. They can distinguish an invalid configuration from a failure in a consumer.'
    home = 'Propose a single Start here link in the GARNS member README leading to docs/guide/README.md. Keep each lesson beside its runnable files or link directly to the corresponding stage under examples/guide/. Use member-relative links so the guide travels with the compiler.'
    boundary = 'The initial commission covered the plan and its index link only. The proposed guide covered reader documentation, synthetic examples and their checks. Preserve historical drafts, Gyld decisions, evidence pins and test fixtures. Compiler changes, new commands, publishing infrastructure and backend implementation need separate scope.'


class ReadingPaths(Component):
    """Two streams, four examples, one shared introduction."""
    start = 'Chapters 1–2. Configure a client in one small file. Show a successful check and a repair before introducing terminology. No database, server fleet or native build is required for this start.'
    general = 'Stream A, chapters 3–5. Application behaviour answers how a client behaves. Machine configuration shows which roles exist and how they connect. Networking shows how several devices can share one profile. Use small independent files. Show exactly where an external consumer takes over.'
    database = 'Stream B, chapters 6–9. Give database configuration the deepest treatment. Begin with a complete schema. Work through relationships, shared ownership and a library of database options. No knowledge of server deployment is required.'
    common = 'Chapter 10 and the reference are shared. Cross-link the native setup and graph inspection recipe at first use. Offer direct links to all four examples from the landing page.'
    scale = 'Use only the features a task needs. One setting illustrates validation. A fleet illustrates composition. Wi-Fi profiles illustrate shared and per-device settings. Database options illustrate extensibility. Introduce each idea where it solves a problem.'


class Evidence(Component):
    """Current observations that shape the proposed lessons."""
    basis = 'GARNS member 38171d24768d2e276778b137a69363b2a0325664. Recheck behavior against the revision used for the guide. Consult the grammar, implementation and tests for detail, and distinguish observed behavior from intended language rules.'
    navigation = 'The workspace draft tutorial in docs/language/specification/generated/tutorial.md includes historical and proposed syntax. Five links in the member README point to files now under dev-docs/history/2026-11-03-pre-gyld. Readers can follow an obsolete path. Replace those entry links with current guidance or explicitly marked historical references during guide integration.'
    probe = 'With the native wheel installed, parse accepted module Tuple[...Xs] {} module Test { public alias A = Tuple[Integer, Text] }. Python check reported E_UNSUPPORTED_REFERENCE_CONTEXT and E_ARITY. The native graph API resolve_sources completed Test.A for that same source. A separate First[Text, Integer].Result example resolved to Text.'
    impact = 'Installing the native parser alone does not give check the semantics of the native graph API. Use a visible feature table and test both routes. The difference blocks a single check-only variadic tutorial but does not block the guide. Any change to the checker is a separate decision.'


class SetupFinding(Component):
    """Check the install route before publishing it."""
    observed = 'On macOS with clean Python 3.13, requirements.txt alone left check unable to import yidl_dataclass. Installing requirements-module-model.txt from a locally cached copy of the pinned dependencies enabled the same command without the native wheel.'
    impact = 'The existing minimal setup blocks the first semantic check in this environment. The tested alternative makes writing the lesson feasible. Before publication confirm dependency access from a fresh checkout and document the working setup for each platform. Packaging changes remain separate.'
    control = 'A Client module with an Integer parameter Retries, a public RetryLimit alias and a Production instance set to 3 passed check --require-complete without native support. Misspelling Retries as Retris produced E_NAME. Passing the string "3" produced E_CONSTANT_OPERAND_TYPE. These probes establish the proposed starting point only.'


class Start(Component):
    """1 · Check your first configuration"""
    lesson = 'Explain the job of a configuration system in one sentence. Show where to run the commands, how to prepare a clean environment and how to confirm the checker is available.'
    example = 'Set the retry limit for an application client to three. Check the file. Misspell the setting, locate the error and repair it.'
    finish = 'The reader gets a clean check, can recognize a name error and knows which line to edit.'


class Settings(Component):
    """2 · Define a setting once and reuse it"""
    lesson = 'Explain values, types, parameters, modules, public names, aliases and creation through the file the reader just ran. Separate syntax acceptance, semantic checks and completeness.'
    example = 'Choose different retry counts for local development and production. Pass text instead of an integer, then correct the value.'
    finish = 'The reader can change one configuration without editing the shared definition and explain what the checker guarantees.'


class Application(Component):
    """3 · A · Configure application behaviour"""
    lesson = 'Treat retries, timeouts and logging choices as startup parameters for the same service. Introduce defaults and overrides. Use a simple type or explicit validation rule for each constraint that the example claims to enforce.'
    example = 'Run the same client with a short timeout in development and a longer one in production. Compare the selected settings. Keep the machines and storage unchanged.'
    finish = 'The reader can trace a value from its default or override to the consumer. The application must implement the retry behaviour.'


class Fleet(Component):
    """4 · A · Compose a fleet and select settings for each machine"""
    lesson = 'Use machine profiles, role definitions, file imports and qualified names. Draw a load balancer connected to two front ends and a separate class of worker machines. Link to the inspection recipe in chapter 10.'
    example = 'Change a front-end profile, then inspect the upstreams selected for the balancer and the local settings selected for a worker. Break a reference and repair it.'
    finish = 'The reader can trace each role to its settings. Clearly separate configuration selection from the external work of delivery, scheduling and rollout.'


class Networking(Component):
    """5 · A · Share a Wi-Fi profile across access points"""
    lesson = 'Give the network a name once. Pass the same selected profile to two access points, each with its own location. Compare sharing a profile with copying its initial values. Show a guest profile as a control.'
    example = 'Connect the lobby and study to Staff and the cafe to Guest. Rename the staff network from Library to Campus in one place. Predict which resolved names will change. Then change one location and check that the other locations stay fixed.'
    finish = 'The reader can explain why two devices pick up the shared edit and the third does not. Compare the resolved values in a before-and-after table. Use synthetic data only. Router-specific rendering and delivery are outside the example.'


class NetworkEvidence(Component):
    """Feasibility check for the networking chapter at the revision in Evidence."""
    model = 'Network exposes a text Ssid. AccessPoint takes a public component Profile and a text Room. A plain View module exposes each selected Profile.Ssid and Location for graph inspection.'
    observation = 'Both versions passed Python check --require-complete without the native extension. Native resolve_sources completed all six selectors in both versions. The lobby and study names changed from Library to Campus. Library Guest and all three room names stayed fixed.'
    limit = 'This tested the shared name change only. The local edit remains a proposed exercise. No device was contacted or configured.'


class Schema(Component):
    """6 · B · Check your first database schema"""
    lesson = 'Introduce records, fields, optional values, resources and identities through a small lending library. Explain the distinction between a value shape and a collection of identifiable items.'
    example = 'Declare Book and Books. Validate the schema, misspell a field type, inspect the location and fix it. Keep this a standalone start for experienced configuration authors.'
    finish = 'The reader can check a schema without connecting to a database and knows that validation creates no tables.'


class Relationships(Component):
    """7 · B · Model relationships and reads"""
    lesson = 'Introduce references, keys, constraints, external sources and a query. Show which relationships the frontend can check and where execution depends on a backend.'
    example = 'Record two physical copies of one title. Give each copy an identity, refer to the title and describe a catalogue read.'
    finish = 'The reader can trace the read to the collection and explain why the copies have separate identities.'


class Ownership(Component):
    """8 · B · Assemble a database application"""
    lesson = 'Show component parameters, sharing, inheritance, worlds and selection by builds and deployments. Introduce analysis of application entry points.'
    example = 'Compare two desks that each create a catalogue with two desks sharing a single catalogue. Trace what the build and deployment select.'
    finish = 'The reader predicts the identities and verifies them against the selected world or graph. Distinguish application analysis from migrations and runtime provisioning.'


class Options(Component):
    """9 · B · Extend configuration with variadic templates"""
    lesson = 'Start from an ordinary reusable setting. Show how a library can accept database options in different combinations. Introduce type, value and module arguments, packs, expansion, defaults and specialization. Put indexing, length, concepts, supports, evaluate and failure boundaries in focused side examples.'
    example = 'Give a mapping a schema name and optional table prefix. Compare the empty, single and combined cases. Explain how the library handles an unknown or repeated option. Show the selected result through the tested native API and distinguish the Python checker limitation.'
    finish = 'The reader can add a library-defined option and explain which rules come from the library. Show how the same idea could extend client settings. Avoid implying that all database constructs are implemented as templates.'


class Integration(Component):
    """10 · Both streams · Inspect results and automate validation"""
    lesson = 'Introduce graph roots, declarations and per-root failures. Give a tested native installation and import check. Explain exit status, standard output, standard error, structured reports and JSON Lines diagnostics.'
    example = 'Inspect a startup parameter, select a machine role, compare network profiles or resolve database options. Show a successful root alongside a failed one. Use diagnostic codes and locations in a script or LLM workflow.'
    finish = 'The consumer can distinguish input errors, semantic failures, incomplete checks and successful results without matching English prose.'


class Reference(Component):
    """Independent lookups for readers who already have a project."""
    tasks = 'Link common tasks directly from the landing page. Include changing a timeout, selecting a machine profile, renaming a shared network, adding a field, sharing a component, following an import, resolving a pack, diagnosing an ambiguous name and checking a project in CI.'
    language = 'Provide a syntax and declaration index with minimal examples, scope and visibility rules, common built-ins, and a glossary. Cross-link each entry to its first lesson. Mark coverage gaps rather than presenting the draft specification as implemented behavior.'
    commands = 'List parse, check, analyze and the native graph API side by side. For each give prerequisites, inputs, outputs, exit or result states, and a small example. Include a feature-by-tool table for template and pack behavior.'
    errors = 'Organize troubleshooting by symptom and diagnostic code. Give a minimal failing source, its relevant location, a corrected version and the verification command. Include missing native support, bad imports, wrong arity, ambiguity, cycles and depth limits.'
    format = 'Each lesson opens with a task and prerequisites, then a small complete file, command, expected observation, a change to try and a recovery step. Distinguish runnable files from excerpts. Use diagrams only where they clarify identity, selection or data flow.'


class Delivery(Component):
    """Proposed writing order and acceptance evidence."""
    first = 'After outline review, test the installation path and draft the retry-limit lesson. Then verify machine selection, repeat the shared network check and prove the native database option example with small runnable probes. Correct the proposed examples if a tool cannot demonstrate a claim.'
    second = 'Write the shared introduction, then the primary database stream and the general stream. Keep each example independently runnable. Finish the shared automation chapter, task index, glossary, reference tables and troubleshooting entries.'
    third = 'Run every complete example from its stated directory in a clean environment. For positive cases assert the expected state and selected result. For negatives check the exact code, location and exit or root state, then rerun the repair. Verify commands on each claimed platform or label unverified coverage.'
    review = 'Have a first-time reader follow the main path without developer notes and an automation reader consume the structured results. Check links, examples, reference coverage and feature labels. Record the tested revision. Replace the README entry path only once the new guide works.'
    upkeep = 'Keep runnable examples as the source for tested snippets. Propose a repeatable example and link check for changes to syntax, command options, diagnostics or graph output. Keep compiler limitations visible until a later test demonstrates a change.'
    decision = 'Review the four teaching examples and the split after chapter 2. A database-first opening would get schema authors to a familiar task sooner, so the proposed landing page links directly to chapter 6 while the main introduction stays general.'


class Implementation(Component):
    """Owner authorization after outline review and evidence for the reader guide."""
    scope = 'On 2026-12-13 the owner instructed us to build the revised ten-chapter guide. This covers GARNS reader documentation, README navigation, synthetic examples, their verification and this linked record. The compiler, external dependencies, historical records and deployment infrastructure remain outside the implementation scope.'
    location = 'Start at docs/guide/README.md in the GARNS member. Runnable inputs and the selected-value reader are under examples/guide/. The chapters link to setup, troubleshooting and command and language references.'
    environment = 'Tested against the member revision identified in Evidence on macOS arm64 with CPython 3.13.12. Fresh installation of requirements-module-model.txt using uv succeeded. Native inspection used a release wheel from the locked workspace with Rust 1.96.0. Windows and Linux remain unverified.'
    checks = 'Run python tools/check_guide.py for the basic route and add --native for the graph route. The checks exercise temporary copies, CLI results, coverage and shared instance identities, expected failure positions, selected settings, local links and example excerpts. They do not establish a platform support policy or replace independent reader review.'
    graph = 'Changing the shared network affected exactly the two staff names. Changing the study location then affected only that room. An invalid pack index failed one selected value while the remaining six completed. Duplicate or unknown table options failed the two dependent selections.'
    replay = 'Guide refresh on 24 December 2026 against GARNS 4f73ff24cb1e40e34abfc354764e72de22f1ab40. Clean CPython 3.13 environment with the locked release wheel on macOS arm64. All 11 checks passed with --native. The basic invocation passed its seven checks and excluded the four graph exercises. Updated report v2, graph API 6, setup, instance identity and diagnostic examples.'
    limit = 'The earlier Python checker observation in Evidence is historical. With the native checker the open options library has pending obligations under strict checking. The graph API also rejected a request for the full guarded View.Books module with E_GRAPH_UNSUPPORTED. A direct Production.RetryLimit request on a created instance also failed the plain module root requirement. Selecting scalar aliases through a plain View module succeeds. This limits whole-module consumers and does not block the reader exercise. Consider separate review of guarded module publication if consumers need it.'


@model
class PhaseSixRefresh(Component):
    """Reader guidance verified after retirement of the Python compiler."""
    scope = 'The owner requested verification and publication of the user docs. This refresh covers installation, compiler references, examples and their checks. It makes no language changes.'
    baseline = 'GARNS fc7dccdc0c6ec412eedeaebe1c631256df4e520b. See ../native-migration/phase6/capturedverdict.gyld.py for migration acceptance.'
    evidence = 'A fresh release wheel installation on macOS arm64 with CPython 3.13.12 passed all 12 checks in python tools/check_guide.py --native, including inherited-name ambiguity, keyless collections and graph reimport. All 13 public applications passed check and analyze. This run did not cover Windows or Linux.'


@model
class UserGuidePlan(Component):
    brief = use(Brief)
    paths = use(ReadingPaths)
    evidence = use(Evidence)
    setup = use(SetupFinding)
    chapter_01 = use(Start)
    chapter_02 = use(Settings)
    chapter_03 = use(Application)
    chapter_04 = use(Fleet)
    chapter_05 = use(Networking)
    network_evidence = use(NetworkEvidence)
    chapter_06 = use(Schema)
    chapter_07 = use(Relationships)
    chapter_08 = use(Ownership)
    chapter_09 = use(Options)
    chapter_10 = use(Integration)
    reference = use(Reference)
    delivery = use(Delivery)
    implementation = use(Implementation)
    phase_six = use(PhaseSixRefresh)
