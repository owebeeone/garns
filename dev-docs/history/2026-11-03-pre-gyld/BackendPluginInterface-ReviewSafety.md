# BackendPluginInterface — Safety-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md` at `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`; draft design gate, 28 October 2026.  
**Baseline:** GARNS member `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`; workspace `0243b9437a2f476648912c477fb4ac472c29cc9d`. Controlling documents and selected scaffold sources were read with `git show` at the member revision. Both HEADs matched at review start and end.  
**Date:** 28 October 2026.  
**Axis:** Safety — degraded paths, unsupported cases, semantic preservation, startup verification and artifact assumptions. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified.

---

## 0. Evidence base

Read:

- The complete canonical `scratch/backend-review/Safety.prompt.txt`, including its report template and command restrictions.
- Repository `AGENTS.md`, workspace `../AGENTS.md`, and `../AGENTS_GWZ.md`.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Committed `dev-docs/BackendPluginInterface-DRAFT.md`, complete.
- Committed `dev-docs/BackendPluginInterface.md`, complete; line references below use its numbered committed contents.
- `../docs/LoweredLibraryInterfaces.md`, C1 and C2, with adjacent lifecycle context.
- Relevant architecture passages located by searches in `../docs/LoweredLibraryArchitecture.md`, particularly semantic sufficiency, compilation/target admission, execution profiles and evidence limits.
- Reference scaffold: `garns/backends/contract.py` and the PostgreSQL, MongoDB and SQLite profiles.
- Committed `garns/backends/README.md` and `tests/test_backends.py`.

The tests were inspected, not executed. Their existing results establish admission evidence only. No files, code, Git state, databases or services were changed. No current peer report or peer prompt was read.

At both boundaries:

- `git rev-parse HEAD` returned `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`.
- Workspace `git rev-parse HEAD` returned `0243b9437a2f476648912c477fb4ac472c29cc9d`.

## Problem, requirement provenance, and scope

The original authority, as recorded in the controlling brief, requests an in-repository backend interface shared by PostgreSQL, MongoDB and SQLite, explicit version-aware capability decisions, unsupported-feature errors, capability selectors and a logical schema IR. The present deliverable is a design review and bounded document remediation.

The concrete problem is preserving requested semantics across targets that support different primitives and configurations. A capability name alone cannot establish that a selected operation, mapping and deployment preserve those semantics.

The design addresses this through semantic requirements, profile selectors, explicit unsupported dispositions, contextual diagnostics and an artifact envelope. These are authorized local design choices. No dependency, infrastructure or frontend change is necessary to resolve either finding below. No claim that the existing supported route is impossible is needed.

Editable remediation remains confined to the controlling design, brief and review/disposition documents. Scaffold code, fixtures, frontend behavior, external dependencies and database services are reference-only. C1/C2 supply architectural context; this review does not convert their implementation gates into prerequisites for this draft.

Localized remedies are available: make operation-plan admission an explicit interface obligation, and specify the scope and validity of configuration evidence. Neither remedy requires a runtime, database connection, command generator or migration implementation.

The unrelated frontend coverage issue and the absence of complete lowering remain outside this gate. They do not independently block design acceptance.

## 1. Findings

### [P2-1] Operation-dependent requirements have no explicit input to the lowering boundary

**Location:** `dev-docs/BackendPluginInterface.md:32–35`, `49–55`, `57–66`, and `135–139`.

**Violated invariant:** Every semantic requirement used to admit an executable artifact must derive from an explicit, retained input. Operation-dependent atomicity cannot be established from schema shape alone.

**Counterexample:** The document correctly states at lines 63–65 that a transaction spanning mutations comes from the selected operation plan and deployment mapping. However, the proposed lowering signature receives only `model`, `mapping` and `profile`. The schema-model record lists types, resources and bindings, but no selected operation plans or operation-derived requirements.

Consider the same schema, placement mapping and MongoDB standalone profile with two selected operations:

1. Two independent writes, for which no shared transaction is requested.
2. The same writes under a required atomic boundary.

The documented schema inputs can be identical. An implementer following the schema walk at lines 57–61 has no explicit operation-plan input from which to derive the second operation’s transaction requirement. The interface therefore permits the two cases to receive identical admission results. Supplying that missing meaning through an undocumented `model` or `mapping` extension makes independently implemented plugins disagree about the contract.

**Impact:** The design can omit a required capability before producing a physical artifact, despite requiring admission inside `lower`. This undermines the stated protection against replacing atomic operations with independently committed writes.

**Required correction:** State where selected operation plans and their transaction requirements enter admission. Either:

- include them explicitly in the lowering input and artifact identity; or
- limit this boundary to schema lowering and define a separate mandatory operation-admission boundary before executable operation artifacts can be produced.

Specify that missing operation semantics cannot receive executable readiness, and bind operation-derived requirements and evidence to the relevant artifact/cache identity. This is a contract clarification, not a request to implement operation lowering.

**Closure/regression test:** Provide a design conformance example using identical schema and placement with independent-write versus atomic-write plans. The former need not require a transaction; the latter must derive the atomic requirement and reject a MongoDB standalone target. A request lacking the required plan information must refuse or remain explicitly schema-only.

### [P2-2] Startup-check evidence has no declared scope or validity lifetime

**Location:** `dev-docs/BackendPluginInterface.md:85–89`, `113–115`, `121–123`, and `135–139`.

**Violated invariant:** Configuration evidence must apply to the actual execution context for as long as the artifact relies on it. Passing a startup check on one context cannot establish a mutable, connection-local property on another.

**Counterexample:**

1. Compile an SQLite artifact requiring database-enforced foreign keys.
2. At process startup, open connection A with enforcement enabled and pass the named checks.
3. Retain the successful startup result for the artifact.
4. A pool replacement or later connection B has foreign-key enforcement disabled.
5. Execute the artifact through B using the retained startup result.

The design requires startup verification against the profile but gives checks no required execution scope, binding identity, validity lifetime or invalidation rule. The sequence therefore satisfies a process-level reading of startup verification while losing the enforcement promised by admission.

This is not merely a hypothetical property classification: the reference SQLite profile explicitly describes “per-connection enforcement properties” and returns a `foreign_keys` check. The design does not carry that distinction into its proposed check contract.

**Impact:** An implementation can treat a successful process-start check as reusable evidence for connections on which the required constraint is unenforced. Reconnection and configuration changes can silently invalidate an artifact’s semantic assumptions.

**Required correction:** Define startup/configuration checks as scoped evidence. At minimum, distinguish deployment-wide, connection/session-local and mutable properties; identify what the evidence is bound to; and require revalidation or refusal after replacement or invalidation. Explicitly require SQLite enforcement evidence on every connection used for an artifact that relies on it. Cached compiled artifacts must not confer reusable connection readiness.

No runtime implementation is required for this design gate.

**Closure/regression test:** Add a contract scenario where connection A passes and replacement B has enforcement disabled. The artifact may remain compiled, but execution readiness must refuse until B establishes the required property. Also cover a previously verified context whose relevant configuration changes.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Floating-point version confusion:** Integer components and the explicit `17.10` versus `17.1` example prevent the documented lossy interpretation. Insufficient precision is classified separately from unsupported capability.
- **Unknown feature acceptance:** Unknown requirements fail closed. The scaffold explicitly diagnoses unknown feature names and unsupported major families.
- **Known false settings deferred as probes:** The design requires known incompatible settings to error. The SQLite and MongoDB reference selectors distinguish those cases from missing evidence.
- **Native admission mistaken for completed lowering:** Lines 105–107 and the evidence section explicitly deny that inference. The reference README likewise denies generated-program certification.
- **Silent emulation:** The design prohibits weakening foreign keys, deferred validation and atomicity, and reserves emulation for an explicit tested mechanism.
- **Requirement occurrence collapse:** The contract requires preserving every occurrence, selected instance and binding context rather than merging distinct obligations.
- **Lossy physical type guessing:** Lines 141–145 require a separate representation error instead of guessing a carrier from an underspecified logical type.
- **Backend-name-only caching:** The artifact section includes model, mapping, profile and revision assumptions in cache identity.
- **Schema tests overstated as execution proof:** The design and inspected tests consistently describe explicit capability probes rather than end-to-end lowering or database enforcement.

The separation of revision kinds is useful. Exact compatibility/decoding policies and richer operand encodings remain work for the next concrete contract increment; this review does not claim those formats are frozen.

The two findings concern explicit interface obligations missing from the present design. They do not demand implementation of deferred runtime or lowering outcomes.

## 3. Risks and next action

The remaining evidence is intentionally bounded: capability probes cannot establish physical expression admissibility, codec fidelity, constraint enforcement or actual transaction behavior. Future implementation acceptance must test those claims at the corresponding boundary.

The next action is one bounded design-remediation patch resolving P2-1 and P2-2, followed by focused re-review at a newly recorded member/workspace tuple. No frontend, dependency, runtime or database work is required to close this design gate.
