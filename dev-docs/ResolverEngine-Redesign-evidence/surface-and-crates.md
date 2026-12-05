# Product surface and a buildable crate layout (garns_resolver inbound dependencies, engine surface, RouteAudit, import graph and acyclic crate assignment, carried-file edit lists, manifests, in-source tests, line accounting) at c9255ad

## Conventions

- Baseline read from `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/` and from `git -C /Volumes/projects/limbo/garns-wz-resolver-unification/garns show c9255ad:<path>` (for `tools/`, `garns/`, `native/Cargo.lock`, `.gitignore`).
- All `path:line` are at c9255ad, relative to the repository root. Abbreviations: `R/` = `native/resolver/src/`, `T/` = `native/resolver/src/templates/`, `RS/` = `native/resolver/src/templates/retained_selection/`, `P/` = `native/parser/src/`.
- Nothing was built or run. Counts come from grep and small Python scans; where a count depends on a regex, the method is stated.
- Test counts exclude `native/resolver/tests/{handwritten_rows,gap_probable_defects,gap_explore}.rs`.

---

## (1) Inbound dependency table for `garns_resolver`

### 1a. `native/parser/src/*.rs`

| User file:line | Item | Defined at | Draft disposition of the defining file |
|---|---|---|---|
| `P/prototype.rs:13` (call at `:161`) | `garns_resolver::prototype::resolve` | `R/prototype.rs:799` | **Deleted** (S13 "826-line prototype"; step 5.2 "the prototype") |
| `P/prototype.rs:13` | `prototype::Outcome`. Fields read: `diagnostics` `:66-67`, `creations` `:71-72`, `counters.{lookups, pattern_comparisons, pack_comparisons, terms, instances, selections, member_resolutions}` `:76-80`, `deepest` `:85`, `stack_bytes` `:86`, `timings.{parse, resolution, rendering, thread_start, join, release}` `:88-94`, `instances` `:101,:124,:130`, `names` `:102,:131`, `terms` `:106,:135`, `pack_layouts` `:110,:139`, `pack_arrays` `:111,:142` | `R/prototype.rs:125-138` (`Counters` `:74-82`, `Diagnostic` `:85-90`, `Creation` `:96-103`, `Timings` `:107-123`) | **Deleted** |
| `P/prototype.rs:13` (variants at `:48-52`) | `prototype::Term::{Builtin, Int, Family, Instance, Pack}` | `R/prototype.rs:27-33` | **Deleted** |
| `P/prototype.rs:14`, uses `:43` (`stack::guard`), `:87` (`stack::reservation`) | `garns_resolver::stack` | `R/stack.rs:69` (`guard`), `:40` (`reservation`) | **Moved** to `garns_kernel` (section 2.2, step 2.2, "change: none"); no re-export stated |
| `P/prototype.rs:198` | `garns_resolver::declarations::core_dump` | `R/declarations/parity.rs:64`, re-exported `R/declarations/mod.rs:35` | **Moved** with `declarations/` to `garns_decl` (step 2.1); no re-export stated. The file name contains "parity", but it is not part of the 1,796-line "parity harness" (that figure is exactly `T/parity/**`: 558+367+500+95+58+175+43) |
| `P/lib.rs:3`, `:185-187` | Registers the parser's own `prototype::ResolvedPrototype`, `prototype::prototype_resolve`, `prototype::core_dump` (`P/prototype.rs:117`, `:155`, `:188`) | parser crate; depend on the three rows above | parser is reference-only |
| `P/resolved_graph.rs:7` | `garns_resolver::resolved_graph as graph` | `R/resolved_graph/mod.rs` | **Kept** (product crate) |
| `P/resolved_graph.rs:26` | `graph::Origin` | `R/resolved_graph/mod.rs:44` | Kept |
| `P/resolved_graph.rs:39` (`.code()`, `.origin()`, `.diagnostics()` at `:40-50`) | `graph::Error` | `R/resolved_graph/mod.rs:512` (`code` `:520`, `origin` `:524`, `diagnostics` `:529`) | Kept |
| `P/resolved_graph.rs:84` | `graph::Identity` | `mod.rs:55` | Kept |
| `P/resolved_graph.rs:89`, `:375` | `graph::Declaration` | `mod.rs:305` | Kept |
| `P/resolved_graph.rs:299` | `graph::GraphDiagnostic` | `mod.rs:606` | Kept |
| `P/resolved_graph.rs:316`, `:318` | `graph::ArgumentView` | `mod.rs:564` | Kept |
| `P/resolved_graph.rs:351-369` | `graph::Constant::{Integer, Boolean, Text, List}` | `mod.rs:32` (`pub use garns_values::Constant`) | Kept |
| `P/resolved_graph.rs:403` | `graph::RootView` | `mod.rs:263` | Kept |
| `P/resolved_graph.rs:454` | `graph::ResolvedGraph` | `mod.rs:206` | Kept |
| `P/resolved_graph.rs:556` | `graph::RootRequest { file, selector }` | `mod.rs:37` | Kept |
| `P/resolved_graph.rs:559` | `graph::resolve_program` | `R/resolved_graph/build.rs:16` | Kept |
| `P/resolved_graph.rs:576` | `graph::resolve_library_program` | `build.rs:28` | Kept |
| `P/resolved_graph.rs:594` | `graph::resolve_application_program` | `build.rs:39` | Kept |
| `P/resolved_graph.rs:604` | `graph::ResolvedGraph::from_json` | `R/resolved_graph/import.rs:11` | Kept |
| `P/resolved_graph.rs:525-531` | `ResolvedGraph::route_audit()` and the four fields `root`, `in_task`, `scheduler`, `helpers` of its result | method `R/resolved_graph/mod.rs:252`; type `RouteAudit` at `T/resolve.rs:19-26`, re-exported `T/mod.rs:56`, imported `R/resolved_graph/mod.rs:27` | `resolved_graph/` kept; **`T/resolve.rs` deleted** at step 5.2 |
| `P/resolved_graph.rs:8`, use `:15` | `garns_resolver::stack::guard` | `R/stack.rs:69` | **Moved** (as above) |

The parser crate uses no `garns_resolver::intern`, `::packs`, `::cst` or `::templates` path directly. Its manifest dependency is `native/parser/Cargo.toml:9` (`garns_resolver = { path = "../resolver" }`).

### 1b. `native/resolver/examples/*.rs`

| User file:line | Item | Defined at | Draft disposition |
|---|---|---|---|
| `examples/core_parity.rs:3` (call `:30`) | `garns_resolver::declarations::core_dump` | `R/declarations/parity.rs:64` | Moved (step 2.1) |
| `examples/gate0.rs:13` (calls `:75`, `:106`; fields `:63-64`, `:76-78`, `:83`, `:85`, `:110`) | `prototype::{resolve, Outcome}` | `R/prototype.rs:799`, `:125` | Deleted |
| `examples/gate0.rs:14` | `stack::{reservation, STACK_BYTES_PER_LEVEL}` | `R/stack.rs:40`, `:26` | Moved |
| `examples/resolved_graph.rs:4` (call `:20`, `to_json` `:21`) | `resolved_graph::{RootRequest, resolve_program}` | `mod.rs:37`, `build.rs:16`; `to_json` `R/resolved_graph/text.rs:42` | Kept |
| `examples/template_parity.rs:7` | `garns_resolver::templates::replay_plain` | `T/parity.rs:32`, re-exported `T/mod.rs:55` | Deleted (step 5.2 "parity harness") |

### 1c. Python and tools

No Python file invokes `cargo` or a Rust example (grep for `cargo` over `*.py` at c9255ad: no hits). Resolver functionality is reached only through the `_garns_native` extension.

| User file:line | Python-level item | Rust item behind it | Draft disposition of the Rust side |
|---|---|---|---|
| `garns/resolved_graph/native.py:20-39` | imports `_garns_native`; requires `NativeResolvedGraph`, `NativeGraphDeclaration`, `NativeGraphType`, `NativeGraphField`, `NativeGraphRoot`, `NativeGraphIdentity`, `resolve_graph_sources`, `import_graph_json`, `read_graph_json`, `RESOLVED_GRAPH_API_VERSION == 2` | `P/resolved_graph.rs:617-632` (`register`) | Kept |
| `garns/resolved_graph/native.py:74` | `resolve_graph_sources` | `P/resolved_graph.rs:545` → `build.rs:16` | Kept |
| `garns/resolved_graph/native.py:92-95` | `resolve_library_sources` | `P/resolved_graph.rs:567` → `build.rs:28` | Kept |
| `garns/resolved_graph/native.py:113-116` | `resolve_application_sources` | `P/resolved_graph.rs:584` → `build.rs:39` | Kept |
| `garns/resolved_graph/native.py:121`, `:126` | `import_graph_json`, `read_graph_json` | `P/resolved_graph.rs:600`, `:611` → `import.rs:11` | Kept |
| `tests/test_resolved_graph_native.py:14`, `:23` and 27 call sites (`resolve_sources`, `from_graph_json`, `read_graph_json`) | live and imported graph views | as above | Kept |
| `tests/test_resolved_graph_native.py:161`, `:230-233`, `:238`, `:240` | `graph.route_audit()` → dict with `root`, `in_task`, `scheduler`, `helpers` | `P/resolved_graph.rs:525-532` → `RouteAudit` `T/resolve.rs:20-26` | `T/resolve.rs` **deleted**; draft S13 calls `RouteAudit` residue |
| `tests/test_native_application_graph.py:10` and 35 call sites | `resolve_application_sources`, `from_graph_json` | as above | Kept |
| `tests/test_native_library_entry.py:10` and 8 call sites | `resolve_library_sources`, `from_graph_json` | as above | Kept |
| `tools/core_parity.py:142-146` (only when `engine == 'rust'`, `:141`) | `_garns_native.core_dump` | `P/prototype.rs:188` → `R/declarations/parity.rs:64` | Moved |
| `tools/probes/gate0_handoff.py:42`, `:98`, `:164`; handle methods `:84-85`, `:169` | `_garns_native.prototype_resolve`, `ResolvedPrototype.instance_count`, `.instance` | `P/prototype.rs:155`, `:123`, `:127` → `R/prototype.rs:799` | Deleted |
| `tests/test_gate0_handoff.py:12-16` | loads `tools/probes/gate0_handoff.py` with a stub `_garns_native` module (`:15`) and calls only `probe.record` (`:20`, `:22`) | none: it does not call the native resolver | Unaffected by deleting the prototype |
| `tools/template_concept_contexts.py:6`, `tools/template_primary_contexts.py:4`, `tools/template_source_contexts.py:4`, `tools/template_supports_contexts.py:4` | docstrings say "run template_parity" between `prepare` and `compare` | the Rust example `examples/template_parity.rs` → `T/parity.rs:32` | Rust side deleted; the Python tools contain no call to it |
| `tools/generate_resolved_graph.py:67` | generated-code binding module `crate::resolved_graph::generated` | `R/resolved_graph/generated/` | Kept |

Python files that mention `_garns_native` but reach only the native **parser**, not the resolver: `garns/native_parser.py:44`, `tests/test_native_parser.py:64,75,77`, `tests/test_static_path_admission.py:92`, `tests/test_static_path_cli.py:17`, `native/parser/tests/test_safety.py:33`, `tools/probes/record_composition.py:64`.

---

## (2) Engine surface used from outside `T/`

`R/lib.rs` uses nothing from the engine beyond declaring `pub mod templates;` (`R/lib.rs:13`).

### 2a. Imports of `crate::templates` in product files

| File:line | Names |
|---|---|
| `R/application.rs:7` | `EnvironmentId, Session, Term, TermId` |
| `R/resolved_graph/build.rs:10` | `EnvironmentId, InstanceId, PackId, Session, Term, TermId` |
| `R/resolved_graph/mod.rs:27` | `RouteAudit` |

Seven names in all. `Term` variants matched by product files (nine): `Application` (`application.rs:336,364`; `build.rs:530`; `build/application.rs:529`), `Bound` (`application.rs:124,334,359`; `build.rs:518,591`; `build/application.rs:261,455`), `Component` (`application.rs:271,325,349`; `build/application.rs:26,170`), `Constant` (`build.rs:455`), `Declared` (`build.rs:454`), `Family` (`application.rs:335`; `build.rs:513,523,538,590`), `FamilyView` (`build.rs:579`), `Nominal` (`application.rs:124,333,358`; `build.rs:405,489,592,787`; `build/application.rs:250,454`), `Pack` (`build.rs:474`). `Term` is defined at `T/model.rs:76`.

### 2b. `Session` methods and fields used by `application.rs` and `resolved_graph/**`

| Member | Defined at | Used at | In draft 2.7 list? |
|---|---|---|---|
| `Session::new(core, max_depth) -> Result<Self>` (error is `templates::Failure`; `build.rs:127` reads `failure.code` and `failure.message`) | `T/resolve.rs:184` | `build.rs:126`; `application.rs:387,467` (in-file tests) | Yes (the `Failure { code, message }` shape is not mentioned) |
| `resolve_scheduled(at, scope, environment) -> Answer<TermId>` (`Answer<T> = Result<T, declarations::model::Diagnostic>`, `T/resolve.rs:14`) | `RS/source_task.rs:78` | `application.rs:112,211,245`; `build.rs:357,402,436,784`; `build/application.rs:167,245,449` (10) | Yes |
| `apply_scheduled(receiver, at, scope, environment)` | `RS/source_task.rs:90` (`pub(crate)`) | `application.rs:126` | Yes |
| `published_application(term)` | `T/resolve.rs:172` (`pub(crate)`) | `application.rs:337,365`; `build.rs:553` | Yes |
| `published_application_environment(term)` | `T/resolve.rs:180` (`pub(crate)`) | `build.rs:547` | Yes |
| `published_component(instance)` | `T/resolve.rs:176` (`pub(crate)`) | `build/application.rs:522` | Yes |
| `declaration_environment(&mut self, symbol, environment)` | `T/resolve.rs:314` (`pub(crate)`) | `build/application.rs:372` | Yes |
| `constant_value(term) -> Option<&garns_values::Constant>` | `T/constants.rs:10` | `build.rs:457` | **No** |
| `resolve(at, scope, environment)` | `T/resolve.rs:286` | not used by product files (only `tests/support/mod.rs:49`) | Yes |
| field `core: Core<'a>` | `T/resolve.rs:31` | 85 uses: `application.rs` 16, `build.rs` 31, `build/application.rs` 38 | **No** |
| field `store: Store` | `T/resolve.rs:32` | 55 uses: `application.rs` 18, `build.rs` 15, `build/application.rs` 22 | Implied by "read access" |
| field `route_audit: RouteAudit` | `T/resolve.rs:62` | `build.rs:224` (twice), `:267`; `application.rs:404,405` (in-file tests) | **No** |

`Core` methods called through `session.core` by product files: `grammar()` (18 sites; `R/declarations/mod.rs:113`, `pub(crate)`), `symbol()` (`mod.rs:105`), `names()` (`mod.rs:214`), `scope()` (`mod.rs:193`), `scope_file()` (`mod.rs:293`, `pub(crate)`), `note()` (`mod.rs:302`, `pub(crate)`), `file_scopes()` (`mod.rs:126`); and `&session.core` passed to `origin(..)` at `build.rs:324,733,833` and `build/application.rs:88,95,377,553`.

### 2c. `store.*` members used by product files

| Member | Defined at (`T/model.rs`) | Used at | Receiver | In draft 2.7? |
|---|---|---|---|---|
| `term(id)` | `:693` | `application.rs:123,271,324,348`; `build.rs:405,453,523,537,589,787`; `build/application.rs:26,172,249,453,529` (15) | `&self` | Yes ("terms") |
| `unalias(term)` | `:682` | `application.rs:113,246,284,323`; `build.rs:449`; `build/application.rs:172,248,452` (8) | `&self` | Not named |
| `contains_dependent(term)` | `:677` | `application.rs:364` | `&self` | Not named |
| `empty_environment()` | `:802` | `application.rs:112,130,358`; `build.rs:355,400,434,781` (7) | `&self` | Yes ("environments") |
| `bindings(environment)` | `:916` | `build.rs:725`; `build/application.rs:543` | `&self` | Yes |
| `parent_environment(environment)` | `:920` | `build.rs:728`; `build/application.rs:546` | `&self` | Yes |
| `environment_instance(environment)` | `:856` | `build/application.rs:468` (twice) | `&self` | Yes |
| `instance_key(id) -> InstanceKey` (fields read: `declaration`, `environment`, `creation`; struct at `:172-178`) | `:930` | `application.rs:329,350`; `build/application.rs:33,83,498` | `&self` | Yes ("instances") |
| `elements(pack)` | `:771` | `build.rs:478,556`; `build/application.rs:530-531` | `&self` | Yes ("packs") |
| `creation_sites(creation)` | `:939` (`pub(crate)`) | `build/application.rs:52-54`, `:506-508` | `&self` | Yes |
| **`component_environment(parent, owner, instance)`** | `:847` | `application.rs:353-355`; `build/application.rs:141-145` | **`&mut self`** (interns an environment) | **No**; not "read access" |
| **`owned_environment(parent, owner, bindings)`** | `:823` | `build/application.rs:424-426` | **`&mut self`** | **No**; not "read access" |
| field `max_depth` | `:547` | `build/application.rs:84,376` | read | **No** |
| field `counters.instances` | `:546`, `:390` | `application.rs:403,419,477` (in-file tests) | read | **No** (section 2.8 removes counters) |

Minimum for `application.rs` and `resolved_graph/**` to compile unedited: a type named `Session` reachable as `crate::templates::Session` with public fields `core`, `store`, `route_audit`; the eight methods of 2b that product files call; a `store` exposing the 14 members of 2c (two of them mutating); `Term` with the nine variants and field names of 2a; `EnvironmentId`, `InstanceId`, `PackId`, `TermId` usable as map keys (`build.rs` struct fields near `:215-216`); `Failure { code, message }`; `RouteAudit` (section 3).

### 2d. Members that tests under `native/resolver/tests` call directly

Scan: 58 test files plus `tests/support/{mod,graph_golden}.rs`. `Session` receivers are variables named `s` or `session` (regex `\b(session|s)\.X`); `tests/templates.rs` is excluded from that group because there `s` is a `Store` (`tests/templates.rs:12-75`).

**Session, direct**

| Member | Uses | Files | In draft 2.7? |
|---|---|---|---|
| field `store` | 421 | 36 | implied |
| field `route_audit` | 138 | 14 (plus `support/mod.rs`, `support/graph_golden.rs` via `graph.route_audit()`) | No |
| field `core` | 50 | 12 | No |
| field `uses` | 37 | 9 | No |
| `constant_value()` | 31 | 10 | No |
| `resolve_scheduled()` | 10 | 5 (`g6au_decisions.rs:17`, `review_closeout.rs:8`, `scheduler_growth.rs:12`, `scheduler_variadics.rs:14`, `variadic_closeout.rs:12`, among others) | Yes |
| `route_selections()` | 8 | 4 (`g6au_retained_packs.rs`, `retained_pack_expressions.rs`, `retained_structural_paths.rs`, `variadic_coverage_reconciliation.rs`); defined `T/resolve.rs:279` | No |
| `report_retained_proofs()` | 4 | 1 (`scheduler_growth.rs`); defined `T/parity/retained/recipes.rs:145` | No |
| field `verify_deferred_composition` | 4 | 3 (`retained_structural_paths.rs`, `scheduler_growth.rs`, `support/mod.rs:33`); defined `T/resolve.rs:86` | No |
| `resolve()` | 1 | `support/mod.rs:49` | Yes |
| `Session::new` | via `support/mod.rs:30` and files importing `Core` directly | | Yes |

**Store, through `session.store.X`** (421 uses)

| Member | Uses | Files |
|---|---|---|
| `counters` | 319 | 32 |
| `contains_dependent()` | 36 | 16 |
| `term()` | 26 | 7 |
| `unalias()` | 13 | 7 |
| `empty_environment()` | 10 | 6 |
| `equivalent()` | 3 | 2 |
| `environment_lookup_state()`, `intern()`, `len()`, `owned_environment()` | 2 each | 1 each |
| `category()`, `elements()`, `max_depth`, `pack_comparisons()`, `pack_work()`, `semantic_pack_work()` | 1 each | 1 each |

`store.counters.<field>` read directly: 297 occurrences over 44 distinct fields (largest: `retained_runs` 35, `instances` 32, `retained_concept_bodies` 20, `retained_child_requests` 18, `retained_supports` 18, `retained_tasks` 18, `source_alias_bodies` 17). Reads through an alias such as `let c = &s.store.counters` (`tests/support/mod.rs:67`) are not in the 297.

**Store, constructed directly by tests**

- `tests/templates.rs` (17 tests; `s: Store`): `intern()` 15, `pack()` 15, `counters` 10, `satisfies()` 8, `bind()` 7, `match_pattern()` 7, `expand()` 6, `instance()` 6, `index_expansion()` 5, `pattern_key()` 4, `root_creation()` 4, `empty_environment()` 3, `len()` 3, `term()` 3, `creation()` 2, `elements()` 2, `select()` 2, `subsumes()` 2, `bind_with()` 1, `binding()` 1, `pack_comparisons()` 1, `pack_element()` 1, `signature()` 1; `Registry::register()` 4, `Registry::candidates()` 1.
- `tests/environments.rs`, `tests/substitution.rs` (variables `store`, `terms`): `binding()` 11, `intern()` 11, `extend_environment()` 8, `empty_environment()` 5, `counters` 2, `environment_lookup_state()` 2, `owned_environment()` 2, `bindings()` 1, `environment()` 1, `parent_environment()` 1.

**`Uses`** (`T/uses.rs`, not carried): through `session.uses.X` 37 uses (`environment_steps` 13, `evidence_steps` 9, `pack_evidence_steps` 7, `environment_lookup_state()` 3, `pack_union_steps` 3, `pack_work()` 1, `retained_records()` 1); on a directly constructed `Uses` in `environments.rs` and `substitution.rs` 130 uses over 29 members (`binding()` 15, `extend_environment()` 12, `argument()` 11, `closed()` 11, `token()` 11, `contains()` 9, `get()` 8, `site()` 7, ...). **`Substitution`**: `interface()` 13, `leave()` 10, `can_reject()` 7, `body()` 1.

**`Core` through `session.core`**: `symbol()` 17, `counters()` 11, `lookup()` 11, `names()` 10, `file_scopes()` 1.

**`garns_resolver::` paths imported by tests** (file counts): `templates::Session` 28, `templates::TermId` 8, `templates::replay_plain` 5, `templates::*` 4 (`environments.rs:9`, `substitution.rs:4`, `template_sources.rs:4`, `templates.rs:4`), `templates::Term` 4, `templates::uses::*` 2, `templates::Category` 2, `templates::{Domain, Segment}` 1 each; `cst::after_token` 6; `stack::run` 5 inline; `stack::STACK_BYTES_PER_LEVEL` 2; `intern::map` 1 (`templates.rs:3`); `declarations::Core` 6, `declarations::{link_program 3, link_documents 1, Linked 2}`, `declarations::model::{ScopeId 10, Diagnostic 4, SymbolId 4, Id 3, Counters 1, Entity 1}`, `declarations::kinds::Kind` 1; `prototype::{resolve, Outcome, SHOWN_PACK_ELEMENTS}` (`prototype.rs:3`); `resolved_graph::{ResolvedGraph 11, RootRequest 5, resolve_program 4, records 3, resolve_application_program 1, resolve_library_program 1, resolve_documents 1, read_records 1, write_records 1, Constant 1, Error 1}`.

---

## (3) `RouteAudit`

**Definition.** `T/resolve.rs:19-26`: `#[derive(Clone, Debug, Default, PartialEq, Eq)] pub struct RouteAudit` with four `pub` fields of type `std::collections::BTreeMap<&'static str, u64>`: `root` (`:21`), `in_task` (`:22`), `scheduler` (`:24`), `helpers` (`:25`). Re-exported at `T/mod.rs:56`. Held as `Session.route_audit` (`T/resolve.rs:62`), initialised `RouteAudit::default()` (`T/resolve.rs:215`).

**Write sites (complete; every `route_audit` occurrence in `R/` was inspected).**

| Field | Write sites |
|---|---|
| `root` | none |
| `in_task` | none |
| `scheduler` | `RS/source_task.rs:327-331`: `*session.route_audit.scheduler.entry(source.name()).or_default() += 1`, once per executed source task. Keys come from `Source::name` (`RS/source_task.rs:44-58`): `"causal"`, `"entry"`, `"registered-entry"`, `"registration"`, `"reference"`, `"pattern"`, `"symbol"`, `"alias"`, `"creation"`, `"signature"`, `"application"`, `"member"`, `"pattern-arguments"` |
| `helpers` | `T/resolve.rs:273-274` (`bounded_helper`), whose only caller is `T/source_binding.rs:1101` with key `"admission"` |

**Read sites in `R/`.**

| File:line | Read |
|---|---|
| `R/resolved_graph/build.rs:224` | `root.is_empty()` and `in_task.is_empty()`; otherwise `E_INTERNAL` "graph construction escaped the scheduler" (`:226-230`) |
| `R/resolved_graph/build.rs:267` | whole value cloned into `Data.audit` |
| `R/resolved_graph/mod.rs:27`, `:151`, `:252` | import; field `audit: RouteAudit` of `Data` (which derives `Debug`, `:140-141`); `pub fn route_audit(&self) -> &RouteAudit` |
| `R/resolved_graph/import.rs:620` | `audit: RouteAudit::default()` for an imported graph |
| `R/application.rs:404-405` | in-file test asserts `root` and `in_task` empty |
| `T/guard_proofs.rs:739`, `T/retained_requirements.rs:99`, `T/retained_support_composition/exact.rs:606-607`, `RS/source_uses/scalar.rs:607-608` | in-file tests assert `root` and `in_task` empty |

**Read sites in `native/parser`.** `P/resolved_graph.rs:525-532`: `self.inner.route_audit()`, then `set_item("root", &audit.root)`, `("in_task", &audit.in_task)`, `("scheduler", &audit.scheduler)`, `("helpers", &audit.helpers)`.

**Read sites in `native/resolver/tests`** (regex over field accesses; 134 in 20 files): `root` 56, `in_task` 61, `scheduler` 17, `helpers` 0.

| File | `root` lines | `in_task` lines | `scheduler` lines |
|---|---|---|---|
| `support/mod.rs` | 212, 214 | 217, 219 | 208 (`get("entry")`, compared with `counters.retained_runs`) |
| `support/graph_golden.rs` | 25, 53, 81 | 30, 54, 82 | 36 (`get("entry") > 0`), 80 (`is_empty()` on an imported graph) |
| `resolved_graph.rs` | 58, 184, 249 | 59, 185, 250 | 60 (`["entry"] > 0`), 61 (`["symbol"] > 0`), 187 (`values().sum()`), 248, 323, 429, 462 (`is_empty()`) |
| `resolved_graph_oneof.rs` | 80 | 81 | 82 |
| `resolved_graph_rules_probe.rs` | 97 | 98 | 99 |
| `resolved_graph_direct_rules_probe.rs` | 24 | 25 | 26 |
| `route_audit.rs` | 17, 19, 41 | 22, 24, 42 | 26, 27, 37 (`scheduler == cold` after warm repeats) |
| `scheduler_variadics.rs` | 43, 103, 126, 174, 189, 199, 234, 253, 510, 583, 647 | 44, 104, 127, 175, 190, 200, 235, 254, 511, 584, 648 | 57 (`get(node) > 0` for a list of node names, `:50-62`) |
| `scheduler_growth.rs` | 133, 178, 271, 360, 394, 483, 534 | 134, 179, 272, 361, 395, 484, 535 | |
| `scheduler_aliases.rs` | 25, 53, 71, 112, 138 | 26, 54, 72, 113, 139 | |
| `scheduler_components.rs` | 20, 44, 82, 153, 185 | 21, 45, 83, 154, 186 | |
| `review_closeout.rs` | 32, 68, 81, 104, 222 | 33, 68, 81, 105, 223 | |
| `variadic_closeout.rs` | 44, 165, 196 | 45, 166, 197 | |
| `retained_member_values.rs` | 117, 306 | 121, 307 | |
| `g6au_nested_supports_resources.rs` | 180, 296 | 181, 297 | |
| `g6au_decisions.rs` | 22 | 23 | |
| `library_entry.rs` | 19 | 20 | |
| `retained_argument_values.rs` | | 51, 169, 171 | |
| `retained_formal_members.rs` | | 316 | |
| `retained_written_constructors.rs` | | 52 | |

**Read sites in Python tests.** `tests/test_resolved_graph_native.py:161` (`graph.route_audit()["scheduler"]`, used only as a sub-test label, for a live and an imported graph), `:230-233` (live graph: `root == {}`, `in_task == {}`, `scheduler["entry"] > 0`), `:238` (`route_audit()` equal to the earlier value after three observations), `:240` (imported graph: every value of the dict is falsy).

**Minimum the product must keep for `native/parser` and the Python test to compile and pass unchanged.**

1. A type returned by reference from `ResolvedGraph::route_audit()` (`R/resolved_graph/mod.rs:252`) with four public fields named `root`, `in_task`, `scheduler`, `helpers`, each of a type whose reference converts to a Python mapping in `PyDict::set_item` (today `BTreeMap<&'static str, u64>`; `P/resolved_graph.rs:528-531`).
2. For `resolved_graph/**` to stay unedited: that type named `RouteAudit`, importable as `crate::templates::RouteAudit` (`mod.rs:27`), implementing `Clone` (`build.rs:267`), `Default` (`import.rs:620`) and `Debug` (`Data` derives `Debug`, `mod.rs:140-153`); and a `route_audit` field on the session with `root` and `in_task` supporting `is_empty()` (`build.rs:224`).
3. Behaviour: on a live resolve, `root` and `in_task` stay empty and `scheduler` contains key `"entry"` with a value above zero (`test_resolved_graph_native.py:231-233`); on an imported graph all four maps are empty (`:240`, satisfied by `import.rs:620`).
4. Nothing in `native/parser` or `tests/*.py` asserts on `helpers` content or on any `scheduler` key other than `"entry"`. The other keys (`"symbol"`, the node names at `scheduler_variadics.rs:50-62`, `scheduler == cold`) are read only by `native/resolver/tests`, which the draft lists as may-change.

---

## (4) Import graph and an acyclic crate assignment

### 4a. Module-level dependencies

All 59 files under `R/` outside `resolved_graph/` and outside `T/retained_*` and `RS/**`. Notation: `module@lines` (first four lines; `+` means more). `declarations::X` is shown at sub-module level for `model`, `kinds`, `files`, `references`; `templates::X` at sub-module level.

| File | Lines | `crate::` | `super::` (named) | `use super::*` |
|---|---|---|---|---|
| `application.rs` | 482 | cst@3,316; declarations::files@4; declarations::kinds@5; declarations::model@6; templates@7; declarations@374; stack@378,458 | - | super::*@373 |
| `cst.rs` | 167 | - (only `garns_syntax`, `cst.rs:9`) | - | - |
| `declarations/collect.rs` | 256 | cst@13; intern@14 | super::files@7; super::kinds@8; super::model@9; super::references@10; super::syntax@11; super::{Core,File,LinkState}@12 | - |
| `declarations/files.rs` | 190 | intern@25 | super::model@24; super::{file_name,import_key,key}@149 | - |
| `declarations/kinds.rs` | 186 | - | - | - |
| `declarations/link.rs` | 209 | stack@20,47; intern@164 | super::files@11; super::kinds@12; super::model@13; super::syntax@14; super::{Core,LinkState}@15 | - |
| `declarations/mod.rs` | 328 | cst@30; intern@31,234,254 | - | - |
| `declarations/model.rs` | 391 | cst@17; intern@18 | super::kinds@16 | - |
| `declarations/packs.rs` | 423 | cst@32; intern@33 | super::kinds@28; super::model@29; super::syntax@30; super::Core@31 | - |
| `declarations/parity.rs` | 172 | intern@12; stack@32 | super::model@9; super::Core@10; super::LinkState@11 | - |
| `declarations/references.rs` | 163 | cst@7,105,108,108 | - | - |
| `declarations/specializations.rs` | 151 | cst@7; intern@13,37 | super::kinds@4; super::syntax@5; super::{Core,model::*}@6 | - |
| `declarations/syntax.rs` | 425 | cst@12 | super::kinds@9; super::model@10; super::references@11 | - |
| `intern.rs` | 50 | - | - | - |
| `lib.rs` | 16 | - | - | - |
| `packs.rs` | 1030 | intern@19 | super::Packs@719; super::Concat@824; super::PackWork@918; super::Slice@965 (test module) | - |
| `prototype.rs` | 826 | cst@23; intern@24; packs@25; stack@708,740,790,808 | - | - |
| `stack.rs` | 113 | - | - | super::*@87 (test module) |
| `templates/admission.rs` | 160 | cst@5; declarations::kinds@6; declarations::model@7 | super::resolve@3 | super::*@4 |
| `templates/binder.rs` | 167 | declarations::model@5; intern@6 | - | super::*@4 |
| `templates/binding.rs` | 495 | declarations::model@4; intern@5 | super::model@3; super::binder@259,261 | - |
| `templates/capture_uses.rs` | 45 | declarations::model@5 | super::matching@3 | super::*@4 |
| `templates/conditions.rs` | 42 | cst@5; declarations::model@6 | super::resolve@3 | super::*@4 |
| `templates/constants.rs` | 203 | declarations::model@5,63 | super::resolve@3,71 | super::*@4 |
| `templates/constructor_uses.rs` | 42 | declarations::kinds@15; declarations::model@16; cst@37 | - | super::*@14 |
| `templates/execution.rs` | 565 | intern@11 | (`mod graph;`@9; `include!("execution/tests.rs")`@564) | - |
| `templates/execution/graph.rs` | 218 | - | super::classify@127 (test module) | - |
| `templates/execution/tests.rs` | 740 | - | - | super::*@1 |
| `templates/expansion_uses.rs` | 118 | declarations::model@5; templates::reference_uses@6 | super::reference_uses@2; super::uses@3 | super::*@4 |
| `templates/failed_uses.rs` | 32 | cst@4 | - | super::*@3 |
| `templates/family_uses.rs` | 5 | - | - | super::*@3 |
| `templates/guard_pack_projection.rs` | 260 | - | super::guard_projection@3; super::uses@4,49 | super::*@5 |
| `templates/guard_projection.rs` | 423 | declarations::model@7,169; intern@8 | super::guard_proofs@3; super::reference_uses@4; super::uses@5 | super::*@6 |
| `templates/guard_proofs.rs` | 792 | declarations::model@8; intern@9; stack@656,738; declarations@662,739; cst@739 | super::guard_pack_projection@3; super::guard_projection@4; super::recipe_sets@5; super::uses@6,92; super::retained_support_composition@74; super::super::uses@745,746,759 | super::*@7, @653 |
| `templates/index_uses.rs` | 154 | declarations::model@7; templates::reference_uses@8 | super::reference_uses@3; super::rules@4; super::uses@5 | super::*@6 |
| `templates/indexing.rs` | 93 | - | - | super::*@3 |
| `templates/matching.rs` | 1110 | declarations::model@11,913,954,988+; intern@12 | super::guard_projection@8; super::guard_proofs@9; super::model@10; super::rules@379 | - |
| `templates/mod.rs` | 56 | - | - | - |
| `templates/model.rs` | 1038 | declarations::model@4; intern@5; packs@6,718,753,791+ | super::Segment@145; super::semantic@530,582; super::Signature@542,953,987; super::binding@544,962,968,972+; super::Slot@962,963 | - |
| `templates/pack_builtin_uses.rs` | 108 | declarations::model@8; templates::reference_uses@9 | super::expansion_uses@3; super::indexing@4; super::reference_uses@5; super::uses@6 | super::*@7 |
| `templates/parity.rs` | 558 | cst@10; declarations@11; intern@15; stack@44 | super::capture_uses@5; super::guard_projection@6; super::guard_proofs@7; super::matching@8; super::retained_selection@196 | super::*@9 |
| `templates/parity/historical.rs` | 367 | cst@11,261; declarations::kinds@12; declarations::model@13; declarations::references@14; templates::retained_selection@66,76 | super::super::resolve@62 | super::*@10 |
| `templates/parity/retained.rs` | 500 | declarations::model@8; templates::retained_candidate@9; templates::retained_requirements@12; templates::retained_selection@15 | - | super::*@7 |
| `templates/parity/retained/concepts.rs` | 95 | - | - | super::*@3 |
| `templates/parity/retained/metrics.rs` | 58 | declarations::model@3 | - | super::*@2 |
| `templates/parity/retained/recipes.rs` | 175 | templates::guard_proofs@5; templates::recipe_sets@6; templates@133,145 | super::super::offset@152 | super::*@4 |
| `templates/parity/retained/supports.rs` | 43 | templates::retained_support@4; templates::retained_support_records@5 | - | super::*@3 |
| `templates/recipe_sets.rs` | 242 | intern@5 | super::guard_proofs@4 | - |
| `templates/reference_uses.rs` | 36 | cst@5; declarations::model@6 | super::uses@3; super::zip_failures@18 | super::*@4 |
| `templates/resolve.rs` | 547 | cst@6; declarations@7; declarations::kinds@8; declarations::model@9,320; declarations::references@10; intern@11,72,219 | super::retained_expression_plan@43; super::guard_proofs@44,45,53,210; super::retained_values@50,74; super::capture_uses@55; super::retained_selection@58,93,96,100+; super::zip_failures@98 | super::*@5 |
| `templates/rules.rs` | 500 | - | super::Failure@4; super::guard_proofs@5; super::super::TermId@240; super::super::uses@241 | super::*@242 |
| `templates/semantic.rs` | 105 | intern@5; packs@6,44,47,98 | - | super::*@4 |
| `templates/source_binding.rs` | 1184 | declarations::model@8; intern@9; templates::reference_uses@10; declarations::kinds@1083,1084,1085,1086+ | super::binder@3,882; super::reference_uses@4,17,379,618+; super::resolve@5; super::uses@6,211; super::expansion_uses@413,462 | super::*@7 |
| `templates/specializations.rs` | 266 | cst@6; declarations::kinds@7; declarations::model@8; intern@9 | super::resolve@4; super::retained_selection@32 | super::*@5 |
| `templates/uses.rs` | 1151 | declarations::model@4,1017; intern@5; packs@6,752,799; templates@1018 | super::{Failure,Result,Store,TermId}@3; super::model@126,156; super::rules@405,1007 | super::*@1016 |
| `templates/value_uses.rs` | 164 | declarations::model@6; templates::reference_uses@7; declarations@107; stack@112 | super::reference_uses@3; super::uses@4; super::retained_selection@42 | super::*@5, @106 |
| `templates/zip_failures.rs` | 294 | intern@8; declarations::model@39 | super::guard_projection@3; super::guard_proofs@4; super::reference_uses@5; super::uses@6 | super::*@7 |
| `templates/zip_failures/required.rs` | 163 | templates@6,140 | - | super::*@3 |
| `templates/zip_failures/tests.rs` | 359 | declarations::model@8; stack@12; declarations@18; cst@245 | super::super::guard_projection@1; super::super::reference_uses@2 | super::*@3 |

**Totals and directions that decide the layout.**

- `declarations/**` (11 files, 2,894 lines) uses exactly three crate modules: `crate::intern` (11 sites in 8 files: `collect.rs:14`, `files.rs:25`, `link.rs:164`, `mod.rs:31,234,254`, `model.rs:18`, `packs.rs:33`, `parity.rs:12`, `specializations.rs:13,37`), `crate::stack` (3 sites in 2 files: `link.rs:20,47`, `parity.rs:32`), `crate::cst` (10 sites in 7 files: `collect.rs:13`, `mod.rs:30`, `model.rs:17`, `packs.rs:32`, `references.rs:7,105,108,108`, `specializations.rs:7`, `syntax.rs:12`). 24 `crate::` sites in all. It uses no `crate::packs`, no `crate::templates`, no `garns_values`. External crates: `garns_syntax` and `serde_json` (`parity.rs:7,134-135,154-155`; `syntax.rs:367`).
- The nine carried files under `T/` use `crate::intern`, `crate::packs`, `crate::declarations::model` and `std` only. None uses `crate::cst`, `crate::stack`, `garns_syntax`, `garns_values`, `serde` or `xxhash`.
- `crate::packs` is used by four files: `prototype.rs:25`, `T/model.rs:6`, `T/semantic.rs:6`, `T/uses.rs:6`.
- `crate::cst` is used by 38 files in `R/`: 7 in `declarations/`, `application.rs`, `prototype.rs`, 2 in `resolved_graph/`, 27 in `T/`. Six test files import `garns_resolver::cst::after_token`.
- `prototype.rs` uses `crate::{cst, intern, packs, stack}` and `garns_syntax`; nothing from `declarations` or `templates`.
- Within the carried `T/` files there are mutual references (`model.rs` ↔ `binding.rs` ↔ `binder.rs`, `model.rs` → `semantic.rs` → `model.rs`, `matching.rs` → `binding.rs` via `self.satisfies` at `matching.rs:370`). They must share one crate.

### 4b. Where `intern.rs`, `stack.rs`, `cst.rs`, `packs.rs` must live

| File | Constraint | Evidence |
|---|---|---|
| `intern.rs` (50) | In `garns_decl` or a crate below it. No dependencies of its own. | `declarations/**` imports it at 11 sites; `intern.rs` has no `crate::` path. All items `pub` (`intern.rs:10,12,16,29,39,43,47`). |
| `stack.rs` (113) | In `garns_decl` or below it. | `declarations/link.rs:20,47`, `declarations/parity.rs:32`; no `crate::` path; all items `pub` (`stack.rs:26,29,33,40,48,69`). |
| `cst.rs` (167) | In `garns_decl` or below it. Depends on `garns_syntax` only. | 10 sites in 7 `declarations` files; `cst.rs:9`. All items `pub`. |
| `packs.rs` (1,030) | In the same crate as `T/model.rs` and `T/semantic.rs` if it is to move with no edit. It need not be below `garns_decl`. | `pub(crate) enum PackNode` (`packs.rs:74`) and `pub(crate) fn node` (`packs.rs:275`) are used at `T/model.rs:718-723,753` and `T/semantic.rs:43-47`. It needs `crate::intern` (`packs.rs:19`). `declarations/**` never names `crate::packs`. |

`declarations/packs.rs` (423 lines) is not the pack store. It is the private module `mod packs` of `declarations` (`declarations/mod.rs:21`): declaration-time pack rules implemented on `Core` (`declarations/packs.rs:109-111`), importing only `crate::cst` and `crate::intern` (`:32-33`). It moves with `declarations/`.

`declarations/parity.rs` (172 lines) defines `Linked` (`:18`), `link_documents` (`:30`), `link_program` (`:50`), `core_dump` (`:64`), re-exported at `declarations/mod.rs:35`. Users: `P/prototype.rs:198`, `examples/core_parity.rs:3`, `tests/declarations.rs:7`, `tests/import_paths.rs:2`, `tests/packs.rs:3`. It contains the banned lint word in its file name, module name (`mod.rs:22`) and doc comment (`parity.rs:1`).

### 4c. `declarations/` cannot move to another crate with no edit at all

`declarations/` has 14 `pub(crate)` sites. Each named item below is used at c9255ad by a file outside `declarations/`; after a move to a different crate those uses do not compile unless the visibility is widened (or the user is edited).

| `pub(crate)` item | Site | Users outside `declarations/` |
|---|---|---|
| `mod references` | `declarations/mod.rs:23` | product: `R/resolved_graph/build/application.rs:299,312`; engine: `T/resolve.rs:10`, `T/parity/historical.rs:14`, 28 more sites in `T/` |
| `Core::grammar()` | `mod.rs:113` | product: 18 sites (`application.rs:102,158,176,182,225,235`; `build.rs:330,351,372,624,762`; `build/application.rs:36,102,163`, ...); engine: 64 sites |
| `Core::parser()` | `mod.rs:117` | engine: `T/resolve.rs:185,186`, `T/retained_value_eval.rs:372`, `RS/source_uses/scalar.rs:461`, `RS/source_uses/description.rs:327` |
| `Core::intrinsic()` | `mod.rs:121` | engine: 11 sites (`T/constants.rs:48,54,121,132`, ...) |
| `Core::scope_file()` | `mod.rs:293` | product: `build.rs:735,849`, `roots.rs:20`, `build/application.rs:63,323,552,566`; engine: 5 sites |
| `Core::note()` | `mod.rs:302` | product: `application.rs:28`; engine: `T/parity.rs:98`, `T/specializations.rs:179,180` |
| `Core::specialization_sources()` | `declarations/specializations.rs:12` | engine: `T/specializations.rs:17`, `RS/source_registration.rs:37` |
| `Core::collect_specialization()` | `declarations/specializations.rs:59` | engine: `T/specializations.rs:78` |
| `references::Step` | `declarations/references.rs:63` | product: `build/application.rs:312`; engine |
| `references::Spine` | `references.rs:70` | engine: `T/retained_eligibility.rs:205`, `RS/source_index.rs:5`, ... |
| `references::spine()` | `references.rs:78` | product: `build/application.rs:299`; engine |
| `references::ShapeError` | `references.rs:10` | no user names it outside `declarations/`; it is the error type in the signature of `spine` |
| `Diagnostic.source_node` | `declarations/model.rs:293` | product builds `Diagnostic { .. source_node, cycle_origin }` literals at `application.rs:29-38` and three more (`:56,:81,:317`), `build/application.rs:320-329`; engine: 18 sites |
| `Diagnostic.cycle_origin` | `declarations/model.rs:297` | product: `application.rs:37,57,82`, `build/application.rs:328`; engine: 15 sites |

These are visibility edits only; no `crate::` path inside `declarations/` changes. The same applies to `packs.rs:74,275` if `packs.rs` leaves the crate that holds the old engine before cutover (old-engine users: `T/uses.rs:799`, `T/model.rs:718,753`, `T/semantic.rs:44,47`).

### 4d. Proposal: an acyclic assignment (derived from 4a to 4c; not built)

Every file of `R/` outside `resolved_graph/` is assigned to exactly one crate.

| Crate | Files from c9255ad | Lines | Depends on |
|---|---|---|---|
| `garns_decl` | `cst.rs`, `intern.rs`, `stack.rs`, `declarations/{collect,files,kinds,link,mod,model,packs,parity,references,specializations,syntax}.rs`, at the same crate-relative paths | 167 + 50 + 113 + 2,894 = 3,224 | `garns_syntax`, `serde_json` |
| `garns_kernel` | `packs.rs`; `templates/{execution.rs, execution/graph.rs, execution/tests.rs, recipe_sets.rs, semantic.rs, model.rs, matching.rs, binding.rs, binder.rs}` | 1,030 + 4,680 = 5,710 | `garns_decl` |
| `garns_engine` | none as code (new) | 0 | `garns_kernel`, `garns_decl`, `garns_values`, `garns_syntax` |
| `garns_resolver` | `lib.rs`, `application.rs`, `prototype.rs`, `resolved_graph/**`; and until cutover every remaining file of `templates/**` (old engine) | 16 + 482 + 826 + `resolved_graph/**` | all of the above, `garns_values`, `serde`, `serde_json`, `xxhash-rust` |
| `garns_resolver_oracle` | whole-crate copy | - | as `garns_resolver` at c9255ad |

Direction: `garns_syntax` ← `garns_decl` ← `garns_kernel` ← `garns_engine` ← `garns_resolver`; `garns_values` (which depends on `garns_syntax`, `native/values/Cargo.toml`) is needed from the engine upward, not by `garns_decl` or the carried kernel files. No arrow points down: `declarations/**` names nothing in the kernel files, and the kernel files name only `crate::intern`, `crate::packs`, `crate::declarations::model`.

A variant with a separate base crate holding `cst.rs`, `intern.rs`, `stack.rs` below `garns_decl` gives the same graph; `garns_decl`'s root would then re-export the three modules.

**Root declarations that keep every `crate::` path in the moved files unedited.**

- `garns_decl` root: `pub mod cst; pub mod intern; pub mod stack; pub mod declarations;` (mirrors `R/lib.rs:7,8,11,12`).
- `garns_kernel` root: `pub use garns_decl::{declarations, intern};` (for `crate::declarations::model::..` at `T/model.rs:4`, `T/matching.rs:11`, `T/binding.rs:4`, `T/binder.rs:5` and `crate::intern::..` at `packs.rs:19`, `T/execution.rs:11`, `T/recipe_sets.rs:5`, `T/semantic.rs:5`, `T/model.rs:5`, `T/matching.rs:12`, `T/binding.rs:5`, `T/binder.rs:6`); `pub mod packs;`; and a parent module for the nine files that provides what `T/mod.rs:52-54` provides today (`pub use binding::{ArgumentList, Binding, Expansion, Formal, PackIndex, Segment, Signature, Slot}; pub use matching::{..}; pub use model::*;`), because `binder.rs:4` and `semantic.rs:4` are `use super::*` and `model.rs` names `super::Segment` (`:145`), `super::Signature` (`:542,953,987`), `super::Slot` (`:962-963`).
- `garns_resolver` root, to keep every external path of section 1 and the product files' `crate::` paths valid: `pub use garns_decl::{cst, declarations, intern, stack}; pub use garns_kernel::packs; pub mod prototype; pub mod templates; pub mod resolved_graph; pub(crate) mod application;`. `prototype.rs:23-25,708,740,790,808`, `application.rs:3-6,316,374,378,458` and `resolved_graph/build.rs:5-9,89` then resolve through the re-exports. `prototype.rs` uses only `pub` methods of `Packs` (`pack`, `sub`, `len`, `elements`, `comparisons`, `array`, `array_count`, `count`, `layout`; `prototype.rs:554-773`).

**What native/parser needs from `garns_resolver` after the split** (complete): `garns_resolver::prototype::{resolve, Outcome, Term}`, `garns_resolver::stack::{guard, reservation}`, `garns_resolver::declarations::core_dump`, `garns_resolver::resolved_graph::*` as listed in 1a including `route_audit()`. `garns_resolver::intern` and `garns_resolver::packs` are not named by the parser; they are needed by the kept `prototype.rs` through `crate::` paths, and `garns_resolver::intern::map` by `tests/templates.rs:3`.

---

## (5) Files the draft carries "as code" (section 2.8)

Sum check: 50 + 113 + 1,030 + 565 + 218 + 740 + 242 + 105 + 1,038 + 1,110 + 495 + 167 = 5,873.

Diagnostic construction from a code string, all twelve files: 19 `Failure::new("E_..", ..)` sites (`model.rs` 2, `binding.rs` 15, `binder.rs` 2) over 14 distinct codes, plus 2 formatted `"E_INTERNAL: .."` strings in `stack.rs`. `Failure` is `pub struct Failure { pub code: &'static str, pub message: String }` (`T/model.rs:508-512`, `new` at `:515`).

| File | Lines | Real imports | Code-string diagnostics | Types from files not carried | In-file tests | Functions over 120 lines | Words `retained` / `legacy` / `parity` / `v2` (case-insensitive) | Other lint-relevant |
|---|---|---|---|---|---|---|---|---|
| `intern.rs` | 50 | `std` only (`:7-8`) | 0 | none | 0 | none | none | - |
| `stack.rs` | 113 | `std` only | 2 message strings `"E_INTERNAL: .."` (`:57`, `:82`); no `Failure` | none | 2 (`:89`, `:103`); assert on returned message text (`:93,95,97,100,108-111`) | none | none | `as *const u8 as usize` at `:35` (stack position, not a key); `use super::*` at `:87` |
| `packs.rs` | 1,030 | `crate::intern::{Map, map}` (`:19`), `std::cell::Cell` (`:20`) | 0 | none | 8 in `mod tests` (`:715-1030`; names at `:721,735,747,755,850,941,958,985`); assert on pack identity, `elements`, `comparisons` and `work()` counts (`:744,814,948,968,1019`) | none (largest `equivalent_nodes` 75, `:381-455`) | none | 1,030 lines; 6 `unreachable!()` (`:303,309,325,332,340,347`); `pub(crate)` at `:74,108,275` |
| `T/execution.rs` | 565 | `mod graph;` (`:9`); `crate::intern::{Map, map}` (`:11`); `std` (`:12-18`) | 0 | none | 0 of its own; includes `execution/tests.rs` (`:562-565`) | none (largest `run_closed_selective` 68, `:492-559`) | `retained`: 1 (`:1`, "Retained, local futures") | all 22 API items are `pub(super)` (`:20,24,30,38,44,59,152,164,176,180,299,305,312,351,371,374,377,380,395,422,478,492`) |
| `T/execution/graph.rs` | 218 | none at module level | 0 | none | 4 (`:129,143,152,169`); assert on `classify` output | none (`classify` is 105 lines, `:19-123`) | none | `pub(super)` at `:5,19` |
| `T/execution/tests.rs` | 740 | `use super::*` (`:1`), `std::cell::Cell` (`:2`) | 0 (it has its own local `enum Failure`, `:21-29`) | none | 21 (`:214-710`); assert on `runtime.result(..)`, `metrics()` (`unique_tasks`, `completed_tasks`, `polls`, `stall_passes`, `stall_graph_visits`), `lifecycle()` and drop counts | **`fixture`, 126 lines (`:71-196`)** | `retained`: 1 (`:736`, comment) | `use super::*` at `:1` |
| `T/recipe_sets.rs` | 242 | **`super::guard_proofs::Facet` (`:4`)**; `crate::intern::Interner` (`:5`) | 0 | **`Facet`** at `:4,19,25-30` (`Atom { path: u32, facet: Facet }`, `:17-20`; the key packs the six facets into 3 bits, `:23-33`). `Facet` is defined at `T/guard_proofs.rs:11-19` (six variants) | 0 | none | none | 16 `pub(super)` items (`:8,11,17,37,50,59,64,80,85,89,103,137,172,200,223,227`); 1 `unreachable!` (`:168`) |
| `T/semantic.rs` | 105 | `use super::*` (`:4`; uses `Term`, `TermId`, `PackId`, `Category` from `model.rs`); `crate::intern::Interner` (`:5`); `crate::packs::{Packs, PackNode, PackWork}` (`:6,44,47,98`) | 0 | none | 0 | none | none | `pub(super) struct Semantics` (`:19`); `Key::Member(u32, String)` (`:14`) clones `Term::Member.name` (`:89-90`) |
| `T/model.rs` | 1,038 | `crate::declarations::model::{Id, SymbolId}` (`:4`); `crate::intern::{Interner, Map, map}` (`:5`); `crate::packs::Packs` (`:6`, also `:718,753,791,794`); `std::cell` (`:7`); `super::Segment` (`:145`), `super::semantic::Semantics` (`:530,582`), `super::Signature` (`:542,953,987`), `super::binding::{SlotProof, ConstraintProof}` (`:544,962,968,972,973`), `super::Slot` (`:962-963`) | 2: `"E_USAGE"` (`:557-558`), `"E_ALIAS_LIMIT"` (`:1028-1029`) | none (all `super::` names are in carried files) | 0 | none (largest `intern` 72, `:604-675`) | `retained`: 60 occurrences: 53 `pub retained_*` counter fields (`:408-493`), `fn retained` (`:249`) and its call (`:913`), comments (`:200,248,442,444,911`) | 1,038 lines; 3 `unreachable!` (`:295,300,374`); `Counters` struct with 102 fields (`:383-504`), field `:546`, init `:595`, 8 increment sites (`:606,711,720,875,885-886,906-907,926,1026`); `pub(super)` at `:12,204,240,249,255,337,542,544,545,551,751,760,764,767,1025`; `pub(crate)` at `:939`; `frame(depth)` at `:1025` |
| `T/matching.rs` | 1,110 | **`super::guard_projection::InputPath` (`:8`)**; **`super::guard_proofs::Facet` (`:9`)**; `super::model::*` (`:10`); `crate::declarations::model::SymbolId` (`:11`; tests add `Id` at `:913,954,988,1046,1091`); `crate::intern::{Interner, Map, map}` (`:12`); **`super::rules::family_signature_non_match` (`:379`)** | 0 constructed; 1 compared: `:379` branches on `error.code` through `rules.rs:226-228` (list `["E_FAMILY_SIGNATURE"]`, `rules.rs:119`); 1 test assertion on a code (`:1105`) | **`InputPath`**: production `:8,124,149,162,163,164,219,327,426,428,467,586`; tests `:948,982,1028,1041`. **`Facet`**: production `:9,106,173,294,320,356,368,375,380,465,472,488,496,498,500,525,559`; tests `:947,981`. **`rules::`**: `:379`. `InputPath` is defined at `T/guard_projection.rs:10-21` | 5 bare `#[test]` functions outside any test module (`:911,952,986,1044,1089`), all named `recorded_*`; each calls `deduce_recorded` and asserts on `MatchRecord` (`reason`, `causes`, `captures`, `deferred`, `replay`), `Facet`, `InputPath`, and `counters.pattern_steps` | **`match_at`, 209 lines (`:304-512`)** | substring `retained` once (`:1090`, test name); no whole-word hit | 1,110 lines; counters at `:313,610,809` (production) and `:934,936,937,949,1064,1066,1067,1073` (tests); 7 `depth: usize` parameters (`:310,521,553,658,768,803,895`); `self.frame(depth)` at `:312,555,663,808`; `pub(super)` at `:76,104,115,214,643,787` |
| `T/binding.rs` | 495 | `super::model::*` (`:3`); `crate::declarations::model::SymbolId` (`:4`); `crate::intern::{Map, map}` (`:5`); `super::binder::{bind_concrete, FormedBinding}` (`:259,261`) | 15: `E_DUPLICATE` (`:55`), `E_PACK_MULTIPLE` (`:59-60`), `E_PACK_POSITION` (`:66-67`), `E_FAMILY_ARGUMENT_KIND` (`:141-142`, `:190-191`), `E_ARGUMENT_KIND` (`:153-154`, `:163-164`), `E_PACK_UNEXPANDED` (`:169-170`), `E_CONSTANT_UNSUPPORTED` (`:214-215`), `E_ARITY` (`:251-252`), `E_FAMILY_SIGNATURE` (`:287-288`), `E_EXPANSION_NOT_PACK` (`:409-410`), `E_PACK_LENGTH_MISMATCH` (`:416-417`), `E_PACK_INDEX` (`:460`, `:461-462`) | none | 0 | none (largest `admit` 98, `:125-222`) | none | counters at `:448,491`; 1 `unreachable!()` (`:482`); `pub(super)` at `:33,39`; `frame(depth)` at `:280` |
| `T/binder.rs` | 167 | `use super::*` (`:4`; uses `Store`, `Failure`, `Formal`, `TermId`, `Signature`, `Binding`, `Slot`, `PackId`, `Term`, `Result`); `crate::declarations::model::SymbolId` (`:5`); `crate::intern::{Map, map}` (`:6`) | 2: `E_ARITY` (`:60`, `:103-104`) | none | 0 | none | none | counters at `:113`; 9 `pub(super)` items (`:8,29,40,48,53,70,85,121,130`) |

**Callers that decide what "test-only paths" means in `binding.rs` / `binder.rs`.**

- `Store::bind` has one production caller, `RS/source_uses/application/pending.rs:125`, which passes `ArgumentList::Pending`; that returns at `binding.rs:256` before `bind_concrete` (`:259`).
- `bind_begin`, `bind_step`, `bind_finish`, `bind_next_default` are called from `T/source_binding.rs` (one site each; `bind_finish` at `:882`).
- No production call was found for `Store::bind_with` (other than `binding.rs:225`), `Store::expand` (`binding.rs:424`), `Store::pack_element` (`:454`, other than `:478`), `Store::index_expansion` (`:469`), `FormedBinding` (`binder.rs:130-167`). The `expand(` calls in `RS/source_uses/**` are a free function, not the method.
- `tests/templates.rs` calls these directly: `bind()` 7, `expand()` 6, `index_expansion()` 5, `bind_with()` 1, `pack_element()` 1.
- `Store::admit` has production callers (`RS/source_contract.rs`, `RS/source_registration.rs`, `T/source_binding.rs` three sites).

**True edit list for each file to compile in a kernel crate (layout of 4d).**

| File | Edits needed |
|---|---|
| `intern.rs` | None (in `garns_decl` or in the kernel). |
| `stack.rs` | None. |
| `packs.rs` | None if it shares a crate with `model.rs` and `semantic.rs` and the crate root resolves `crate::intern`. If the old engine in another crate still uses it before cutover: widen `:74` and `:275`. |
| `T/execution.rs`, `execution/graph.rs`, `execution/tests.rs` | Keep the three files together (`mod graph;` `:9`, `include!` `:564`). Widen the `pub(super)` items the engine calls (22 + 2 sites). Then the draft's stated changes (session lifetime, abort eviction, edge cost). |
| `T/recipe_sets.rs` | Supply `Facet` in the kernel or replace `Atom.facet` (`:4,19,24-31`). Widen 16 `pub(super)` items. |
| `T/semantic.rs` | Needs the parent re-exports of 4d for `use super::*`. Widen `:19` only if the engine names `Semantics`. Follows `Term::Member` if names are interned (`:14,89-90`). |
| `T/model.rs` | Needs the parent re-exports of 4d. Widen `pub(super)` items the engine or product needs: id inner fields (`:12`), `frame` (`:1025`), `pack_parts`, `pack_layout`, `pack_array_len`, `pack_array_element` (`:751-767`), `signatures`, `signature_proofs`, `signature_shapes`, `categories` (`:542-551`), `creation_sites` (`:939`, used by `build/application.rs:52,506`). Code strings at `:557`, `:1028`. Counters: the struct, field, init and 8 sites. |
| `T/matching.rs` | Supply `InputPath` and `Facet` or remove the recorder (`MatchRecord` `:104-112`, `MatchReason` `:115-121`, `MatchRecorder` `:123-128`, `MatchState::{path, element_path, proof}` `:149-187`, `deduce_recorded` `:214-266`, and every `state.proof(..)` / `state.path(..)` call inside `capture`, `match_at`, `match_elements` and the sequence matcher, `:291-586`). Replace `super::rules::family_signature_non_match(error.code)` (`:379`). Counters at `:313,610,809`. The five in-file tests (`:911-1110`) test only the recorder. |
| `T/binding.rs` | Compiles with `model.rs` and `binder.rs` in the same parent module. 15 code-string sites; counters `:448,491`. |
| `T/binder.rs` | Needs the parent re-exports for `use super::*`. Widen 9 `pub(super)` items for an engine in another crate. 2 code-string sites; counter `:113`. |

Outside the nine files, the old engine has 152 further `counters.` lines in `T/` and 16 further `.frame(` calls (grep), so an edited kernel `Store` cannot serve the unedited old engine.

---

## (6) Manifests, lock file, wheel build, examples

- `native/Cargo.toml:6-8`: `[workspace] resolver = "3"`, `members = ["syntax", "resolver", "parser", "values"]` (explicit list). `[workspace.package] version = "0.1.0"`, `edition = "2024"` (`:10-12`). `[profile.release] debug = false` (`:14-15`).
- `native/resolver/Cargo.toml` (13 lines): package `garns_resolver`, `rust-version = "1.96"`; dependencies `garns_syntax`, `garns_values` (paths), `serde_json = "1"`, `serde` with `derive`, `xxhash-rust 0.8.18` with `xxh3` (`:8-13`). No `[dev-dependencies]`, no `[[example]]`, no `[[test]]`, no `[features]`.
- `native/parser/Cargo.toml`: package `garns-native-parser`; dependencies `garns_syntax`, `garns_resolver = { path = "../resolver" }` (`:9`), `serde`, `serde_json`, `pyo3 0.27` (`extension-module`, `abi3-py310`), `sha2`; `[lib] name = "_garns_native"`, `crate-type = ["cdylib"]` (`:16-18`).
- `native/values/Cargo.toml`: depends on `garns_syntax`, `num-bigint`, `serde_json`. `native/syntax/Cargo.toml`: `fancy-regex`, `serde`, `serde_json`.
- `native/Cargo.lock` is tracked at c9255ad (`git ls-tree c9255ad` lists it). Its entries: `garns-native-parser` (`:91-99`), `garns_resolver` (`:103-111`), `garns_syntax` (`:114-120`), `garns_values` (`:123-129`). `native/.gitignore` is `/target/`; `native/parser/.gitignore` is `/target/`, `*.pyd`, `*.so`, `/dist/`.
- Wheel build: `native/parser/README.md:8`: `maturin build --release --locked --manifest-path native/parser/Cargo.toml --interpreter <python> --out native/parser/dist`; install `README.md:9`. `native/parser/pyproject.toml`: `requires = ["maturin>=1.9,<2"]`, `build-backend = "maturin"`, `[tool.maturin] module-name = "_garns_native"`. `README.md:32-34` names `native/Cargo.lock` as pinning native dependencies; `README.md:42`: Rust checks are `cargo test --release` from `native/`; `README.md:58-66` documents `prototype_resolve`, `ResolvedPrototype`, `core_dump` and `garns_resolver::stack` as part of the extension.
- Consequence for new crates: each new workspace member needs an entry in `native/Cargo.toml:8` and new `[[package]]` blocks (and changed dependency lists for `garns_resolver`) in `native/Cargo.lock`; the wheel is built with `--locked`.
- Examples under `native/resolver/examples/` (auto-discovered; no `[[example]]` section):

| Example | Lines | Depends on | After the draft's steps |
|---|---|---|---|
| `core_parity.rs` | 36 | `garns_resolver::declarations::core_dump` (`:3`), `garns_syntax::Parser`, `serde_json` | Needs the `declarations` re-export |
| `gate0.rs` | 117 | `prototype::{resolve, Outcome}` (`:13`), `stack::{reservation, STACK_BYTES_PER_LEVEL}` (`:14`), `garns_syntax::{Failure, Parser}` | Breaks if `prototype.rs` is deleted |
| `resolved_graph.rs` | 23 | `resolved_graph::{RootRequest, resolve_program}` (`:4`), `garns_syntax::Parser` | Unaffected |
| `template_parity.rs` | 13 | `garns_resolver::templates::replay_plain` (`:7`), `serde_json` | Breaks when `T/parity.rs` is deleted |

---

## (7) The 74 in-source unit tests in `native/resolver/src`

Count by `#[test]` attribute: 74, matching `running 74 tests` in `scratchpad/review/test-c9255ad.log:236`. Under `templates::` 54 (the log has 54 lines starting `test templates::`); outside it 20.

| Module (file) | Tests | Subject | Status of the subject under the draft |
|---|---|---|---|
| `application::tests` (`R/application.rs:394,410,424,455`) | 4 | application target selection | Subject kept (product crate). The tests read `store.counters.instances` (`:403,419,477`) and `route_audit.root/in_task` (`:404-405`), which sections 2.8 and S13 remove. The draft gives no disposition. |
| `declarations::files::tests` (`R/declarations/files.rs:151,159,169,176,184`) | 5 | path keys | Carried by move with `garns_decl` |
| `packs::tests` (`R/packs.rs:721-985`) | 8 | pack store | Carried ("packs 8" in the Phase 2 exit) |
| `stack::tests` (`R/stack.rs:89,103`) | 2 | stack guard | Carried; not mentioned in the Phase 2 exit |
| `resolved_graph::text` (`R/resolved_graph/text.rs:398`) | 1 | graph text identities | Kept (product crate) |
| `templates::execution::tests` (`T/execution/tests.rs:214-710`) | 21 | runtime | Carried ("runtime 21") |
| `templates::execution::graph::tests` (`T/execution/graph.rs:129,143,152,169`) | 4 | stall-graph classifier | Carried; not mentioned in the Phase 2 exit |
| `templates::matching` (`T/matching.rs:911,952,986,1044,1089`) | 5 | evidence recorder (`deduce_recorded`, `MatchRecord`) | File carried; the tested part is what section 2.8 "detaches". There is no in-source test of plain matching or ordering; those are in `tests/templates.rs` (17 tests). |
| `templates::rules::tests` (`T/rules.rs:245,342,360,459`) | 4 | classification tables | File in review set (b), ported by reading |
| `templates::guard_proofs::regional_tests` (`T/guard_proofs.rs:654,736,743`) | 3 | recipe/proof model | Set (b), ported; section 2.5 replaces the model |
| `templates::uses::tests` (`T/uses.rs:1141`) | 1 | token evidence | Set (b), ported; section 2.5 replaces the model |
| `templates::zip_failures::tests` (`T/zip_failures/tests.rs:30,114,159,260`) | 4 | zip ownership masks | Set (b), ported; step 1.2 names "8 zip masks" |
| `templates::retained_candidate` (`T/retained_candidate.rs:24,43`) | 2 | candidate reduction | Set (b), ported |
| `templates::retained_value_eval::tests` (`T/retained_value_eval.rs:531`) | 1 | Boolean scheduling | Set (b), ported |
| `templates::retained_support_composition::exact::tests` (`.../exact.rs:369`) | 1 | support composition | Set (b), ported |
| `templates::retained_selection::source_uses::scalar::tests` (`RS/source_uses/scalar.rs:564`) | 1 | scalar walker | Set (b), ported |
| `templates::retained_support::tests` (`T/retained_support/tests.rs:4`) | 1 | support failure boundary | Subject `retained_support.rs` in set (b); the test file itself is in no review set |
| `templates::retained_requirements` (`T/retained_requirements.rs:66`) | 1 | requirement outcome | File in no review set |
| `templates::retained_value_operator::tests` (`T/retained_value_operator.rs:420,460,509,534`) | 4 | operator shim | Review set (c) "keep its 4 tests"; DR-6 keeps the shim; the file is in neither table of section 2.8 |
| `templates::value_uses::tests` (`T/value_uses.rs:110`) | 1 | husk file | Set (c), not carried |

Totals by status: carried or moved as code 40 (5 + 8 + 2 + 21 + 4); carried file whose tested subject is removed 5; kept in the product crate 5 (4 of them depend on removed internals); in files to be ported 17; operator shim 4; unassigned 2; not carried 1. Sum 74.

In-source tests that read `route_audit`: `application.rs:404-405`, `T/guard_proofs.rs:739`, `T/retained_requirements.rs:99`, `.../exact.rs:606-607`, `RS/source_uses/scalar.rs:607-608`.

---

## (8) Line accounting: every file of `templates/**` plus `packs.rs`, `intern.rs`, `stack.rs`

Basis for each row:

- **A** = carried as code per draft section 2.8.
- **B** = review "engine-adjudication" section 4 set (b) (`Findings.md:2836-2852`), minus the four files the skeptic moved to the kernel (`Findings.md:2931, 2966`).
- **C** = review set (c) (`Findings.md:2854-2863`), including the nine small `*_uses.rs` husks.
- **U** = in no review set (the skeptic's "about 1,360 lines", `Findings.md:2930`). The category shown for U rows is my placement, by the file each one serves; it is not in the review.

| File | Lines | Category | Basis |
|---|---|---|---|
| `intern.rs` | 50 | carried as code | A |
| `stack.rs` | 113 | carried as code | A |
| `packs.rs` | 1,030 | carried as code | A |
| `templates/execution.rs` | 565 | carried as code | A |
| `templates/execution/graph.rs` | 218 | carried as code | A |
| `templates/execution/tests.rs` | 740 | carried as code | A |
| `templates/recipe_sets.rs` | 242 | carried as code | A |
| `templates/semantic.rs` | 105 | carried as code | A |
| `templates/model.rs` | 1,038 | carried as code | A (review set (b); moved by the skeptic) |
| `templates/matching.rs` | 1,110 | carried as code | A (same) |
| `templates/binding.rs` | 495 | carried as code | A (same) |
| `templates/binder.rs` | 167 | carried as code | A (same) |
| **Subtotal carried** | **5,873** | | 12 files |
| `templates/admission.rs` | 160 | ported by reading | B |
| `templates/specializations.rs` | 266 | ported by reading | B |
| `templates/rules.rs` | 500 | ported by reading | B |
| `templates/zip_failures.rs` | 294 | ported by reading | B |
| `templates/zip_failures/required.rs` | 163 | ported by reading | B |
| `templates/zip_failures/tests.rs` | 359 | ported by reading | B |
| `templates/source_binding.rs` | 1,184 | ported by reading | B |
| `templates/uses.rs` | 1,151 | ported by reading | B |
| `templates/guard_proofs.rs` | 792 | ported by reading | B |
| `templates/retained_candidate.rs` | 821 | ported by reading | B |
| `templates/retained_value_eval.rs` | 571 | ported by reading | B |
| `templates/retained_value_frames.rs` | 253 | ported by reading | B |
| `templates/retained_support.rs` | 456 | ported by reading | B |
| `templates/retained_support_composition.rs` | 491 | ported by reading | B |
| `templates/retained_support_composition/exact.rs` | 611 | ported by reading | B |
| `templates/retained_selection/completion.rs` | 543 | ported by reading | B |
| `templates/retained_selection/cycle_projection.rs` | 201 | ported by reading | B |
| `templates/retained_selection/source_task.rs` | 1,157 | ported by reading | B |
| `templates/retained_selection/source_registration.rs` | 464 | ported by reading | B |
| `templates/retained_selection/source_signature.rs` | 190 | ported by reading | B |
| `templates/retained_selection/source_patterns.rs` | 127 | ported by reading | B |
| `templates/retained_selection/source_index.rs` | 107 | ported by reading | B |
| `templates/retained_selection/source_alias.rs` | 484 | ported by reading | B ("producer only") |
| `templates/retained_selection/source_creation.rs` | 297 | ported by reading | B |
| `templates/retained_selection/source_uses/application.rs` | 1,210 | ported by reading | B |
| `templates/retained_selection/source_uses/application/pending.rs` | 131 | ported by reading | B |
| `templates/retained_selection/source_uses/indexed.rs` | 146 | ported by reading | B |
| `templates/retained_selection/source_uses/recovery.rs` | 145 | ported by reading | B |
| `templates/retained_selection/source_uses/builtin.rs` | 147 | ported by reading | B |
| `templates/retained_selection/source_uses/scalar.rs` | 612 | ported by reading | B |
| `templates/retained_selection/value_task.rs` | 424 | ported by reading | B |
| *Subtotal B* | *14,457* | | 31 files |
| `templates/resolve.rs` | 547 | ported by reading | U (Session, `RouteAudit`, `declaration_environment`, kind/category mapping) |
| `templates/constants.rs` | 203 | ported by reading | U (`constant_value` is on the product surface) |
| `templates/indexing.rs` | 93 | ported by reading | U (pack index policy) |
| `templates/conditions.rs` | 42 | ported by reading | U (requirement-clause metadata) |
| `templates/retained_requirements.rs` | 102 | ported by reading | U |
| `templates/retained_values.rs` | 77 | ported by reading | U (value records used by set (b) files) |
| `templates/retained_support_records.rs` | 56 | ported by reading | U (serves `retained_support.rs`) |
| `templates/retained_support/tests.rs` | 113 | ported by reading | U (test of `retained_support.rs`) |
| `templates/retained_selection/source_scalar.rs` | 45 | ported by reading | U (serves `source_uses/scalar.rs`) |
| `templates/retained_selection/value_types.rs` | 29 | ported by reading | U (serves `value_task.rs`) |
| *Subtotal U placed as ported* | *1,307* | | 10 files |
| **Subtotal ported** | **15,764** | | 41 files |
| `templates/parity.rs` | 558 | not carried | C |
| `templates/parity/historical.rs` | 367 | not carried | C |
| `templates/parity/retained.rs` | 500 | not carried | C |
| `templates/parity/retained/concepts.rs` | 95 | not carried | C |
| `templates/parity/retained/metrics.rs` | 58 | not carried | C |
| `templates/parity/retained/recipes.rs` | 175 | not carried | C |
| `templates/parity/retained/supports.rs` | 43 | not carried | C |
| `templates/retained_eligibility.rs` | 398 | not carried | C |
| `templates/retained_expression_plan.rs` | 763 | not carried | C (review: "about 580 dead"; the other ~183 lines are in no set) |
| `templates/retained_selection.rs` | 780 | not carried | C ("as structure") |
| `templates/retained_projection.rs` | 272 | not carried | C |
| `templates/guard_projection.rs` | 423 | not carried | C |
| `templates/guard_pack_projection.rs` | 260 | not carried | C |
| `templates/retained_value_operator.rs` | 562 | not carried | C; DR-6 keeps it until authorised (see below) |
| `templates/retained_selection/scalar_task.rs` | 320 | not carried | C |
| `templates/retained_selection/tasks.rs` | 514 | not carried | C ("as structure") |
| `templates/retained_selection/call_task.rs` | 496 | not carried | C ("as structure") |
| `templates/retained_selection/member_task.rs` | 656 | not carried | C ("as structure") |
| `templates/retained_selection/support_task.rs` | 263 | not carried | C ("as structure") |
| `templates/retained_selection/argument_task.rs` | 149 | not carried | C ("as structure") |
| `templates/retained_selection/source_binding_task.rs` | 100 | not carried | C ("as structure") |
| `templates/retained_selection/source_uses.rs` | 838 | not carried | C |
| `templates/retained_selection/source_uses/description.rs` | 373 | not carried | C |
| `templates/retained_selection/source_contract.rs` | 288 | not carried | C |
| `templates/capture_uses.rs` | 45 | not carried | C (husk) |
| `templates/constructor_uses.rs` | 42 | not carried | C (husk) |
| `templates/expansion_uses.rs` | 118 | not carried | C (husk) |
| `templates/failed_uses.rs` | 32 | not carried | C (husk) |
| `templates/family_uses.rs` | 5 | not carried | C (husk) |
| `templates/index_uses.rs` | 154 | not carried | C (husk) |
| `templates/pack_builtin_uses.rs` | 108 | not carried | C (husk) |
| `templates/reference_uses.rs` | 36 | not carried | C (husk) |
| `templates/value_uses.rs` | 164 | not carried | C (husk) |
| *Subtotal C* | *9,955* | | 33 files (9,251 + 704 husks) |
| `templates/mod.rs` | 56 | not carried | U (module list; replaced by new crate roots) |
| **Subtotal not carried** | **10,011** | | 34 files |
| **Total** | **31,648** | | 87 files |

Checks: 5,873 + 15,764 + 10,011 = 31,648. By basis: A 5,873 + B 14,457 + C 9,955 + U 1,363 = 31,648. `templates/**` is 30,455 lines in 84 files; `packs.rs` + `intern.rs` + `stack.rs` is 1,193.

Two facts that move lines between columns:

- If `intern.rs` and `stack.rs` live in `garns_decl` (4b), the kernel's share of the carried lines is 5,710, and 163 carried lines count against `garns_decl`.
- DR-6 ("keep the 562-line shim until authorised") conflicts with set (c) for `retained_value_operator.rs`. If the shim is kept as code, carried becomes 6,435 and not carried 9,449; the total is unchanged.

## Could not establish
- Whether any of the proposed re-export layouts in section 4d actually compiles. No build was run. The proposal rests on reading every `crate::`/`super::` path and on standard Rust path resolution through `pub use` of a module at a crate root.
- Whether widening `references::spine` to `pub` while leaving `ShapeError` (`declarations/references.rs:10`) `pub(crate)` compiles without a diagnostic. `ShapeError` is named only in `spine`'s signature; no file outside `declarations/` names it.
- Whether `cargo test` at c9255ad builds the four examples (so that a broken example fails the suite). This is default Cargo behaviour for auto-discovered examples, but it was not run here; `native/resolver/Cargo.toml` has no `[[example]]` section to consult.
- Whether a type other than `BTreeMap<&'static str, u64>` for the four `RouteAudit` fields would satisfy `PyDict::set_item` at `native/parser/src/resolved_graph.rs:528-531` and the dict comparisons in `tests/test_resolved_graph_native.py:231-240`. Not built or run.
- The exact number of counter reads in tests. My scan gives 319 `session.store.counters` occurrences in 32 files and 297 direct `store.counters.<field>` reads over 44 fields; reads through local aliases (for example `tests/support/mod.rs:67`) are not counted. The reviews and the adjudication quote 349/35, 389/42 and 392/40 with different regexes; I did not reconcile them.
- The Session-direct tallies in section 2d depend on the receiver being named `s` or `session`. Helper functions that bind a `Session` under another name would be missed; I did not check every test helper signature.
- Whether every one of the 14 `pub(crate)` items in `declarations/` would still be needed by the new engine. All 14 have users at c9255ad (13 by name outside `declarations/`); six of them (`grammar`, `scope_file`, `note`, `mod references` with `Step`/`spine`, `Diagnostic.source_node`, `Diagnostic.cycle_origin`) are needed by the product files that stay. The rest are used only by `templates/**`.
- Whether `Store::expand`, `bind_with`, `pack_element`, `index_expansion` and `FormedBinding` are reachable from production through a path my grep missed (for example a trait object or macro). Grep over `native/resolver/src` found no production caller; the adjudication lists only `index_expansion` among its no-production-reference functions.
- How the Python `tools/template_*_contexts.py` tools obtain `RESULTS.jsonl` in practice. Their docstrings say to run the Rust `template_parity` example; no Python file invokes it, so I could not establish from the tree whether any automated flow depends on that example existing.
- The placement of the 11 files (1,363 lines) that the review assigned to no set. The category shown for them in section 8 is my placement by the file each one serves, not a review finding.

## Corrections to reviews
- Safety P2-2 says `declarations/` uses `crate::intern` and `crate::stack` "at 23 sites" and then lists 14. The count is 14: 11 `crate::intern` (`collect.rs:14`, `files.rs:25`, `link.rs:164`, `mod.rs:31,234,254`, `model.rs:18`, `packs.rs:33`, `parity.rs:12`, `specializations.rs:13,37`) and 3 `crate::stack` (`link.rs:20,47`, `parity.rs:32`). Adding the 10 `crate::cst` sites gives 24 `crate::` sites in `declarations/`.
- Consistency P2-4 says `garns_decl` "imports `crate::intern` in seven files" and lists eight. It is eight files. It also says `cst.rs` is imported by "six `declarations` files, by `cycle_projection.rs`, and by `tests/support/mod.rs:1`". It is seven `declarations` files (`collect.rs:13`, `mod.rs:30`, `model.rs:17`, `packs.rs:32`, `references.rs:7`, `specializations.rs:7`, `syntax.rs:12`), and 38 files in `native/resolver/src` in all (also `application.rs:3`, `prototype.rs:23`, `resolved_graph/build.rs:5`, `resolved_graph/build/application.rs:243`, and 27 files under `templates/`), plus six test files.
- Both reviews say the kernel's carried files import `crate::declarations::model::{Id, SymbolId}` at `model.rs:4`, `matching.rs:11`, `binding.rs:4`, `binder.rs:5`. Only `templates/model.rs:4` imports both. `matching.rs:11`, `binding.rs:4` and `binder.rs:5` import `SymbolId` only; `matching.rs` imports `Id` inside its five test functions (`:913,954,988,1046,1091`). The cycle argument is unaffected.
- Both reviews propose as the remedy for the cycle: put `intern.rs` and `stack.rs` (and `cst.rs`) in or below `garns_decl` at the same paths and re-export upward, so that `declarations/` moves unchanged. That is necessary but not sufficient. `declarations/` has 14 `pub(crate)` sites (`mod.rs:23,113,117,121,293,302`; `model.rs:293,297`; `specializations.rs:12,59`; `references.rs:10,63,70,78`) whose items are used from `application.rs`, `resolved_graph/**` and `templates/**`. For example `application.rs:29-38` builds a `Diagnostic` literal with the `pub(crate)` fields `source_node` and `cycle_origin`, and `resolved_graph/build/application.rs:299,312` uses `pub(crate) mod references`. A move to another crate needs those visibilities widened, so step 2.1 cannot be "relocation only" even with the cycle fixed.
- Neither review notes the same problem for `packs.rs` (draft change: "none"). `pub(crate) enum PackNode` (`packs.rs:74`) and `pub(crate) fn node` (`packs.rs:275`) are used by `templates/model.rs:718-723,753`, `templates/semantic.rs:43-47` and the not-carried `templates/uses.rs:799`. `packs.rs` moves unedited only into the crate that holds `model.rs` and `semantic.rs`; while the old engine still lives in `garns_resolver` it needs either its own copy or those two visibilities widened.
- Safety P2-1 remedy says "`prototype.rs` needs only `intern`, `packs`, `stack`". It also needs `cst` (`prototype.rs:23`: `use crate::cst::{child_tokens, first_text, nodes, position, Syntax}`) and `garns_syntax` (`prototype.rs:21`).
- Safety P3-7 says 53 of the 74 library tests are under `templates::*`. It is 54 (4 + 21 + 3 + 5 + 2 + 1 + 1 + 4 + 4 + 1 + 1 + 1 + 4 + 1 + 1; `test-c9255ad.log` has 54 lines starting `test templates::`). 20 are outside `templates`.
- Consistency P2-5 says S13's "`RouteAudit` never written" is false "for one field". Two fields are written: `scheduler` at `retained_selection/source_task.rs:327-331` and `helpers` at `resolve.rs:273-274` (sole caller `source_binding.rs:1101`, key `"admission"`). Safety's statement (both written; only `root` and `in_task` never written) is the accurate one.
- Consistency P3-8 lists code-string failures in the kernel files as `binding.rs` (15 sites), `binder.rs:60,103`, `model.rs:509-523` and `:1028`. It omits `model.rs:557-558` (`Failure::new("E_USAGE", ..)` in `Store::new`). The total is 19 `Failure::new` sites over 14 distinct codes, plus one code comparison at `matching.rs:379` and one test assertion on a code at `matching.rs:1105`.
- Consistency P3-2's list of surface members missing from section 2.7 (`constant_value`, `store.counters`, `store.max_depth`, `session.core`) is correct but incomplete. Also used by product files and absent from 2.7: `session.route_audit` (`resolved_graph/build.rs:224,267`); `store.contains_dependent` (`application.rs:364`); `store.unalias` (8 sites); `Failure.code` / `Failure.message` on the error of `Session::new` (`build.rs:127`); and two calls that are not "read access" because they take `&mut self` and intern an environment: `store.component_environment` (`application.rs:353-355`, `build/application.rs:141-145`; `model.rs:847`) and `store.owned_environment` (`build/application.rs:424-426`; `model.rs:823`).
- Safety P3-5 names `examples/gate0.rs` and `examples/template_parity.rs` as depending on deleted modules. `examples/core_parity.rs:3` also depends on a moved path (`garns_resolver::declarations::core_dump`) and needs the `declarations` re-export; `examples/gate0.rs:14` additionally needs the `stack` re-export.
- Safety P2-8 and Consistency P3-3 list lint collisions in the carried files. Additional ones at c9255ad: `templates/execution/tests.rs:1` is `use super::*` and contains `retained` at `:736`; `templates/model.rs` contains `retained` 60 times (53 counter field names at `:408-493`, `fn retained` at `:249`); `stack.rs:35` has a pointer cast (not used as a key) and its two tests compare message text (`:93-111`); `templates/recipe_sets.rs:168` and `templates/binding.rs:482` each have an `unreachable!`; `binder.rs:4` and `semantic.rs:4` are `use super::*`.
- The draft's Phase 2 exit ("carried tests pass (runtime 21, packs 8, matcher and ordering cases)"), which Safety P3-7 touches on: there is no in-source matcher or ordering test. The five in-source `matching.rs` tests are all recorder tests. Matcher and ordering tests are the 17 integration tests in `tests/templates.rs`, which call the paths the draft calls test-only (`bind()` 7, `expand()` 6, `index_expansion()` 5, `bind_with()` 1, `pack_element()` 1) and read `counters` 10 times. The carried in-source tests are 40: runtime 21, stall graph 4, packs 8, stack 2, declarations/files 5.
