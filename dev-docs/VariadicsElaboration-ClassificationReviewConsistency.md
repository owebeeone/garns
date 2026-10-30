# Variadics/elaboration classification amendment — CONSISTENCY-AXIS REVIEW

**Review object:** The argument-classification amendment to `dev-docs/VariadicTemplates-DRAFT.md` and `dev-docs/Elaboration-DRAFT.md` at member revision `759e3bb747c3aaa59df5329704b980420d9a2460`. Documentation-only, post-exploratory-acceptance amendment.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `759e3bb747c3aaa59df5329704b980420d9a2460`; workspace `D:/projects/limbo/garns-wz` at `ce461c48ccd9d858edfc71eb7bd0dc4ccfcbb41b`. Documents were read through immutable Git objects; reference implementation excerpts were read from the verified unchanged checkout.  
**Date:** 30 October 2026.  
**Axis:** Consistency plus Surface: classification, typed consumption, reference-contract agreement and the elaboration dependency seam. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Variadic templates: GO** — no blocking findings; one P3 concerning attribution of current intent-admission behavior. This accepts the amendment’s exploratory contract, not implementation readiness or unresolved syntax choices.

**Elaboration: GO** — no findings established in its amended dependency/staging contract.

---

## 0. Evidence base

Read the complete canonical `VariadicsElaboration-ClassificationPromptConsistency.md`, applicable workspace/member instructions and the review-loop skill.

Verified the exact member/workspace tuple at review start and end. Both remained unchanged. Also verified these draft blobs:

| Document | Blob |
|---|---|
| `VariadicTemplates-DRAFT.md` | `dbeb4d7273e6e2d24822088e14e3e3d5dbb22cc9` |
| `Elaboration-DRAFT.md` | `f418216ab826612970b7eaea2a0d96c2bc875319` |

Read:

- Both current drafts in full, beginning with their syntax/examples before the authority and amendment brief.
- `VariadicsElaboration-ClassificationAmendment.md`, complete.
- `VariadicsElaboration-ReviewBrief.md`, complete.
- Changed range `99ed3abde9ad54c8d87ecdb713153d933bad4677..759e3bb747c3aaa59df5329704b980420d9a2460`, concentrating on the draft amendments.
- `TEMPLATES.md`, including current scalar-pattern arity, values, nominal identity, aliases, requirements and failure boundaries.
- `LALR-CST-Contract.md`, including neutral reference syntax, explicit applications and deterministic parsing requirements.
- `ExpressionValues-DRAFT.md`, especially its normative immediate-substitution table and closure cases.
- Reference implementation for scope insertion/lookup, formal-aware argument formation, canonical type descriptions, intent compatibility and graph field enumeration.
- Existing composition probe and its supporting evidence.

Independently executed the permitted existing-feature probe:

```text
../.venv/Scripts/python.exe -B tools/probes/record_composition.py
```

It completed successfully through both installed engines and reproduced the documented trait/graph gap, flat-record SQL success, distinct instance identities, positioned missing-member error, repeated-conformance behavior and local-over-trait precedence.

No proposed variadic or elaboration syntax was executed. No source files were modified, no builds or installations were run, and no Git state was mutated. No current peer report was accessed.

Final status contained only the two generated classification review prompts as untracked files; the tracked diff was empty.

## Problem, requirement provenance, and scope

The operator-approved direction is a heterogeneous pack whose arguments are classified by evaluation or resolution, with expected-kind admission performed by consuming typed formals. The operator subsequently approved the no-reinterpretation and single-binding clarification while leaving qualifier syntax open.

The concrete problem was that the earlier phrase “preserve kinds” did not specify how neutral argument syntax acquires a kind independently of a consuming formal. Related comments identified family/application identity, scalar-versus-pack pattern arity, positional defaults, nested application failures and constrained value admission.

This amendment addresses those deficiencies in documentation. It does not claim the existing formal-directed binder already implements context-independent pack formation. It retains the separate utility of variadics and limits their necessity to the proposed pack-driven elaboration interface, rather than ordinary lowering or every fixed schema.

The localized route remains extension of shared formation, binding, substitution and selection owners. Compiler source, parser/native runtime, graph implementation, backend and external dependencies remain reference-only. No unsupported infrastructure prerequisite or unauthorized implementation expansion was established.

Treating this as a new post-acceptance amendment rather than remediation of an earlier NO-GO is accurately recorded. The previous acceptance was explicitly exploratory, and its reports remain unchanged. The amendment does not claim that an earlier GO approves these new rules.

## 1. Findings

### [P3-1] Intent-admission paragraph overstates the existing unsupported-diagnostic guarantee

**Owner:** Variadic templates.  
**Location:** `dev-docs/VariadicTemplates-DRAFT.md:353–362`, particularly lines 356–359; corresponding baseline-preservation wording in the amendment’s intent-admission disposition.

The paragraph correctly requires that unsupported intent checks must not be silently treated as successful base-type admission. However, it attributes that outcome to the existing shared constant-type owner and an existing unsupported-type/operation diagnostic.

The inspected promoted path is more nuanced:

- `garns/frontend/constant_values.py:25–33` calls `canonical` before describing a constant parameter’s type.
- `garns/frontend/templates.py:309–319` canonicalizes an intent with a declared underlying type to that underlying type.
- `garns/values/types.py:5–16` therefore need not see the original intent at all when its underlying type is a supported scalar.
- Subsequent formal compatibility remains a separate check in `templates.py:240–261`; its nominal intent branch at lines 431–445 can reject compatibility through `E_CONSTRAINT`.

Consequently, the current implementation does not establish the blanket unsupported-intent diagnostic described by the paragraph. This review did not run an unlisted synthetic intent probe; the conclusion is a static call-path trace, not a claim of reproducing a particular runtime diagnostic across both routes.

**Impact:** A future implementer could mistake the proposed fail-closed intent-admission requirement for behavior already supplied by the shared constant-type service, or write closure assertions against the wrong existing diagnostic boundary.

**Required correction:** Separate the proposed rule from the observed baseline. State that existing constant-type formation can canonicalize to an underlying scalar, while compatibility and intent semantics have separate admission paths. Retain the proposed prohibition on silently ignoring an unsupported constraint, but label any new explicit unsupported-intent rejection as a proposed check requiring implementation and cross-route evidence.

**Closure check:** Trace both frontend routes for an intent-typed constant formal and document their actual baseline behavior. Ensure the draft distinguishes that evidence from the proposed consumption rule. No compiler change is required to correct this attribution.

This is a bounded documentation defect. It does not refute the amendment’s core classification model or block exploratory acceptance.

## 2. Amendment comment-closure assessment

| Comment or gap | Verified disposition |
|---|---|
| Neutral argument syntax has no formal to supply its kind | **Addressed.** Lines 109–154 define independent concrete classification from evaluation or resolved entities and expressly distinguish this new formation rule from today’s formal-directed binder. |
| No reinterpretation | **Addressed.** Lines 111–118 prohibit retrying another category, alias target, lexical binding or implicit application. Lines 401–404 require an instrumented test that detects a second-kind formation attempt. |
| Name collisions and category namespaces | **Addressed.** Lines 156–167 preserve one ordinary name map, duplicate errors, nearest lexical binding and existing inherited/import ambiguity. Expected-kind matching does not choose a different binding. |
| Family versus empty application | **Addressed.** Lines 169–181 distinguish unapplied families from explicit zero-element applications, including canonical identity and default-application behavior. |
| Early application failures and effects | **Addressed.** Lines 183–203 acknowledge nested selection/instantiation, preserve explicit-call-site hard errors, retain dependent pending behavior and existing selected-body, speculation and resource barriers. |
| Unjustified qualifier escape hatch | **Addressed.** Lines 205–213 leave qualifiers unselected and do not depend on them for successful examples. Under-specified concrete formation is diagnosed rather than guessed. |
| Scalar pattern-arity rule | **Addressed.** Lines 257–274 state the extension: fixed primary slots remain scalar; the trailing primary pack is represented by the remaining sequence pattern. Existing nonvariadic rules remain unchanged. |
| Defaults before a pack | **Addressed.** Lines 239–253 give three positive examples and the wrong-kind second-actual case, explicitly prohibiting skipping a fixed slot into the pack. |
| Forwarding mismatch versus candidate mismatch | **Addressed.** Lines 335–351 place the two outcomes adjacent in a context table and example. Selected-body forwarding does not become outer candidate fallback. |
| Intent-typed value consumption | **Normative intent addressed; baseline attribution needs P3-1 correction.** The draft does not silently declare arbitrary intent predicates evaluated, but its description of the current unsupported diagnostic is too strong. |
| Text/String terminology | **Addressed.** Public language rules use Text, while lines 152–154 explain StringValue and ValueKind.STRING as implementation terminology. |
| Concrete grammar cases | **Addressed as obligations, not proven feasibility.** Lines 424–426 name empty applications and ellipsis/member-token boundaries and require strict LALR plus Python/native parity. |

## 3. Invariant and Surface analysis

### Classification is independent of candidate order

The amendment makes one concrete classification and canonical identity a prerequisite to matching. Typed formals test compatibility against that binding; they cannot reinterpret the same concrete argument to make another candidate succeed.

Known type entities, values, module definitions, applied modules, families and components retain their distinctions. A type entity named Integer is expressly different from the Integer value 42. Pending elements retain their environment and causal evidence rather than becoming fabricated completed bindings.

This closes the central conceptual gap without reintroducing homogeneous pack forms.

### Lexical lookup is not expected-kind search

The existing resolver’s single name map and ordinary lexical lookup support the stated model. An inner value does not disappear merely because a specialization wants a type. Duplicate local declarations remain duplicate declarations, and existing inherited ambiguity remains ambiguity.

The draft does not invent a separate type namespace, category-based fallback search or qualifier tie-breaking rule.

### Empty application is not implicit family application

The explicit `Generic` versus `Generic::<>` example exposes the distinction at the surface. The rule also excludes implicit application of defaultable families during heterogeneous capture.

This is appropriately identified as new pack-formation behavior. The draft does not claim the existing scalar module binder’s default-application convenience already implements it.

### Failure permission follows context

The new application section preserves the controlling immediate-substitution rules:

- An invalid concrete nested application supplied by an external caller is hard before outer candidate selection.
- Genuinely dependent formation remains pending.
- Existing immediate substitution contexts retain causal rejection permission.
- Entering a selected non-alias body retains the hard barrier.
- Ambiguity, cycles, unsupported operations and resource exhaustion cannot become kind mismatch.

The new consumption table makes plain that the same well-formed Text binding may reject a type-consuming pattern but cause a hard error when forwarded into a typed destination from an already selected body.

### Context-dependent empty values are not retrospectively typed by selection

An empty list without a known element type is not assigned whichever type a later candidate prefers. A supported already-typed binding can supply the required information; otherwise concrete capture is diagnosed.

The potential future type-ascription surface remains explicitly open. This is a coherent limited policy, rather than an undocumented use of the proposed qualifier escape hatch.

### Pattern arity and defaults are concrete enough for the examples

The sequence-pattern extension explains why `Pairs::<T, Label, Rest...>` can correspond to one primary pack parameter. Fixed primary slots cannot be swallowed by the sequence pattern.

The fixed-prefix examples also expose the consequence of positional binding: an actual fills the defaultable scalar slot before any tail pack. No skip marker or named-template-argument feature is smuggled into this amendment.

Exact ordering of more complex overlapping pack patterns remains open and is not resolved by parameter counting.

### Scope and evidence remain honest

Both drafts continue to label new syntax as proposed and implementation readiness as unestablished. The native/Python grammar requirement is an acceptance obligation, not a benchmark claim.

The existing composition probe still demonstrates a completed flat-record target and present trait limitations. It does not prove computed identifiers, arbitrary composition, migration-hint transfer or pack formation.

## Integration assessment

Elaboration’s amended stage-one text consumes the same classification contract rather than creating another classifier. It explicitly retains stable kinds, lexical lookup, pending environments and the application-failure boundaries.

The combined example passes already-bound Field modules to the heterogeneous pack. It requires typed module-head deduction and remainder forwarding, but not qualifiers, pack indexing, folds or elementwise expansion. Computed names and structural inclusion remain separate elaboration responsibilities.

No new dependency cycle was established. Variadic classification does not require record composition; the proposed pack-driven elaboration API depends on variadics. Ordinary database lowering remains separate.

P3-1 belongs to the variadic draft’s baseline description. It does not establish an elaboration defect or invalidate the shared direction.

## 4. Risks and next action

The drafts remain exploratory. Advanced expansion, complete structural ordering, dependent-pack representation, computed-name grammar, composition identity/rebinding, duplicate/diamond behavior and metadata policy still require decisions and later evidence.

The next action is to merge this report with the independent Safety report, retain separate per-document dispositions, and correct P3-1 without promoting exploratory acceptance into implementation readiness.
