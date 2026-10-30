# Variadic templates and elaboration — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/VariadicTemplates-DRAFT.md` and `dev-docs/Elaboration-DRAFT.md` as one combined exploratory design package at member revision `99ed3abde9ad54c8d87ecdb713153d933bad4677`.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `99ed3abde9ad54c8d87ecdb713153d933bad4677`; workspace `D:/projects/limbo/garns-wz` at `e2e490e64e1ebcf04da93e5d5422225a16f99608`. Tracked documents and reference sources were read through immutable `git show` commands.  
**Date:** 30 October 2026.  
**Axis:** Consistency plus Surface: syntax, contract agreement, independent usefulness and cross-document dependencies. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Variadic templates: GO** — no P0, P1, P2 or P3 findings. This accepts the coherence of the exploratory direction, not implementation readiness or unresolved policy choices.

**Elaboration: GO** — no blocking findings; one P3 documentation defect in its supporting recursive example. This accepts the exploratory design within its explicitly recorded limitations.

---

## 0. Evidence base

Read the complete canonical `VariadicsElaboration-PromptConsistency.md`, applicable workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill.

Read both drafts cold before the combined brief and reference contracts:

- `VariadicTemplates-DRAFT.md`, complete, lines 1–251.
- `Elaboration-DRAFT.md`, complete, lines 1–271.
- `VariadicsElaboration-ReviewBrief.md`, complete.
- `TEMPLATES.md`, complete.
- `LALR-CST-Contract.md`, complete.
- `Concepts-GateC-Verdict.md`.
- `ExpressionValues-DRAFT.md`: value identity, normalization, argument categories and normative immediate-substitution boundaries.
- `IdentifierAliases-DRAFT.md`: supersession notice and separation from the replacement discussion.
- `RecordComposition-Probe.md` and `RecordComposition-RecursiveExample.md`.
- Reference grammar productions for module declarations, scalar template formals and applications.
- Reference shared binder `garns/frontend/template_core.py`.
- Reference graph field enumeration and resolver local-member precedence.

Independently ran the permitted existing-feature probe:

```text
../.venv/Scripts/python.exe -B tools/probes/record_composition.py
```

It exited successfully and confirmed the recorded observations through both Python and native engines:

- Trait-based field access passes semantic validation, but graph enumeration exposes only `active`.
- Explicit flat records expose all four fields, preserve separate instance/field identities and produce two four-column SQL-probe tables.
- A nonexistent predicate member is rejected.
- Repeated trait conformance is accepted.
- Competing trait fields produce ambiguity.
- A local field can take precedence over its trait contribution.
- Authored syntax remains unchanged.

No proposed feature was executed or claimed to work. No builds, installations, database operations, file writes or Git mutations were performed. No current peer report was accessed.

Verified member/workspace revisions at start and end; neither moved. Both immutable draft blobs also remained:

```text
VariadicTemplates-DRAFT.md  490f6021b60f4ddbbb819cf1a99cba95745fd6df
Elaboration-DRAFT.md        6fca400ae566a67008b96d0650f7b2787408445e
```

Final working-tree status contained only the two generated review prompts as untracked files.

## Problem, requirement provenance, and scope

The requested outcome is a combined review with separate document verdicts. The operator selected heterogeneous argument packs with typed unpacking, withdrew alias ID, and requested a separate elaboration design covering explicit computed identifiers, structural composition and fully resolved definitions before function validation.

The concrete problems are distinct:

- Variadics supply a variable-length sequence of arguments without erasing their existing kinds.
- Elaboration assembles concrete logical declarations and exposes their completed shapes consistently to semantic consumers and lowering.

The combined brief correctly scopes variadics as necessary to the proposed pack-driven variable-length interface, not to every possible fixed schema or to ordinary lowering. Count-driven recursive construction remains an alternative for uniform fields; fixed composition remains useful without packs. This avoids turning a selected interface into an unsupported universal prerequisite.

The actual trait probe establishes a concrete reason to require an effective-member inventory: successful lookup currently does not imply complete graph enumeration. It does not demonstrate that the complete proposed feature is already implemented, and both drafts preserve that distinction.

Authorized work remains documentation and review artifacts. Compiler, parser, evaluator, graph, native runtime, backend and external dependencies remain reference-only. No unauthorized implementation expansion or new infrastructure prerequisite was established.

## 1. Findings

### [P3-1] Supporting recursive example omits the existing bodyless-module terminator

**Owner:** Elaboration supporting example.  
**Location:** `dev-docs/RecordComposition-RecursiveExample.md:8`; referenced by the combined review brief as supporting evidence.

The example declares:

```garns
module Fields<value N:Integer>
```

The current module production requires either a body or `;` (`garns/grammar.lark:23`). The example expressly identifies structural inclusion, computed names and decimal conversion as proposed features while presenting the existing specialization system as its driver. Its missing terminator therefore introduces an unrelated, unadvertised syntax change.

**Impact:** A reader copying the illustrative example encounters an additional syntax failure even after accounting for the advertised proposed features. The main variadic and elaboration examples already use the bodyless terminator correctly.

**Required correction:** Add the semicolon to the supporting example’s primary declaration.

**Closure check:** Verify the example reads `module Fields<value N:Integer>;` and agrees with the existing bodyless-module production. The future composition example need not pass today’s compiler.

This bounded documentation defect does not block exploratory acceptance.

## 2. Invariant analysis

### Surface and syntax

The leading ellipsis introduces a heterogeneous binder, while the trailing ellipsis expands an existing binding. The examples visibly distinguish capture, forwarding and typed positional consumption.

The empty application is explicitly proposed rather than incorrectly presented as currently supported syntax. Computed identifier brackets are likewise marked provisional, with an express requirement to test conflicts against existing indexing syntax and strict LALR parsing.

The supersession notice makes alias ID inactive. Neither draft revives implicit substitution of ordinary identifiers. Type entities remain preferable to string-mediated type lookup when the type is already available.

### Heterogeneity does not erase admission rules

Variadic capture preserves element categories and validates formation without requiring a single common kind. Consuming fixed formals then enforce expected categories. This distinguishes:

- A well-formed heterogeneous argument that does not match one candidate pattern.
- An independently invalid explicit argument that remains a hard error.
- A dependent substitution failure governed by the existing causal boundary.

Forwarding preserves bindings rather than reparsing spellings. Packs remain distinct from runtime lists, and repeated elements retain their order and identity.

### Recursive specialization is internally coherent

The `Pairs` example has an empty full specialization and a partial specialization consuming a type/string pair plus the remainder. The primary is bodyless, preventing accidental fallback for malformed sequences. A selected-body error remains hard; unsuccessful pattern matching does not gain permission to retry after entering a body.

The elaboration example consumes bound field-specification modules using the same head/remainder interface. Its tail-first composition reverses the apparent input field order; the document explicitly states that outcome instead of silently claiming input order is preserved by composition.

### Ordering and optional features remain visibly unresolved

The variadic draft does not invent a parameter-count ordering algorithm. It reserves exact structural comparison for overlapping pack patterns and explicitly defers decisions about elementwise expansion, multiple expansions, indexing and unknown-length representation.

These are significant prerequisites for an implementation specification. Their presence as open decisions does not contradict the present exploratory scope, and this GO must not be recorded as choosing them.

### Staging avoids a false global barrier

Elaboration’s three stages are described as dependency layers per application. Existing stable lexical declarations and formal bindings remain available before the completed effective table. The design therefore does not require every program name to be resolved before any lookup can occur.

The document also preserves guard ownership and existing selected-body barriers. It does not introduce a late backend stage that validates logical field references only after SQL naming.

### Composition preserves owner distinctions

A composed record gets its own identity without acquiring subtyping or storage allocation. Contributed member references are to follow effective identities; external lexical references retain their bindings. Resource identity and storage contracts are not automatically cloned with value fields.

Source/self rebinding, diamond semantics and metadata combination remain explicitly unresolved. The document does not falsely claim that the current probe proves them.

### Evidence and consumer agreement

The independently rerun probe supports the stated lookup/enumeration and precedence gaps. The flat control supports the intended completed-record pipeline. Explicit SQL mappings and absence of database execution are disclosed.

Requiring one effective-member view across lookup, validation, graph visitors and lowering directly addresses the observed problem. The draft does not inflate the passing probe into proof of arbitrary composition, migration execution or stored-procedure generation.

## Integration assessment

The seam between the documents is coherent:

1. Variadics own argument-sequence capture, typed unpacking and forwarding.
2. Elaboration consumes those bindings to select contributions, compute names and assemble concrete declarations.
3. Final validation and graph publication precede backend lowering.

No elaboration-specific operation is required to make the standalone variadic forwarding and specialization examples useful. Conversely, elaboration does not claim that packs alone generate names or merge fields.

A future variadic NO-GO would block implementation of the proposed pack-driven elaboration interface. An elaboration-specific defect need not invalidate a sound standalone variadic contract. Separate per-document verdicts are therefore appropriate.

## 3. Risks and next action

These verdicts do not certify implementation readiness. Pack ordering, expansion scope, graph representation, exact computed-name roles, deduplication, reference rebinding and metadata policy still need operator/design decisions before an implementation plan can be precise.

The next action is to merge this report with the independent Safety report, retain separate document decisions, and record exploratory acceptance only within that scope. Correct P3-1 alongside normal document maintenance.
