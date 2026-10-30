# Variadics/elaboration argument-classification amendment

30 October 2026. Documentation-only amendment after exploratory acceptance.
This is a new review object, not remediation of a previous NO-GO. Its initial
review has exactly two replacement peer-blind reviewers and a separate maximum
of two remediation rounds. The earlier dual exploratory GO and all original
reports remain unchanged; this is not an attempt to reset a failed review loop.

## Authority and scope

The operator supplied informal follow-up comments identifying argument-kind
classification and related specification gaps. The owner proposed classifying
arguments from constant evaluation or resolved declarations, keeping dependent
bindings pending and enforcing expected kinds at typed consumption. The operator
agreed, described Integer/module/Boolean consuming specializations, explicitly
requested the clarification and reviewer responses, then approved incorporating
the single-binding/no-reinterpretation clarification while leaving qualifiers
open. These are the authority for the amendment, not the informal agent's rating
or the earlier GO reports.

Editable documents: VariadicTemplates-DRAFT.md, the matching dependency/staging
paragraphs in Elaboration-DRAFT.md, this amendment and review artifacts. Existing
compiler/shared services/grammar/runtime/graph are reference-only. No implementation,
new intent evaluator, qualifier grammar, backend work or source corrections.

This amendment is materially more precise about the proposed shared argument
formation contract, so fresh Consistency/Safety reviewers replace the initial
reviewers for this new object. There are still only two reviewers, each assessing
both drafts with separate per-document verdicts and integration assessment.

## Comment disposition and closure matrix

| Input | Disposition in amended draft | Required review trace |
|---|---|---|
| A neutral pack has no formal to assign kinds | Add context-independent formation/classification with one canonical concrete kind/identity; defer genuinely dependent bindings. | Types, aliases, literals, named constants, modules and applications classify once; later candidates never trigger a different-kind retry. |
| Names might collide across categories | Preserve existing single scope map and lexical shadowing. Duplicate locals/ambiguous inherited or imported bindings remain errors. | Inner value over outer type, type/value/module duplicate locals, inheritance ambiguity; no expected-kind tie breaking. |
| Family versus empty application | Explicitly distinguish unapplied generic families and explicit empty applications, including identity; do not autoapply defaults. | Both captured together; distinct identities/category state and typed-consumer outcomes. |
| Early applications have failures/effects | Concrete explicit nested application formation is hard before outer filtering; dependent formation stays pending, existing contexts/budgets and selected-body barriers remain. | Nested no-viable/error/ambiguity/cycle/resource cases; speculative publication does not leak. |
| Qualifiers lacked a demonstrated need | Leave qualifier grammar unselected. Ordinary single-binding classification and positioned errors are sufficient for this amendment. | No example or claimed escape relies on undocumented qualifiers; typed empty values require real known type information. |
| Scalar specialization arity conflicts | Document the precise extension: fixed primary slots plus a sequence pattern for the trailing pack slot. | Pairs has one pack parameter with multiple sequence positions; fixed prefixes cannot be skipped. |
| Defaults before packs | Add examples and explicit no-skip consequence. | Defaulted fixed position, supplied fixed position, remaining tail and wrong-kind fixed actual. |
| Forwarding versus deduction mismatch | Add context table and selected-body forwarding example. | Wrong-kind candidate is nonviable; same mismatch inside selected non-alias body is hard. |
| Intent-typed value admission | Separate the proposed fail-closed pack-consumption rule from current adapter behavior: promoted canonicalization and nominal compatibility differ from candidate constant-type admission. No silent proof of unsupported predicates; future predicate evaluation remains open. | Unsupported type/operation remains hard. No claim arbitrary intent predicates are currently evaluated. |
| Text/String terminology | Use Text for public language types; explain StringValue as implementation representation. | No accidental second public string type or conflation of type entities with values. |
| Grammar feasibility | Add exact empty-application and ellipsis/member-boundary closure cases. | Acknowledge unmeasured feasibility; no proposed grammar implementation success. |

These are specification traces and future minimum tests, not claims that the
new syntax runs in the present compiler. No production source change was needed.

## Review deliverable and limits

Each reviewer returns separate **Variadic templates GO/NO-GO** and **Elaboration
GO/NO-GO** plus integration assessment. Check whether this amendment actually
closes each claimed gap and preserves causal failure, identity, pending and stage
contracts. Attribute new findings to an owner and distinguish blocking concrete
contradictions from explicitly remaining design choices.

The initial object accepted exploratory coherence only. This amendment also does
not resolve every listed policy decision or certify implementation readiness.
In particular, structural ordering, advanced expansion, dependent pack API,
composition rebinding/deduplication and metadata policy remain open. Ordinary
lowering remains independent. Reference baseline and original user authority
remain in VariadicsElaboration-ReviewBrief.md. No current peer report access.
