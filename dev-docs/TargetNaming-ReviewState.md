# Target naming implementation — STATE-AXIS REVIEW

**Review object:** GARNS target naming implementation, `5b76e718d7b729ce47dd9f2a9b16b3c66c28e0ea..1719cf7c1269cf03e3df1539dc347a88f603fb05`; candidate for implementation acceptance.

**Baseline:** GARNS `D:/projects/limbo/garns-wz/garns` at `1719cf7c1269cf03e3df1539dc347a88f603fb05`; workspace `D:/projects/limbo/garns-wz` at `101c9d26d5cd074037f6c53aaa7ed8b9bee3b04c`. Sources were read from the matching working tree and committed Git diff. Both HEADs were verified at review start and end. No tracked working-tree changes were present.

**Date:** 29 October 2026

**Axis:** STATE — repeated access, selected ownership, sharing, failure isolation and state consistency. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings.

---

## 0. Evidence base

Read the entire canonical `dev-docs/TargetNaming-PromptState.md`, workspace/member `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill. Read both controlling documents: `dev-docs/ScopesAndMigrator-DRAFT.md` and `dev-docs/TargetNaming-Implementation.md`.

Inspected all changed files through the committed diff and relevant surrounding implementation:

- `garns/frontend/composition.py`: definition selection, creator frames, component publication and attachment registration.
- `garns/frontend/module_creation.py`: attachment binding, allocation order, failed-request caching, member scanning and result sealing.
- `garns/frontend/instantiation_context.py`: metadata maps, object registration and `finish()`.
- `garns/frontend/resolver.py`, `semantics.py`, and `target_naming.py`: initialization, selected resource checking, attachment validation and cleanup.
- `garns/resolved_graph/api.py`, `adapter.py`, and `__init__.py`: attachment contracts, ownership traversal, resource lookup and compatibility defaults.
- `garns/grammar.lark`, `TEMPLATES.md`, illustrative naming library and all 186 lines of `tests/test_target_naming.py`.

Also inspected supporting selected-world analysis, reference identity, candidate binding and bound-module freezing.

Ran the permitted focused command:

```text
../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_target_naming.py
```

Result: **9 tests passed**.

Ran additional read-only, in-memory Python probes:

1. Shared parameterized resource with both `target_name` and provider `target_scope`, consumed by two differently scoped worlds. Repeated world enumeration, resource access, attachment reads and `find()` three times.
2. Valid–invalid–valid parameterized creation sequence, checking surviving metadata and resolver cleanup.
3. Invalid attachment expressions `Missing`, `Tag<1>` and `Integer`, each followed by a valid creation, through both frontend routes.
4. Candidate metadata/result frozen-state checks.

No files were written, no builds or full-suite runs were performed, and no peer report was accessed. End verification reproduced both exact baseline SHAs; workspace status remained clean and member status contained only the explicitly excluded untracked documents/prompts.

## Problem, requirement provenance, and scope

The operator authority reproduced in the canonical prompt requests optional `target_scope` creation suffixes and `target_name` resource headers as ordinary bound modules, preserving logical identity and structure and exposing attachments through the explorer. The concrete missing capability was retaining and exposing those bindings independently of physical naming interpretation.

The implementation addresses that gap with localized grammar additions, existing binding/selection services, metadata records and graph accessors. Both frontend routes retain the attachments. The import-aware resolver supplies graph exposure; the standalone candidate continues to reject imported documents and report unsupported resource semantics explicitly.

No dependency upgrade, infrastructure change or backend prerequisite is introduced. The changed components fall within the authorized grammar, frontend, graph API/adapter, tests, examples and documentation boundary. External packages, backend interpretation, migration code and the legacy renamer were not changed.

A separate naming evaluator or metadata component hierarchy was unnecessary: inspection and the focused tests demonstrate that the existing binding machinery supplies defaults, aliases, forwarding, constant values and specialization. The localized approach is sufficient for this deliverable.

Physical name composition, separators, backend support checks, collisions, migration artifacts and automatic naming remain deferred. Their absence does not block the authorized frontend result. The original operator mandate was supplied through the canonical prompt; this review does not independently attest to conversation history beyond that supplied authority.

## 2. Invariant analysis

**Creation attachments use the creator environment.** Both implementations resolve the suffix using the creation declaration’s lexical scope and enclosing bindings before publishing its selected component. Tests exercise forwarded values and module parameters. Separate selected instances retain their own evaluated metadata.

**Resource attachments retain selected context.** Resource metadata is keyed by resolved reference identity in the promoted resolver and owning occurrence in the candidate. The parameterized-resource tests preserve distinct values between instances. The additional shared-resource probe retained its provider’s `"Shared"` name in both worlds.

**Ownership follows the selected provider.** Scope traversal uses actual instance prefixes. The shared-resource probe repeatedly returned only the provider scope at `('Shared',)`, never either consuming world’s scope. `find()` and enumeration returned equal resource identities throughout.

**Metadata binding does not allocate metadata components.** Attachment records hold ordinary bound module references. The focused component-count assertion and allocation-path inspection found no separate metadata component allocation. Logical resource names and structured paths remain available.

**Failures remain diagnostic and isolated.** Each invalid-attachment probe produced a diagnostic and retained exactly the subsequent valid attachment; the invalid creation did not publish its own successful metadata. Resolver `active_refs` and `checking` were empty after these failures. The valid–invalid–valid sequence preserved both valid selected bindings. Open-definition records observed during `Resolver.run()` remained separate from selected-instance records.

**Repeated reads preserve attachment meaning.** Repeated resource enumeration, `find()`, scope access and resource-name access preserved identities, owner paths and evaluated values across both consuming worlds. Accessors construct views without modifying stored attachment records.

**Candidate records seal.** Candidate results and retained bound-module metadata reported frozen state. The focused test rejects writes to the scope map; attachment origins reject mutation through the graph API.

**Incomplete analysis cannot become a successful graph.** `from_documents()` rejects diagnostics or incomplete reports before returning a graph. Candidate results remain explicitly diagnostic-bearing and retain their existing limitations.

There are no new database writes, filesystem persistence operations, locks or restart transitions in this diff. Consequently, no new durable-write ordering or crash-recovery state machine requires acceptance here.

## 3. Risks and next action

Backend policy interpretation and collision handling remain unimplemented by design. Candidate resource semantics and import loading remain limited as documented. This review used focused tests and targeted probes; full regression evidence belongs to the lane owner’s gate.

The next action is to merge this independent GO with the other axis’s verdict and the required regression evidence for the same settled tuple.
