# Canonical zip-failure implementation — acceptance verdict

Status: **accepted at GARNS `23c5bc19c33dc6d8a9c515c9c6c5a07fe153a802`, workspace `3bef33aba5ca238d5c43220861be24d5c770879a`, reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`, after Code and State both reported GO with zero open P0–P3 findings.** This accepts the authorized Rust canonical zip repair and closes the known phase-two failure-evidence blocker. It does not include phase-three application migration, a release or a push.

## Authority and scope

After the old implementation object's architectural stop, the operator authorized a separate design review, then explicitly authorized implementing the reviewed fix: “Okay, let’s proceed with the fix. Go.” The new implementation object is governed by the accepted `Resolver-ZipFailure-Design.md`, causal contract and qualified D-17/D-24/D-25. It does not reset or rewrite the historical stopped verdict.

Editable components were GARNS resolver internals, synthetic tests, developer evidence and GWZ checkpoint metadata. Taut, parser, grammar, values semantics, dependencies, public APIs and graph JSON stayed reference-only. No dependency or infrastructure change was required. The optional unsupported supports-valued-alias discovery remains separately documented in `Resolver-ZipFailure-Findings.md`; it was not promoted into a prerequisite or silently implemented.

## Review ledger

| Review | Settled GARNS | Code | State | Disposition |
| --- | --- | --- | --- | --- |
| 1 | `651d55ba` | GO | NO-GO; P2-1 mandatory zip sibling lost | Reproduced successful fallback; remediation 1 retained distinct mandatory failed checks. |
| 2 | `3bc6fea9` | NO-GO; P2-1 failed-index receiver check lost | GO; original sibling finding closed | Reproduced successful fallback; remediation 2 connected the existing required-check carrier at index recovery. Reviewer classified this as bounded integration, not another representation root. |
| 3 | `23c5bc19` | GO; Code P2-1 closed | GO; prior closures preserved | Both independently executed ownership, mandatory-sibling and index regressions, including controls and warm/query-order assertions. |

Four reviewers total were used: the initial peer-blind Code/State pair, then two fresh replacements when remediation 1 changed structured publication and the call graph. The same replacement pair performed the focused final re-verdict. At most two reviewers ran per revision. Both axes independently checked problem provenance and component authority. All six reports are filed verbatim; prompts were generated from the canonical review-loop template. There was no blind convergence on the two newly discovered implementation gaps: State found the sibling loss and Code subsequently found the index seam.

Two remediation patches resolved all findings. No third-round architectural root was established. The separate malformed-import formatting checkpoint failed compilation before review dispatch, was corrected, and is recorded in the implementation brief rather than represented as passing evidence.

## Implemented responsibilities

- A failed zip retains every participating known length with its separate Shape cause, using the existing planner's lexical pack identity. Unknown packs stay pending.
- Runtime IDs and canonical recipe IDs are distinct. Canonical publication abstracts initial facts; transparent wrappers add shared lazy projection/rebase views rather than copying fact arrays.
- Required-check nodes retain separate failed operations and their diagnostics. A caller must be allowed to reject every mandatory check; unrelated operations' lengths are never merged and evidence union does not decide their conjunction.
- Caller classification uses the original seed permission basis before extra nested-probe decoration. Different fixed lengths require a hard mismatch. Owning boundaries select the appropriate hard diagnostic.
- Alias identity remains declaration plus meaningful immutable bindings. No caller-permission key, alias-body rerun or lineage mechanism is introduced. Visibility and explicit hard-body boundaries remain separate.
- Expansion, binder, receiver, scalar/description and retained-value recovery preserve structured obligations. Resource failures remain hard; successful immutable subprojections may be reused after an aborted classification without publishing a partial decision.

## Completed verification and exact attribution

| Evidence | Source applicability | Result |
| --- | --- | --- |
| `/tmp/zip-rem-all2.log`: normal `cargo test --manifest-path native/Cargo.toml -p garns_resolver --tests --no-fail-fast -- --test-threads=1`, isolated target directory | Broad representation/recovery checkpoint `3bc6fea9` | 56 targets completed: 517 unique tests passed, one declaration timing test failed, one pre-existing coarse-time test ignored. Exit 101 is retained; this was not an all-pass run. The child resource subprocess contributes an extra summary and is excluded from the unique count. |
| `/tmp/zip-final-focused.log` | Final reviewed `23c5bc19` | 54 unique tests passed, exit 0: review regressions, alias identity/access, probe sources, retained pack expressions and nested resources. The nested subprocess is not double-counted. |
| `/tmp/zip-declaration-timing-rerun.log` | Final reviewed source, unchanged declaration test and 6x threshold | Exact failing test passed in a separate one-test run after the broad run finished, exit 0. No timing threshold, sample size or test source changed. The prior failure remains documented; no definitive host-versus-source attribution is claimed. |
| `/tmp/zip-rem-unit2.log` and the broad run's 70-test unit target | Complete structured representation before the final index-only integration | Four new zip tests pass: all eight ownership masks in both orders and warm repeats; zero/unequal length permutations against an independent pairwise predicate; projection limit/retry/healthy recovery; and separate many-operation storage/projection. Deferred depth and operation count use 64/256 and retain the 4.5x work bound. |
| Red/green logs and both final review reports | Original counterexamples and final caller behavior | Original ownership regression is preserved unchanged. Sibling and index cases fail before repair and pass afterward, with pending/eligible/list/dependent-receiver controls, query orders and warm producer reuse. |
| Syntax-aware conditional-boundary scan | All 33 Rust files changed by this follow-up, including disabled module contents | Zero violations. Source whitespace checking passes with the repository CRLF convention. |

Verification is incremental: the broad run belongs to `3bc6fea9`; the sole subsequent production delta is required-check retention in `index_failed_use`, tested on the exact final source by the affected matrix and both independent reviewers. It would be inaccurate to call the earlier broad log a single all-pass run of `23c5bc19`. The broad timing failure has passing unchanged-bound rerun evidence, and the final narrow correction has current-source coverage. No fresh Python-wheel claim is made by this Rust-internal follow-up.

Fixed JSON goldens were not regenerated or changed. Taut and dependency manifests are unchanged. The reviewed `native` tree hash is `60ad9ae324d2cc8ead9f5c80d4655885acb77445`; the final evidence-only checkpoint preserves it. Broader existing conditional-compilation migrations are not claimed complete.

## Phase-two closure and next boundary

The original depth and mandatory sibling roots remain closed; the selected-witness architecture defect now closes through the separately authorized, reviewed implementation. Both final reviewers independently verified its original hard-error assertion. The Rust scheduler migration's known review blockers are therefore closed within its existing boundary. Historical reviews remain historical evidence rather than being edited into retrospective GO reports.

Phase-three Python application/CLI consumers remain separate and require the operator's next discussion. No merge, push, release or Taut implementation is performed by this acceptance checkpoint.

Process: `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
