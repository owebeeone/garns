# Concepts Gate C — CODE-AXIS REVIEW

**Review object:** Concepts Gate C plus authorized native LALR integration at GARNS `cddc7a4e889baee08482892bda792a179fe7e2c9`; controlling document `dev-docs/Concepts-DRAFT.md`, amended by the Gate C brief and CST contract. Final acceptance candidate.
**Baseline:** GARNS `fe0f9f3f6d0d9f853f04a3c946acea459edca84a`; workspace `cfdc7c8bf2c83e8f3af28527de6ca182dfc07512`. Current committed files were read from the unchanged checkout; historical sources were read with `git show`.
**Date:** 2026-10-29
**Axis:** Code architecture, interfaces, call graphs, compatibility and public surface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks; one P3 documentation finding remains. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

The member and workspace SHAs were verified at review start and end and matched the prescribed tuple. Status contained only the two review prompts and the excluded scoped-template draft as untracked files. No reviewed source was modified.

Read:

- Member/workspace `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill.
- Public `README.md` and `native/parser/README.md`, followed by top-level, `parse`, `check` and `analyze` help output through their Python entry point.
- `Concepts-GateC-ReviewBrief.md`, `Concepts-DRAFT.md`, `Concepts-ImplementationPlan-DRAFT.md`, `Concepts-Coverage.md`, `Concepts-GateB-Verdict.md`, `LALR-CST-Contract.md`, `LALR-Corpus-Migration-Audit.md`, and `Concepts-CorpusBaselineFindings.md`; relevant value-contract sections of `ExpressionValues-DRAFT.md`.
- Complete parser, native wrapper, CST helpers, table generator, Rust runtime and Python extension bridge.
- Shared evaluator, type resolution and expression traversal; collection type/query consumers; relevant composition, candidate-condition, graph and PostgreSQL visitor changes.
- Focused native, concepts graph, analysis and type-role tests; member diff statistics and targeted diffs against Gate B.

Executed independently:

| Command | Result |
|---|---|
| `python -B tools/run_tests.py unit --pattern test_concepts*.py` | 142 tests passed |
| `python -B tools/run_tests.py unit --pattern test_native*.py` | 31 tests passed |
| `python -B tools/run_tests.py unit --pattern test_postgresql_probe.py` | 15 tests passed |
| `python -B -m unittest discover -s native/parser/tests -v` | 7 tests passed |
| `python -B tools/generate_native_parser.py --check` | Passed; 1,397 rules, 2,978 states; committed artifact matches generation |

Python was the workspace `../.venv/Scripts/python.exe`.

Synthetic in-memory probes exercised both engines and the promoted resolver. A separate CLI-equivalent validator probe wrote its source only inside an automatically removed OS temporary directory. It confirmed the public diagnostic consequence of P2-1.

The lane owner separately reported the final full unit result: 754 tests passed, with one existing Windows symlink privilege skip. That is supporting evidence, not an independently repeated suite here.

TacticalRMM evidence-script bytes were hashed directly from both historical `bf9ed9e38095b09e8f1bfe5212999525c95f14ae` and HEAD. Both historical/current pairs match the actual hashes recorded in the baseline findings document. Historical constant-value code also explicitly rejects runtime values as compile-time arguments, supporting the recorded TenantMind debt's independence; the complete historical TenantMind reproduction was not independently rerun.

## Problem, requirement provenance, and scope

The requested outcome is completion of concepts across the supported families and entry routes, followed by final graph, documentation and regression acceptance. The operator's later directives explicitly authorize the efficient LALR grammar, syntax changes, native Rust component, bridge integration, Python fallback, byte-cap removal and corpus syntax migration.

The recorded concrete performance problem was an approximately 35-second Earley parse of a roughly 94 KB corpus source, exceeding the normal worker deadline. The brief records Python LALR feasibility and native document benchmarks before integration. These demonstrate a supported faster route; native integration is additionally authorized directly, so its necessity need not be inferred from a generated plan or an earlier GO.

The remedy stays within the authorized parser/native/CST-consumer boundary. Native dependencies belong to the optional component, while Python remains supported. I found no concrete unauthorized backend, database or external-project expansion.

Localized alternatives remain appropriate for P2-1: static-only grammar roles or explicit semantic admission checks can correct the failure without reversing the selected neutral reference spine or introducing an old-AST adapter.

Corpus hash debt and runtime-to-constant debt remain separate limitations. They do not justify suppressing introduced failures and are not presented as strict full-corpus success.

## 1. Findings

### [P2-1] Generalized paths reach static-only consumers without admission checks

**Location:** `garns/grammar.lark:233` and `:382`; `garns/frontend/semantics.py:46–52`; `garns/frontend/composition.py:146`.

**Root cause:** The new `path: name postfix_part*` accepts calls, indices and applications in positions formerly restricted to dotted names. Static-only consumers call `static_names`, then consume its nullable result without checking it.

**Violated invariant:** Admitted CST forms must either receive their supported meaning or produce a positioned semantic diagnostic. Malformed/unsupported author syntax must not escape as a host exception.

**Reproduction:** Both Python and native documents produce the same failures:

```garns
module M {
    record R { x:Integer }
    operation P() {
        effects { new R { x()=1 } }
    }
}
```

`Resolver.run()` raises:

```text
TypeError: 'NoneType' object is not iterable
```

Replacing `x()` with `x[0]` reproduces the failure. The ordinary `x=1` control succeeds.

A second static-only route reproduces the same missing admission boundary:

```garns
module A<type T> {}
alias A::<Integer> as B
```

`Resolver.run()` raises:

```text
TypeError: 'NoneType' object is not subscriptable
```

`module A{} alias A() as B` also reproduces it.

The validator probe for the first example returns status 2 and this unpositioned diagnostic:

```json
{"code":"E_INTERNAL","message":"TypeError: 'NoneType' object is not iterable","location":null}
```

At Gate B, `path` was `name ("." name)*`; these forms could not reach the consumers.

**Impact:** Ordinary input can abort semantic checking and selected analysis as an internal failure, losing the author location and semantic explanation. This is an introduced admission/diagnosability regression shared by both parser engines.

**Required correction:** Preserve static-only path roles explicitly, or reject non-static reference spines at each owning semantic boundary before using `static_names`. Audit the remaining static-only consumers of the widened production. Do not silently discard call/index/application suffixes. Where applications are intentionally supported, resolve them through the shared reference owner.

**Closure/regression tests:** Run the examples above through both engines and the public validator. Require a stable positioned syntax/semantic error, never `TypeError` or `E_INTERNAL`. Retain successful dotted field-binding and ordinary alias controls. Add corresponding checks for other audited static-only slots.

### [P3-1] Native installation instructions omit the removal half of the lifecycle

**Location:** `native/parser/README.md:5–23`.

**Violated invariant:** Installation and removal must be documented together, using discoverable and symmetric names.

**Reproduction:** Follow the native README's build and `uv pip install` instructions. It identifies `_garns_native` as the extension import name but supplies no uninstall command or package distribution name. The actual distribution is `garns-native-parser`, declared in `pyproject.toml`. A reader must inspect build metadata or guess how to undo installation.

**Impact:** The first-day install/use/undo walkthrough cannot be completed from the published instructions alone, particularly because the import and distribution names differ.

**Required correction:** Document removal using the same interpreter selection, for example:

```text
uv pip uninstall --python <python> garns-native-parser
```

Explain adjacent to installation that automatic parsing then uses Python fallback; document clearing an explicitly forced native engine setting when applicable.

**Closure test:** A documentation walkthrough can identify installation, one use, forced-Python selection and complete removal without inspecting package metadata. No installation or removal was performed during this read-only review.

## 2. Invariant analysis

- **Shared implementation ownership:** Concepts remain connected to shared binding, condition evaluation and specialization services. The focused concepts suite passed across its family, failure and graph cases. I found no evidence of a separate concept selector or an old-AST reconstruction layer.
- **Deterministic generation:** The generator's canonical state traversal, sorted rule/symbol identities and preserved contextual terminal priority are concrete mechanisms. Artifact checking and cross-process generation tests passed.
- **Fallback direction:** Compatibility loading is separated from execution. Automatic fallback catches `NativeUnavailable`; native syntax and limit errors become the public error classes, while internal execution failures propagate. Focused wrapper tests passed.
- **Native safety:** Retained-depth accounting bounds constructed trees while continuing syntax recognition. The isolated deep malformed, nesting and large flat-chain tests passed.
- **Boolean behavior:** The shared evaluator implements flat-chain precedence and short-circuit scheduling without rebuilding syntax. Tests cover right-associated implication and skipped reference effects.
- **Graph preservation:** Focused graph fixtures check original syntax, guard roles, bindings, concept/callee links and read-only views. These passed; no independently reproduced graph defect was found.
- **SQL compatibility:** All 15 PostgreSQL probe tests passed, including the retained golden expectations.
- **Type roles:** Nested optional roles and declared type/body separation have explicit focused tests. The attack on generalized paths nevertheless exposed the unguarded static-only consumer boundary in P2-1.

### Surface walkthrough

Public README and native build instructions were read before implementation inspection. Actual help output was inspected subsequently; this was not a fully cold help-first sequence.

The existing `parse`, `check` and `analyze` placement remains coherent. Syntax changes and engine selection are documented; automatic engine selection and the 30-second timeout have stated defaults. Removing the byte cap is reflected in both public behavior and documentation.

The native lifecycle walkthrough identifies build, installation and engine selection, but fails at removal as recorded in P3-1. Existing terse `check`/`analyze` flag descriptions predate this change and are not treated here as introduced Gate C blockers.

## 3. Risks and next action

Passing focused suites and deterministic generation provide substantial evidence, but they do not cover every context that formerly relied on a dotted-only `path`. The required correction should audit that boundary as a class, rather than patching only the two reproduced sites.

The next action is one bounded remediation for P2-1, with the native removal documentation corrected alongside it, followed by originating-reviewer verification against a newly settled tuple. No source changes, builds, installations or Git mutations were performed by this reviewer.
