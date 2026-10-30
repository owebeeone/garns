# Square-bracket templates — STATE-AXIS REVIEW

**Review object:** Square-bracket template switch, member `c257a84bac1b29d9447047b3758bb52b983d3545..45a74c1e107a85ecc2ff3912ee19808ae5171afe`; controlling document `dev-docs/SquareBracketTemplates-Implementation.md`, implementation checkpoint with acceptance pending, 2026-10-30.

**Baseline:** Workspace `D:/projects/limbo/garns-wz` HEAD `1ba4c8834245bd67b56d4ca0cbceef74e1fd7549`; member `garns` HEAD `45a74c1e107a85ecc2ff3912ee19808ae5171afe`. Both HEADs were verified at review start and end and remained unchanged. Sources were read from the settled working tree and with `git diff`/`git show`. Baseline comparison used committed source loaded into interpreter memory without modifying files.

**Date:** 2026-10-30

**Axis:** State: dependency and speculative-state integrity, receiver/value identity, noncomputing validity probes, semantic/native failure boundaries, schema/cache transitions and source-position parity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 correctness and compatibility finding blocks acceptance. I pre-commit to GO on a revision that resolves P2-1 as specified, provided the focused regression checks pass and no further material changes invalidate this review.

---

## 0. Evidence base

Read:

- The complete canonical `dev-docs/SquareBracketTemplates-PromptState.md`.
- Root `AGENTS.md`, `AGENTS_GWZ.md`, member `AGENTS.md`, and the review-loop `SKILL.md`.
- The complete controlling implementation document, `TEMPLATES.md`, `dev-docs/LALR-CST-Contract.md`, and the historical square-bracket feasibility probe.
- The implementation diff against `c257a84`, including CST reference steps, both binding routes, concepts, substitution dependency traversal, collection/index semantics, constant evaluation, graph adaptation and schema changes.
- `garns/frontend/semantics.py`, particularly lines 22–28, 62–170, collection-literal handling and `element_type` around lines 558–573.
- `garns/frontend/templates.py`, particularly receiver resolution and `is_template_family` around lines 111–172.
- `garns/frontend/concepts.py`, including operand description, speculative effect rollback and condition evaluation.
- `garns/frontend/creation_conditions.py` and `creation_binding.py` for the standalone binding route.
- `garns/frontend/resolver.py` dereference and value-type handling.
- `garns/resolved_graph/adapter.py` expression facts and index-result categorization.
- `garns/parser.py` and `garns/native_parser.py` cache, fingerprint, schema and fallback boundaries.
- Bracket, protocol, collection and candidate-boundary tests.

Executed with the permitted interpreter and `-B`:

| Command/test selection | Result |
| --- | --- |
| `tools/run_tests.py unit --pattern test_square_brackets.py` | 6 passed |
| `tools/run_tests.py unit --pattern test_concepts*.py` | 142 passed |
| `tools/run_tests.py unit --pattern test_native*.py` | 31 passed |
| `tools/run_tests.py unit --pattern test_generic_declarations.py` | 30 passed |
| `tools/run_tests.py unit --pattern test_protocols.py` | 22 passed |
| `tools/run_tests.py unit --pattern test_square_bracket_migration.py` | 3 passed |
| `tools/generate_native_parser.py --check` | Passed; 1,370 rules, 2,927 states |
| Synthetic direct versus aliased catalogue indexing, both engines | Reproduced P2-1 |
| Same catalogue-alias source with baseline grammar/CST/template/semantic functions restored in memory | No diagnostics |
| Full-document synthetic Python/native comparison with Unicode, line-comment trivia, optional union, comparison argument and noncomputing index operand | Exact equality |
| Old `garns.cst.v2` document passed to `collect_modules` | Explicit `ValueError` requiring v3 |
| Constant indexing probes | Typed diagnostics, no host exceptions |

Generated-table check reported grammar SHA-256:

`276b1878665ab5403dda7248695ede38373a5e0b221051cff61bc3ff59457978`

The lane owner separately supplied the final settled full-unit result: 778 tests passed with one existing Windows privilege skip, in 184.061 seconds. The owner also supplied exact document parity for all 201 public files and 12/13 successful semantic/inventory checks, with TenantMind retaining its disclosed `E_CONSTANT_RUNTIME`. These are owner-supplied evidence, not independently rerun corpus results.

No files were modified, no builds or installs were performed, and no git mutations were made.

## Problem, requirement provenance, and scope

The requested outcome is the operator-selected square-bracket template syntax, replacing the rejected double-colon spelling while retaining specialization, concepts and a shared Python/Rust grammar. The controlling document records the operator’s request for the emergency root-workspace switch, documentation migration, public-example verification and subsequent import into the other lanes.

The observed grammar problem was concrete: a delimiter-only replacement exposed competing expression reductions and optional-form conflicts. The historical feasibility probe demonstrated a conflict-free route through a shared bracket suffix and unified argument grammar. Receiver-based semantic dispatch is necessary once indexing and application share syntax. The neutral CST, consumer updates, generated native table, schema change, fixture migration and offline migration tool fall within the authorized components.

Localized alternatives were considered in the supplied probe: a simple delimiter replacement failed strict construction, while preserving the rejected application marker would not meet the operator’s chosen outcome. The implementation does not require new database behavior, variadic elaboration or compile-time indexing. Those remain outside this acceptance boundary.

No unsupported infrastructure prerequisite or unauthorized component expansion was established. The blocking issue is a localized failure to preserve existing catalogue behavior through aliases, contrary to both the documented alias invariant and the controlling document’s explicit preservation of Text catalogue keys.

## 1. Findings

### [P2-1] Index validation classifies catalogue aliases by their authored symbol instead of their resolved receiver

**Location:** `garns/frontend/semantics.py:144–149`, specifically the `ref.symbol.kind != 'catalogue'` condition at line 145.

**Violated invariant:** Aliases preserve their target’s kind and identity. A catalogue lookup must retain its existing key semantics when the receiver is reached through an alias. The controlling implementation document explicitly says that catalogue Text keys remain supported.

**Reproduction:**

```garns
module A {
    public record S {id:Text}
    public resource R of S {
        identity(id) supplied
        catalogue by_id {
            domain(id);
            value row;
            membership all;
            cardinality partial_function
        }
    }
    public alias C=R.by_id;
    public predicate P()=C["x"].id == "x"
}
export create A as a
```

Resolve this document through `Resolver` after parsing with either `engine='python'` or `engine='native'`.

Observed result in both engines:

```text
E_INDEX_TYPE: index must have Integer type
```

Controls:

- Replace `C["x"]` with `R.by_id["x"]`: no diagnostics.
- Replace the alias lookup’s Text index with `C[0]`: no diagnostics.
- Run the original alias/Text source using baseline `c257a84` grammar, CST, template and semantic function definitions loaded into interpreter memory: no diagnostics.

**Root cause:** `is_template_family` dereferences the receiver for dispatch, but the indexing branch retains the original `Ref`. It then decides whether the Integer restriction applies using the original symbol kind. For `C`, that kind is `name_alias`, so the catalogue exemption is lost even though subsequent element resolution follows the alias correctly.

**Impact:** Existing valid catalogue lookups fail after an otherwise transparent alias is introduced or retained. This is a confirmed regression from the reviewed baseline and affects both parser engines.

**Required correction:** Apply catalogue-versus-list key validation to the resolved receiver category, preserving the original reference’s dependency, identity and observation evidence. Do not impose the list Integer restriction merely because the receiver was authored through an alias.

**Closure/regression test:** Add direct, single-alias and chained-alias Text-key catalogue lookups to the bracket/protocol regression coverage, using both parser engines. All must resolve without diagnostics. Retain passing checks that list indexing rejects Text indexes and that direct catalogue Text indexing succeeds. Rerun the original counterexample on the revised settled tuple.

## 2. Invariant analysis

- **Speculative state and dependent rejection:** The 142 concept tests passed, including independent-error preservation, candidate rejection, speculative allocation isolation, recursion bounds and alias transparency. Synthetic malformed-index expressions produced semantic diagnostics rather than host exceptions. These checks did not expose another new blocking root cause.
- **Noncomputing supports:** `supports(xs[1/0])` resolved without executing division. The index branch visits the operand for semantic analysis. Existing validity-probe rollback snapshots cover applications, resolutions, obligations, references and related speculative collections.
- **Value/type identity:** The new collection wrapper and index-result wrapper retain a value category, preventing dispatch solely from the underlying list/type constructor. Index results combine receiver, element and index substitution causes. The catalogue-alias failure shows that receiver categorization is not consistently normalized at the key-validation boundary.
- **Both resolver routes:** Shared bracket recognition and substitution traversal were inspected in the ordinary resolver and standalone binder. Generic and concept suites passed. The standalone route’s unsupported operations remain explicit; this review does not require it to acquire new runtime indexing capabilities.
- **Constant-evaluation boundary:** `evaluate(xs[0])` produced `E_CONSTANT_RUNTIME`; `evaluate([1,2][0])` produced `E_CONSTANT_UNSUPPORTED`. Neither silently computed an index or raised a host exception.
- **Graph/reference behavior:** The graph adapter checks resolved index-result facts before choosing named-reference treatment. Concept graph tests passed within the concept selection. No additional reproducible graph identity regression was established.
- **Schema/cache transition:** The collector explicitly rejects v2 documents. Python parser-cache keys include the canonical grammar and parser configuration. Native loading checks the grammar fingerprint and table metadata before caching a parser. Generated-table verification passed.
- **Native failure boundary:** Inspection confirmed that only `NativeUnavailable` permits automatic fallback. Initialized native syntax, limit, schema and internal failures do not trigger Python retries. Native-focused tests passed.
- **Source-position parity:** The synthetic Unicode/trivia document compared exactly across engines, including document structure and source spans. The owner separately reported exact parity for all 201 public files.
- **Durability scope:** This change introduces no new application-state write protocol or database transition. The relevant persistent-state boundary is parser cache/schema compatibility; no new crash/restart defect was established there.

## 3. Risks and next action

The green full suite does not cover the confirmed catalogue-alias counterexample. Public-corpus parity establishes parser agreement, while both engines can still share the same semantic regression.

Live database behavior and new compile-time indexing remain outside this review. TenantMind’s disclosed runtime-to-constant failure remains baseline debt; the owner reports TacticalRMM passing the current inventory run.

The next action is a bounded correction for P2-1, followed by its regression tests and a State-axis closure check on the revised settled tuple.
