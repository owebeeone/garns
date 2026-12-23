"""GARNS documentation plan | Typed configuration from first setting to production use.

Read Purpose for scope, Journeys for the site map and Scenarios for the worked
examples. Reference, Publication and Delivery describe how to keep it accurate.
"""
from gyld import Component, model, use


class Purpose(Component):
    """Lead with the problem the reader needs to solve."""
    authority = """The owner requested one DevDocs plan for a public GARNS documentation
site on GitHub Pages. GARNS is a general-purpose typed configuration system.
Databases are a first-class specialization. Docker and build configuration are
candidate applications. This proposal authorizes no site deployment, dependency,
compiler, integration or guide changes. Coordinate with the separate draft plan.gyld.py.
That guide, its examples and checker are local work in progress. Confirm their
release revision and availability before linking or reusing any of them."""
    promise = """The first page should answer three questions. What can I configure?
Which mistakes will GARNS catch? How does my program get the checked result?
Show one setting, the constraint it violates and the corrected value consumed
by a small application. Require no database vocabulary on this path."""
    boundaries = """Show the boundary between declaring, checking, selecting an
instance, reading its settings and applying a change. Label each example with
its tested compiler version and prerequisites. Distinguish a tested consumer,
an illustrative adapter and a proposed integration. Never imply that checking
a model starts containers, runs a build or changes persistent data."""


class Journeys(Component):
    """Organize navigation by task. Each entry point has a useful stopping point."""
    start = """Start here. Install a matching package and native extension, verify
the version, run a minimal example, introduce one error, fix it and inspect
the result. Test the printed steps from an empty directory. Aim for a first
successful check within ten minutes. Link directly to installation recovery."""
    learn = """Learn the language. Adapt docs/guide chapters 1–5 into a progressive
course on types, constraints, defaults, imports, reusable modules, templates,
instances and shared settings. Let readers follow an application, a fleet or a
network profile. Introduce an abstraction only after showing the duplicated
configuration or invalid state it prevents."""
    tasks = """How-to guides. Give operators a path from a change request to a
checked configuration, an explanation of what changed and a consumer handoff.
Cover selecting development and production settings, sharing policies, supplying
host values, troubleshooting ambiguous names and checking changes in CI."""
    database = """Database guide. Give chapters 6–9 a dedicated landing page and
examples of their own. Build a schema, give resources identities, follow
relationships, check a query and choose storage authorities. Explain logical
constraints separately from what a given backend can enforce or execute."""
    integrate = """Integration guide. Extend chapter 10 for application authors,
tool builders and CI maintainers. Start with a command-line check, then show
structured diagnostics, an instance-specific settings reader and graph import.
Explain when source checking, selected analysis or a consumer is the right tool."""
    find = """Reference and examples. Support direct entry from a diagnostic,
a syntax search or a use case. Tag each example by domain, concepts, required
tools and verified output. Cross-link each tutorial to precise rules, each rule
to a runnable example and each error to a correction."""


class Scenarios(Component):
    """Every scenario needs a valid input, a deliberate failure and an observable result."""
    service = """Use a retry limit and a timeout as the opening example. Share the
limits between local and deployed instances. Reject a negative count. Read the
chosen values in a program and distinguish a missing value from false or zero.
Reuse examples/guide/first.garns, startup.garns and read_settings.py where verified."""
    containers = """Docker and Compose. Model a service image, internal port,
published port and optional health check. Give two deployments different host
ports. Reject an out-of-range port. Show the checked values before explaining how
a separately tested adapter could render a Compose service. Verify rendered output
with the target tool before advertising integration. Keep secrets out of examples."""
    builds = """Build configuration. Share compiler options across debug and release
profiles, select a target and require a positive worker count. Reject an invalid
combination of options. Show the exact argument array a small consumer would pass
to a build tool, including a path with spaces. Test the array without launching
the build. Document which options are specific to that tool."""
    fleet = """Reuse the fleet and Wi-Fi lessons to show inheritance, per-device
overrides and a shared network change. Demonstrate how to trace an unexpected
value back to the declaration that supplied it. Keep distribution and device
credentials outside the model walkthrough."""
    data = """Model a catalogue and its tags. Contrast keyed rows with duplicate
keyless links. Exercise membership, inserts and explicitly filtered changes.
Explain that the application chooses the filter and every match is affected.
Reject a missing filter. Separate deterministic uniqueness from row identity.
Show constrained defaults and nullable inputs at the persistence boundary."""
    extending = """End with a recipe for a new domain. Identify the consumer,
describe its input types, capture invariants, separate host inputs from template
parameters and specify the consumer mapping. Test one failure on each side of
the boundary. Add a new domain without requiring a new language feature."""


class Reference(Component):
    """Make the language and tool contracts independently searchable."""
    format = """For each construct give its purpose, syntax, scope, evaluation
stage, result type, constraints, interactions, smallest working example,
counterexample, diagnostic and related constructs. Identify version changes
and unsupported combinations. Distinguish language guarantees from observations."""
    language = """Index literals, exact arithmetic and Float64, text and collections,
records, enums, optional values, JSON, unions and recursion. Cover name lookup,
visibility, aliases, validation, computed fields and expressions. Explain template
arguments, specialization, dependency proofs and instance identity. Document
resources, keyless constraints, queries, operations, contexts and deployments.
Use garns/grammar.lark as the syntax inventory and tested semantics for meaning."""
    tools = """Maintain a command and API index with options, input discovery,
exit codes and examples of machine-readable output. Follow FRONTEND_REPORT_V2.md.
Explain how a complete library can contain open declarations alongside concrete
instances, and why coverage findings can affect analysis exit status. Keep
report, syntax tree and graph versions separate. Document malformed inputs and
limits of graph publication and reimport."""
    recovery = """Provide a diagnostic index searchable by code and symptom.
For each common failure show the offending line, why it failed, the smallest
correction and how to verify it. Include installation mismatches, unresolved
names, incompatible defaults, ambiguous specializations and incomplete bindings."""


class Reproducibility(Component):
    """Owner requirement added after the review of 3271eed. Applies site-wide."""
    source = """Keep every example as real, versioned source under docs/examples/
in the documentation tree. Reuse verified guide material through one canonical
source per example. Render every code snippet from that source. For partial
snippets identify the excerpt and link directly to the complete runnable case.
Offer a version-pinned download beside each example with its sources, imports,
synthetic inputs, commands, expected results and verification script."""
    reader = """Give readers exact prerequisites and a command to run from the
unpacked download without a repository checkout or private tooling. Show how to
generate fresh output and compare it with the published result. Include the
expected exit status and diagnostic for intentional failures. Report differences
and return a failing status on any mismatch. Explain any normalization of
machine-specific paths or other variable output so readers can repeat it."""
    evidence = """Generate displayed results, configuration files, tables and
diagnostic excerpts from tested runs. Compare them with independently reviewed
expectations before rendering. Map each excerpt and output to its example,
source revision, tool versions and command. Never silently refresh expectations
when a comparison fails."""
    gate = """On every documentation build, enumerate all examples and snippets
across guides, reference and troubleshooting. Fetch each distinct download from
the staged site, unpack in isolation and run the reader's verification command
against the named release. Check every rendered excerpt and result against that
run. Block publication on missing coverage, skipped cases, broken downloads or
mismatches. Test that changing an expected result causes verification to fail.
For database writes follow the isolation guidance in documentation-site-verdict.gyld.py.
Verify generated SQL without executing it unless a disposable target is assured."""


class Publication(Component):
    """One maintained source for the repository and the proposed GitHub Pages site."""
    sources = """Start with docs/guide/README.md, examples/guide/ and tools/check_guide.py.
Audit installation and native-extension claims against the release before reuse.
Use reviewed synthetic examples only. Publish from an explicit allowlist.
Exclude scratch, internal reviews,
private schemas and unpublished development records."""
    experience = """Offer a short home page, task navigation, an alphabetical index,
search by keyword and error code, stable section links and a visible version.
Keep the current release separate from development material. Preserve old links
when pages move. Verify keyboard navigation, focus, contrast, narrow displays,
copyable commands and text equivalents for diagrams."""
    checks = """Build a local preview at the project subpath before choosing a
static site generator. Check links, anchors, search and downloads. Run examples
in clean temporary directories against the named release. Verify success values,
failure codes and structured output. Test shell-specific instructions on each
claimed platform. Label unverified platforms. Preview changes before publishing."""
    maintenance = """Propose a documentation impact check with each language change.
Assign the language maintainer to verify semantics, the example author to verify
the consumer and a fresh reader to replay the task. Release notes should link to
migration instructions when a command, language rule or output format changes."""


class Delivery(Component):
    """Proposed milestones and evidence needed to call each complete."""
    first = """Inventory. Map existing guide pages, grammar constructs, CLI commands,
diagnostics and examples to reader tasks. Mark each verified, stale or missing.
Give every gap a priority and owner. Resolve stale setup instructions first."""
    second = """Prove the path. Preview the home page, installation, first setting,
one application handoff, one database task and their reference entries. A fresh
reader should finish each path without undocumented setup or assistance."""
    third = """Expand coverage. Add the container and build examples, full database
track, integration recipes and troubleshooting. Require runnable positive and
negative cases for each documented feature and an explicit status for every
remaining reference gap."""
    fourth = """Release review. Verify the full site in a clean build, replay the
reader paths, inspect public content and record the supported versions. Decide
hosting permissions, URL, theme and publication workflow before enabling Pages.
Publication requires separate approval. This plan adds no Phase 5 exit gate."""


@model
class DocumentationSite(Component):
    purpose = use(Purpose)
    journeys = use(Journeys)
    scenarios = use(Scenarios)
    reference = use(Reference)
    reproducibility = use(Reproducibility)
    publication = use(Publication)
    delivery = use(Delivery)
