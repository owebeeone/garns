# BackendPluginInterface — Consistency-AXIS REVIEW

**Review object:** `dev-docs/BackendPluginInterface.md` at member revision `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`; draft design gate, 28 October 2026.

**Baseline:** Member `/Volumes/projects/limbo/garns-wz/garns`: `bf4ace3d39d7de73af7c3a5eb62ccccf80942609`. Workspace `/Volumes/projects/limbo/garns-wz`: `0243b9437a2f476648912c477fb4ac472c29cc9d`. The design and brief were read with `git show` at the exact member revision. Both HEADs were verified at the start and end and remained unchanged.

**Date:** 28 October 2026.

**Axis:** Consistency, including the folded Surface mandate: controlling-document agreement, requirement provenance, logical IR sufficiency, admission/lowering boundaries and public API usability. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block design acceptance. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, without introducing a new contradiction.

---

## 0. Evidence base

Read and inspected:

- The complete canonical `Consistency.prompt.txt`, including its report template.
- `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Workspace `AGENTS.md`, `AGENTS_GWZ.md` and member `AGENTS.md`.
- `garns/backends/README.md`, lines 1–28, read cold before code or design.
- `dev-docs/BackendPluginInterface-DRAFT.md`, complete.
- `dev-docs/BackendPluginInterface.md`, lines 1–170, complete.
- `garns/backends/contract.py`, lines 1–160.
- `garns/backends/__init__.py` and the complete PostgreSQL, MongoDB and SQLite profile modules.
- `tests/test_backends.py`, lines 1–110, and all three `tests/backend_fixtures/*.garns` schemas.
- `dev-docs/BackendDiscoveryFindings.md`, complete.
- Workspace `docs/LoweredLibraryInterfaces.md`, shared contract vocabulary and C1/C2, particularly lines 92–146.
- Relevant architecture sections concerning semantic input, backend responsibilities, actual-adapter evidence, implementation stages and open decisions.

Inspection used `git show`, `git rev-parse HEAD`, `cat`, `rg`, `nl` and `sed`. No files were written, no Git state was changed, and no builds or tests were run. The recorded 42-test result is existing admission evidence; it was not independently reproduced and is not treated as lowering or execution evidence.

## Problem, requirement provenance, and scope

The original authority recorded in the DRAFT requests an in-repository backend directory, a shared PostgreSQL/MongoDB/SQLite interface, version-sensitive capability selectors, unsupported-feature errors, GARNS fixtures and a logical database schema IR consumed by the plugins.

The concrete problem is maintaining consistent semantics across three different database families without duplicating frontend interpretation, assuming SQL storage everywhere or accepting unsupported requirements.

The current review authorizes design assessment and bounded changes to the design, brief and review/disposition documents under member `dev-docs/`. Code, fixtures, frontend components, external dependencies, runtime drafts and database services are reference-only. No dependency or infrastructure change is necessary to resolve the findings. No such prerequisite was demonstrated or accepted.

Localized remedies suffice: complete the proposed input boundary and define a narrow shared logical contract. Neither finding requires implementing a frontend lowerer, generating commands, executing databases or repairing reference coverage.

The direct-insert reference-coverage defect is already separately recorded with evidence, impact and a suggested repair in `BackendDiscoveryFindings.md`. It does not demonstrably block this draft design gate.

## 1. Findings

### [P2-1] The lowering boundary has no input for operation-derived requirements

**Location:** `dev-docs/BackendPluginInterface.md`, lines 32–35, 49–55 and 57–66; artifact assumptions at lines 135–139.

**Violated invariant:** A lowering operation that performs admission itself must receive every semantic input from which its required capabilities derive.

The proposed call is `lower(model, mapping, profile)`. Its schema model contains identities, provenance, bindings, types and resources. The deployment mapping contains placement and physical/enforcement choices. Neither record includes a selected operation plan or a reference to one.

Lines 63–65 correctly state that a transaction requirement comes from the selected operation plan and mapping, and cannot be inferred merely from the presence of several resources. That necessary plan is absent from the proposed boundary.

**Reproduction:** Construct two requests with identical resource schemas, placements and profiles:

1. Two independent writes without an atomicity requirement.
2. An operation requiring those same writes to commit atomically within one database.

Under the documented records, both yield the same `lower(model, mapping, profile)` inputs. The lowerer therefore cannot derive different transaction requirements. Inferring atomicity from resource count contradicts lines 63–65; accepting a caller’s separate hand-maintained requirement list contradicts the stated derivation boundary.

**Impact:** Implementers must invent an additional channel or silently omit operation requirements. PostgreSQL, MongoDB and SQLite implementations can consequently disagree about admission and artifact meaning.

C1/C2 illustrates the missing channel through `LogicalPlanV0.transaction_contract` and a plan input to target lowering. This is architectural corroboration, not a demand to implement that entire runtime interface.

**Required correction:** Specify how operation semantics reach lowering. Either include selected plans in a defined bundle, add an explicit plan input, or separate schema lowering from operation-plan lowering and clearly limit each operation’s admission claims. Include the corresponding plan identity/digest in artifact assumptions wherever it affects admission or output.

**Closure test:** Add a document-level conformance pair with identical schemas/mappings and different transaction contracts. Show distinct derived requirements and the expected MongoDB standalone disposition. No command emission or database execution is required.

### [P2-2] The logical IR lists semantic topics but does not define an admitted contract

**Location:** `dev-docs/BackendPluginInterface.md`, lines 43–55, 97–103 and 147–149; controlling DRAFT, “Review object and boundaries.”

**Violated invariant:** The draft contract must give independent backend implementers enough shared meaning to avoid inconsistent interpretation.

The IR table names required topics—logical type/domain, optionality, missing/null, typed operators, comparison semantics and validation timing—but supplies no bounded node/type vocabulary, variant meanings or rules identifying incomplete versus admissible records.

The document expressly postpones richer structured requirements and defining the general-purpose model. Those deferrals can preserve future breadth, but they leave no specified first slice that a producer and three independent consumers can implement consistently.

**Reproduction:** Attempt to write a shared logical IR fixture for the existing `derived-scalar.garns` example. The fixture needs to express `Integer`, two field references and addition. The contract does not identify:

- The admitted logical integer domain or how an unresolved domain is represented.
- The addition operator’s structured identity and numeric/error semantics.
- The required fields and validation rules for an expression node.

An implementer cannot determine from this contract whether a candidate fixture is valid, unsupported or incomplete. Implementations can choose different representations and meanings while each claiming to provide “typed operators” and a “logical type/domain.”

This is independent of selecting PostgreSQL, MongoDB or SQLite physical carriers. Those physical choices can remain deferred.

**Impact:** The central compiler-to-plugin IR boundary has no common conformance oracle. The existing string-feature probes cannot close this gap because they deliberately bypass IR construction and requirement derivation.

**Required correction:** Define a narrow initial logical IR contract sufficient for an explicitly selected fixture slice. Specify its record relationships, nominal references, admitted logical types and expression variants, essential presence/default semantics, and rejection rules for incomplete or unknown variants. Explicitly bound everything else as unsupported or future work. Wire encoding, general IR completeness and physical type selection need not be frozen at this gate.

**Closure test:** Include one complete logical-model example and negative examples for an unresolved type/domain, wrong-resource field reference, unknown expression variant and ambiguous presence/default state. State the same validation/admission outcome for every plugin before physical mapping decisions.

## 2. Invariant analysis

The following attacks did not establish additional findings:

- **Cold Surface walkthrough:** The README accurately identifies a pure admission API and distinguishes it from lowering or execution. Its linked tests expose profile construction and concrete option values. Backend names agree with the registry. Omitted configuration has an explicit unknown/check-required meaning. There are no owned resources or side effects requiring an inverse lifecycle operation, and no new CLI is necessary.
- **Three-backend participation:** All three profiles implement the same protocol and evaluate the same four feature identifiers. MongoDB is allowed to refuse relational primitives; participation does not require artificial parity.
- **Version selectors:** Integer components preserve `17.10` versus `17.1`. Profile precision requirements agree with the design. PostgreSQL and SQLite threshold decisions use selectors rather than per-release capability tables.
- **Unsupported and conditional admission:** Unknown features produce capability diagnostics. Known incompatible relevant settings produce errors. Missing relevant settings produce named checks. `ready` requires both compilability and no remaining checks.
- **Occurrence preservation:** The normal admission loop appends a separate admission for each requirement occurrence and retains instance/binding context in capability diagnostics.
- **Evidence claims:** The fixture test checks semantic instantiation and manually selected probes. The README and design disclose this limitation and do not claim end-to-end schema lowering or actual enforcement.
- **Architecture compatibility:** Structured target programs, offline compilation, explicit bindings, startup verification and separate version dimensions align directionally with C1/C2. Actual runtime, adapter and persistence readiness gates remain outside this review.
- **Semantic weakening:** The text explicitly forbids silently substituting identifier fields for enforced relationships, immediate checks for deferred checks or separately committed writes for atomic operations.

## 3. Risks and next action

The implementation scaffold is useful admission evidence, but it does not validate a schema IR or generated program. Actual deployment checks, physical carriers, codecs and runtime enforcement remain future evidence obligations.

The next action is bounded design remediation: define the operation-input channel and one admitted logical IR slice, then return the revised exact tuple to the same reviewers. No backend implementation or infrastructure expansion is required for closure.
