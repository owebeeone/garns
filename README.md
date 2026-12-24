# GARNS

GARNS is a general-purpose, typed configuration language. Define the settings a
system accepts, share them across components and check the result before another
program uses it. Database configuration is a major specialization. Libraries can
use templates, including variadic templates, to introduce their own options.

**[Start here · GARNS user guide](docs/guide/README.md)**

- [Check one setting and fix a typo](docs/guide/01-first.md)
- [Configure application startup](docs/guide/03-startup.md), [describe a machine fleet](docs/guide/04-fleet.md) or [share a Wi-Fi profile](docs/guide/05-wifi.md)
- [Check a database schema](docs/guide/06-schema.md) or [build a library of database options](docs/guide/09-options.md)
- [Read results from a program](docs/guide/10-automation.md) · [Command and syntax reference](docs/guide/reference.md) · [Troubleshooting](docs/guide/errors.md)
- [Preview formatting changes](docs/formatter.md) · [Read an application graph](docs/guide/08-worlds.md)

## Development and testing

Rust parses, checks and evaluates GARNS. Python provides the public API, file integration and output formatting.

Use an active Python 3.13 virtual environment with Rust, Cargo and maturin 1.9
or later in the 1.x series. Build the Python package and native extension
together from the repository root. Use an empty wheel output directory.

```sh
maturin build --release --locked --out target/garns-wheel -i python
uv pip install target/garns-wheel/garns-*.whl
python -c 'from garns import parse_document; print(parse_document("world App {}")["schema"])'
python -m garns parse tests/analysis_fixtures/main.garns
```

The first probe prints `garns.cst.v3`. To uninstall, run
`uv pip uninstall garns`. Rebuild and reinstall after changing the grammar
or native code. The matching extension is required for every compiler command.
If the extension is missing or incompatible, follow the [setup checks](docs/guide/native.md).
The [Phase 6 verification record](dev-docs/architecture/proposals/native-migration/phase6/capturedverdict.gyld.py)
covers application graph round trips and compiler retirement.

The [composition revision](FRONTEND_REVISION.md) adds `create`, component parameters,
public template parameters, nested definitions, direct shared inheritance, aliases
and module-like worlds. It records migration compatibility, selected-identity
checks and remaining implementation limits. A complete synthetic example is in
[`tests/composition_fixtures`](tests/composition_fixtures/application.garns).

From the repository root, activate a Python 3.13 virtual environment as in
[the setup instructions](docs/guide/01-first.md). Install the additional dependencies below for the development test suite.

```sh
uv pip install -r requirements-module-model.txt
python -m garns check examples/guide/first.garns --require-complete
python tools/check_guide.py --native
python tools/run_tests.py
```

The Python interface uses the native compiler. The former Python resolver,
value evaluator and graph adapter are retired. The application package and
ordinary test suite need no archived compiler.

For the historical private contracts run `python tools/run_tests.py legacy`.
Use `unit legacy` to run both groups. The explicit legacy group (also in
`all`) runs in a separate process from a temporary Git archive of GARNS
member revision `962f6b7107088f2a5409b58935e17792b15949cb`. It needs that
revision locally and the test environment, including the native extension.
Missing history fails the legacy group. No runtime command loads that archive.

At that same revision the original paths preserve the scope-class prototype,
record-composition and square-bracket probes, and Python capture commands in
the core and template parity tools. Use the pinned checkout to inspect their
historical assumptions. The current tools compare saved evidence. For a new
native core dump use `python tools/core_parity.py dump INPUT.json OUTPUT.jsonl rust`.
Historical Phase 1 measurement scripts require their original baseline.

The default test group contains database-free unit/frontend tests. SQLite and
server-backed integration tests, plus slow public-corpus checks, are separate:

```sh
python tools/run_tests.py sqlite
python tools/run_tests.py corpus
GARNS_TEST_POSTGRES_DSN='dbname=postgres' python tools/run_tests.py postgresql
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs' python tools/run_tests.py mongodb
```

See [test groups](dev-docs/TestSuiteGroups.md) for CI selection, dependencies,
listing and direct unittest discovery. Database groups never run implicitly.

## Default application analysis

`python -m garns analyze main.garns` discovers `mainBuild` and `mainDeployment`
in the nominated file and analyzes their selected worlds and component closure.
`python -m garns analyze` uses `main.garns` in the current directory. Both targets
are analyzed when present; either can also be used independently. Neither name
being present, a wrong target kind, an open template or a consumer with no concrete
world is an error. Imports are followed by the supported frontend. Unselected
definition bodies are not instantiated by this command.

Every [public application example](examples/public-applications/README.md) has a
`main.garns` entry. These entries reuse existing world selections for both consumers.
They add no storage configuration or claim of executable backend support.

Templated consumers are bound explicitly at file scope:

```garns
create ApplicationBuild[Text] as mainBuild
create ApplicationDeployment[Text] as mainDeployment
```

The complete [templated fixture](tests/analysis_fixtures/main.garns) forwards this
argument through each consumer into its world and record fields. Its consumers
each create their own world, so those worlds retain different identities. To share
a world, create it once and reference that existing selection from both consumers.
Different entry files can import different concrete profiles under the default names.

These instance identities describe compiler analysis ownership, not running
applications. Independently instantiated build and deployment worlds may describe
equivalent application contracts. Matching their future generated artifacts to one
logical deployment remains a separate compatibility check; analysis does not
establish that correspondence or introduce stable migration identifiers.

`--json` includes discovered targets, selected world identities and static frontend
results. It also includes `reference_groups`, `reference_inventory` and
`reference_edges`. `--diagnostic-format jsonl` emits the shared positioned diagnostics.
Analysis is complete only when selected compile-time obligations are resolved;
declared runtime host/provider contracts remain explicit external bindings.
Coverage is reported separately as `coverage_status` and `coverage_complete`:
unused concrete relations and required callable slots are errors; unused named
data types are warnings. A foreign key or dependency assertion alone does not
count as executable access. Checks preserve selected instance and consumer-target
boundaries, and skip unselected template bodies. Required context methods are
tracked separately for each slot. A detected use does not supply a runtime host
implementation. Coverage findings are withheld if semantic analysis is incomplete.
See the historical [reference tracking definitions](dev-docs/history/2026-11-03-pre-gyld/ReferenceTrackingDiagnostics.md).

Exit codes are 0 for complete analysis with no coverage errors, 1 for errors, 2 for input/internal
errors and 3 for remaining dependent obligations. Target-selection switches,
code generation and migration planning are not implemented by this command.

The library exports `parse_document`, `ValidationError` and `ParserLimitError` from `garns`. It parses complete input with a strict conflict-free LALR grammar and preserves grammar tokens, documentation comments and source locations in a concrete syntax tree. Ordinary comments and whitespace are ignored by the grammar; the CST is not a lossless formatter representation. `garns/grammar.lark` is the canonical grammar source for this development baseline.

CST JSON uses schema `garns.cst.v3`. Spans are half-open Python Unicode character offsets, with one-based line/column positions; offsets are not UTF-8 byte offsets. Source digests hash the original UTF-8 bytes. CRLF input is preserved by the CLI. Numeric spellings remain tokens rather than being converted through floating point.

Call `parse_document(source, filename="<input>")` with source text to receive
a standard GARNS document. Both the CLI and Python require the matching
native extension. See [the CST v3 contract](dev-docs/LALR-CST-Contract.md).

CST documents support 128 retained node levels, with flat Boolean chains not
consuming artificial nesting depth. Deeper input produces `E_PARSE_LIMIT` and
exit status 2.

The CLI parses each file in a subprocess with a default 30-second wall-clock deadline, including grammar loading. `--timeout` overrides that deadline. There is no file-size cap. Exit status is zero for valid input, one for syntax failure and two for input/worker/budget errors. With `--dump-tree`, stdout contains one JSON document per valid file and status goes to stderr. The in-process library API has no execution deadline or input-size enforcement.

GARNS import filenames use forward slashes on every platform. Backslashes in the
decoded import filename are rejected with `E_IMPORT_PATH`, including escaped
backslashes. Relative imports are still relative to the importing file's directory;
native filesystem paths supplied to loading APIs keep their existing handling.

Use `python -m garns check PATH...` for semantic validation. `parse` (and legacy bare-path invocations) checks syntax only, so unresolved names may still parse. `check` follows imports, detects unresolved/duplicate/inaccessible names, checks template arguments and inherited contracts, and emits [`garns.frontend.v2` reports](FRONTEND_REPORT_V2.md) with `--json`. `passed` means no diagnostics; `complete` additionally requires no dependent obligations. Open generic definitions may pass while remaining incomplete. `--require-complete` returns status 3 for that condition, status 1 for semantic diagnostics and status 2 for input/parser errors. Status zero with that flag establishes completion only for the frontend's admitted checks, not runtime executability. The validator does not execute operations or compile a general lowering IR. Promotion preserves the experimental syntax baseline; it does not promise every historical language version. See [promotion evidence](PARSER_PROMOTION.md) for compatibility coverage and the workspace starting brief (`../docs/ParserStartingBrief.md`) for the component boundary.

## Diagnostic output

The parse, check and analyze commands accept `--diagnostic-format human` (default) or
`--diagnostic-format jsonl`. JSON Lines writes one self-contained
`garns.diagnostic.v1` record per diagnostic to **stderr**, without plain-text status
messages. A successful command with no diagnostics emits no diagnostic records.
Syntax, semantic, input/import, resource-budget and command-usage errors use the
same record contract. Strict completion failures produce `E_INCOMPLETE` records.
Normal exit codes retain their meanings.

```sh
python -m garns check model.garns --diagnostic-format jsonl
python -m garns parse model.garns --diagnostic-format human
python -m garns parse model.garns --dump-tree --diagnostic-format jsonl
```

Records contain severity, code, message, nullable source location, related notes,
candidate explanations and provenance when available. Each record owns its
provenance graph; its local references never depend on another JSON line. Unicode
is retained and embedded newlines are JSON-escaped. Human reports are rendered
from the same records. The promoted resolver currently supplies source/related
notes, while the candidate creation API also supplies candidate and provenance
details; this option does not promote that API into `check`.

`--dump-tree` still writes CST documents to stdout. `check --json` still writes
the `garns.frontend.v2` report to stdout and can be combined with
JSON Lines diagnostics on stderr. Human-mode syntax excerpts and carets remain.
Library exceptions retain their library interfaces; the reporting choice is a
CLI/output-layer feature, not suppression of semantic errors.

The [public application corpus](examples/public-applications/README.md) adds independently
authored, source-inventoried persistence schemas and explicit semantic gaps for public
projects. Its per-application assessments pin public sources, document license evidence,
correct unverified architecture claims, and state coverage limits. The [Phase 6 verification](dev-docs/architecture/proposals/native-migration/phase6/capturedverdict.gyld.py)
covers all 13 examples. Each passed library checking and selected analysis.
Each application graph also survived a JSON round trip. These checks measure
compiler behavior. They cannot establish full fidelity to upstream applications
or runtime execution.

## Frontend structure and template modules

See [template values, concepts and specialization](TEMPLATES.md) for evaluated
Boolean/string/integer/list arguments, explicit `supports(...)` validity probes
and `evaluate(...)` truth checks, candidate-local `requires` and primary-only
family-wide `requires all`. Concepts and aliases use the shared full/partial
specialization services across every supported template family. Guards filter
eligibility; existing patterns still determine specificity. The same reference
documents resolved graph access and the limits of static validation.

The archived design notes linked in the following three paragraphs provide historical context.

Stores now use `store main = backend("postgresql", "18.1")` with two literal
strings. [The old path/number forms are removed](dev-docs/history/2026-11-03-pre-gyld/BackendConstructorSyntax.md).
The frontend retains the version as unvalidated external configuration; plugin
version/capability validation is separate.

The parser accepts [renamer containers and ordinary selected imports in concrete deployments](dev-docs/history/2026-11-03-pre-gyld/RenamerParserSyntax.md),
including resolved, unresolved and unmapped entries. The proposal output destination
belongs to the renamer, and an initial renamer can contain only that destination.
Ordinary import selection binds its exported symbol for discovery. The frontend now
[validates concrete mappings and generates review proposals](dev-docs/history/2026-11-03-pre-gyld/RenamerMappingValidation.md).
Use `analyze main.garns --write-renamer-proposals` to write a new proposal file;
ordinary analysis stays read-only. Broken paths remain unresolved and new objects
remain unmapped until reviewed. Package-only imports do not activate renamers.
Naming validation does not certify a physical schema or database baseline.

[Named ordinary inheritance](dev-docs/history/2026-11-03-pre-gyld/NamedInheritancePaths.md) uses
`inherits Base[Arguments] as name`. At concrete instantiation, inherited branches
that contribute storage require names. The aliases work in normal member lookup
and renamer paths, preserve inherited identity, and add no allocation. Type-only
inheritance can remain unnamed.

An initial [physical migration Python API](garns/migrations/README.md) supports
explicit SQLite bootstrap, revision-only and additive-table transitions with
one-time seed data and database state guards. It consumes bounded physical
dataclasses, not GARNS source; schema lowering and CLI integration remain future
work. Optional [live PostgreSQL/MongoDB adapters](garns/migrations/LIVE_BACKENDS.md)
execute the same bounded physical contract against those databases.

See [frontend structure](FRONTEND_STRUCTURE.md) for the stages, source ownership and the distinction between a declaration, a template binding environment and a selected instance. [Promotion evidence](FRONTEND_PROMOTION.md) records inherited-module tests and current limits. The public application corpus remains separately authored work; syntax acceptance does not prove semantic completeness.

Validation expressions on `type` and `intent` declarations use `$` for the input being checked, for example `intent BoundedText[value N: Integer]: Text requires length($) <= N`. The `value` keyword in a template parameter declaration is unchanged; ordinary explicitly declared names such as `predicate P(value: Text) = length(value) > 0` remain valid. Replace an old implicit `value` in a validation expression with `$`.
