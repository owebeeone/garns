# Variadics/elaboration classification amendment — SAFETY-AXIS REVIEW

**Review object:** Argument-classification amendment to `dev-docs/VariadicTemplates-DRAFT.md` and the corresponding dependency paragraph in `dev-docs/Elaboration-DRAFT.md`, at member revision `759e3bb747c3aaa59df5329704b980420d9a2460`. Documentation-only, post-exploratory-acceptance amendment.  
**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `759e3bb747c3aaa59df5329704b980420d9a2460`; workspace `D:/projects/limbo/garns-wz` at `ce461c48ccd9d858edfc71eb7bd0dc4ccfcbb41b`. Sources and controlling documents were inspected through immutable Git objects and the unchanged checkout.  
**Date:** 30 October 2026.  
**Axis:** Safety: argument formation, no-reinterpretation, causal failures, pending state, selected-body barriers, speculative publication, identity and elaboration staging. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Variadic templates: GO** — no P0, P1, P2 or P3 findings established for the classification amendment within its stated exploratory scope.

**Elaboration: GO** — no P0, P1, P2 or P3 findings established for the corresponding dependency/staging amendment.

These verdicts accept the amended exploratory contracts. They do not certify implementation readiness, choose remaining syntax/policy decisions, or establish that the proposed features run in the current compiler.

---

## 0. Evidence base

Read the complete canonical generated `VariadicsElaboration-ClassificationPromptSafety.md`, applicable workspace/member instructions and review-loop skill.

Verified the member/workspace tuple and both draft blobs at review start and end:

| Document | Verified blob |
|---|---|
| `VariadicTemplates-DRAFT.md` | `dbeb4d7273e6e2d24822088e14e3e3d5dbb22cc9` |
| `Elaboration-DRAFT.md` | `f418216ab826612970b7eaea2a0d96c2bc875319` |

Read:

- `VariadicsElaboration-ClassificationAmendment.md`, complete, including authority, scope and every comment-disposition row.
- `VariadicsElaboration-ReviewBrief.md`, complete.
- Both current drafts, complete, with particular scrutiny of variadic classification at lines 103–213; defaults and pattern arity at 239–274; typed-consumption failures at 335–362; amendment closure cases at 399–426.
- The complete draft changes in `99ed3abde9ad54c8d87ecdb713153d933bad4677..759e3bb747c3aaa59df5329704b980420d9a2460`.
- `TEMPLATES.md`, including current scalar binding, constant kinds, aliases, family selection and failure boundaries.
- The normative immediate-substitution table and closure cases in `ExpressionValues-DRAFT.md`.
- Reference implementations in `garns/frontend/resolver.py`, `garns/frontend/templates.py`, `garns/frontend/constant_values.py` and `garns/values/types.py`.
- Current grammar productions for template formals, nonempty argument lists and reference postfixes.

Independently ran the permitted existing-feature probe:

```text
../.venv/Scripts/python.exe -B tools/probes/record_composition.py
```

It exited successfully and reproduced the documented Python/native observations: trait lookup succeeds while graph enumeration omits trait fields; the explicit flat control generates both four-column probe tables with distinct identities; missing members produce positioned diagnostics; repeated conformance is accepted; competing trait fields are ambiguous; local members can win over trait members; authored syntax remains unchanged.

The probe does not execute proposed pack or computed-name syntax. No implementation success is inferred.

No files were written, no builds or installations were run, and no Git state was mutated. At final verification the tracked diff was empty. Only the two generated amendment prompts were untracked. The tuple and both draft blobs remained unchanged. No current peer report was accessed.

## Problem, requirement provenance, and scope

The concrete gap was that a heterogeneous pack has no scalar formal whose declared kind can direct formation. Saying capture “preserves” kinds did not specify how neutral actual syntax acquired those kinds. Follow-up comments also identified related ambiguity, application effects, scalar-pattern arity, defaults and consumption boundaries.

The operator approved classification by evaluation or ordinary resolution, preserving dependent bindings and checking expected kinds at typed consumption. The operator then authorized incorporating the clarification and obtaining reviewer responses. The amendment records that authority independently of the informal commenter’s severity labels or the earlier exploratory GO.

The remedy is appropriately localized: define one context-independent formation contract for heterogeneous capture, preserve existing scalar behavior outside packs, and align elaboration’s consumption of that contract. Optional qualifier grammar remains unselected rather than being introduced as an unexplained prerequisite.

The reference implementation supports the amendment’s factual premises:

- Ordinary insertion uses one map and reports duplicate local declarations.
- Existing scalar formation is formal-directed and includes module-default application behavior.
- Existing constant-type admission supports Text, Integer, Boolean and recursively typed lists; it does not establish arbitrary intent-predicate evaluation.

The draft correctly identifies the new pack formation contract as future work instead of claiming those existing owners already implement it. External dependencies, compiler source, parser/native runtime, graph and database services remain reference-only. No unsupported infrastructure prerequisite or unauthorized implementation expansion was established.

## 1. Comment closure matrix

This table verifies textual closure of the amendment’s claimed gaps. It is not implementation-test closure.

| Comment | Verified disposition | Status |
|---|---|---|
| Neutral capture lacks a formal to assign kinds | Lines 111–150 require one classification and canonical identity from evaluation/resolution, with explicit treatment of dependent and context-dependent values. | Closed for the amended exploratory contract. |
| Selection might reinterpret an argument | Lines 111–116 prohibit alternate categories, alias targets, outer bindings, implicit application and runtime execution after mismatch. Lines 401–404 require a formation-owner spy/instrumentation test, not only result comparison. | Closed. |
| Names may collide across categories | Lines 158–167 preserve the single local map, duplicate errors, nearest lexical binding and existing inherited/import ambiguity. Expected-kind lookup cannot choose another binding. | Closed. |
| Family versus empty application | Lines 169–181 give both forms together and require distinct category/application state and identity, without silent default application. | Closed. |
| Early application resolution has effects and failures | Lines 183–203 state that nested formation can select/instantiate, use existing effect/cache owners, remain within budgets, preserve pending state, and keep concrete explicit failures hard. | Closed. |
| Qualifier escape hatch is unspecified | Lines 205–213 leave qualifiers unselected and remove reliance on them. Concrete unresolved/ambiguous formation errors rather than guessing. | Closed by explicit deferral. |
| Scalar specialization arity conflicts with pack patterns | Lines 257–274 specify fixed slots plus a sequence pattern for the trailing pack slot and explain why `Pairs` still has one primary pack parameter. | Closed. |
| Defaults before a pack are surprising | Lines 239–253 provide defaulted, explicit-fixed, nonempty-tail and wrong-kind examples, with no skip marker. | Closed. |
| Forwarding and pattern mismatch have different failure ownership | Lines 342–351 state the context distinction and selected-body forwarding example. | Closed. |
| Intent-typed consumption is unspecified | Lines 353–362 require supported admission checks, prohibit silent base-type acceptance, retain unsupported-operation diagnostics and leave new intent-predicate execution open. | Closed within the stated existing-support boundary. |
| Text/String terminology is inconsistent | Lines 152–154 distinguish the public Text type from implementation `StringValue` terminology. | Closed. |
| Grammar checks are too general | Lines 424–426 name empty applications and ellipsis/member-token boundaries explicitly, without claiming feasibility results. | Closed as required future grammar coverage. |

## 2. Invariant analysis

### Classification cannot depend on which candidate is tried first

A concrete argument gets one kind and canonical identity before the outer candidate order can influence it. A type entity cannot become an Integer value merely because a value-consuming pattern is attempted next. Transparent aliases preserve targets; they do not supply alternate interpretations.

The required instrumentation test is useful: output-only tests could miss an implementation that tries multiple formations but eventually chooses the same candidate.

### Lexical shadowing cannot become expected-kind search

The proposed rules preserve ordinary binding selection. If an inner value shadows an outer type, a type-pattern mismatch cannot trigger a second lookup that finds the outer type. Duplicate local type/value/module declarations and existing inheritance ambiguity remain errors.

This closes both candidate-order dependence and a potential identity inconsistency between ordinary references and pack capture.

### Applications retain the existing hard-error barriers

A failing explicit nested application at a concrete caller cannot make the outer family’s candidate merely nonviable. The draft places that failure before outer filtering.

Within a permitted dependent immediate-substitution context, failure permission still follows causal evidence. Once a nested non-alias body is selected and entered, its hard barrier applies. Alias transparency, ambiguity, cycles, unsupported operations and budget exhaustion retain their accepted distinctions.

The amendment also recognizes that application classification may instantiate definitions and affect reference/cache state. It uses existing effect and publication owners rather than claiming classification is pure token inspection.

### Pending arguments cannot manufacture concrete identities

Dependent bindings retain syntax, environment, known constraints and causal evidence. They do not become empty packs, guessed categories or successful concrete applications.

The empty-list case is handled conservatively: missing element-type information cannot be supplied retroactively by whichever candidate is attempted first. An already-typed binding can supply a stable value; otherwise concrete capture fails explicitly. No unspecified qualifier is used to conceal the missing information.

### Family and application identity remain distinct

The bare family and its explicit empty application cannot collapse into the same captured identity. This is particularly important where defaults exist: capture cannot silently apply them and thereby change what later typed consumers receive.

The rule is a deliberate new capture boundary. The draft explicitly retains existing scalar binding outside packs instead of falsely asserting identical present behavior.

### Typed consumption does not become conversion

An Integer value, a Boolean value, an Integer type entity and a module remain different inputs. Typed pattern matching checks them; it does not coerce them.

Forwarding from a selected non-alias body into incompatible typed formals is hard. This differs correctly from an outer specialization’s interface mismatch. Unsupported intent admission cannot silently strip constraints or be treated as evidence that a value satisfies them.

### Identity and publication still constrain implementation

The unchanged identity section requires ordered element identities and formal binding structure. The new classification section supplies the missing precondition: those identities must be stable for concrete elements.

Pending/failed applications cannot be published as completed pack elements. Rejected speculative work cannot leave successful caches or references behind. These obligations remain compatible with elaboration’s prohibition on publishing an incomplete effective schema.

## Integration assessment

Elaboration’s amended first stage explicitly consumes the stable classification contract. It does not assign argument kinds according to whichever schema specialization appears useful. Dependent kinds retain environments, and concrete explicit nested-application errors retain their existing barriers.

The combined example needs bound module specifications, typed head/remainder matching and forwarding. It does not require qualifier syntax, arbitrary intent evaluation, pack indexing or advanced expansion.

Variadic capture remains independently useful. The amendment neither requires record composition to classify arguments nor makes ordinary database lowering depend on elaboration. No new dependency cycle or integration defect was established.

## 3. Risks and next action

The amendment closes the identified classification and adjacent textual gaps, but the drafts remain exploratory. Structural ordering of overlapping pack patterns, advanced expansion, dependent-pack representation, computed-name grammar, composition rebinding/deduplication and metadata policy still require decisions before implementation planning can be complete.

No new architectural root cause or blocking defect was established. The next action is to merge this report with the independent Consistency amendment verdict, preserving separate per-document dispositions and the earlier exploratory review history.
