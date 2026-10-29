# ExpressionValues Templates Gate 2 — CODE-AXIS EVIDENCE ADDENDUM

**Review object:** Gate 2 final remediation at `bd6244e70260958b2717e9abb63afe59c02839c3`.

**Baseline:** `D:/projects/limbo/garns-wz/garns`; HEAD verified at start and completion as `bd6244e70260958b2717e9abb63afe59c02839c3`. No source correction occurred.

**Date:** 29 October 2026

**Axis:** Code. Independent, adversarial, read-only continuation by the same round-2 reviewer. No current State report was accessed. Filed verbatim by the lane owner.

**Revised verdict: NO-GO** — one new local P2 compatibility defect blocks Gate 2. This addendum supersedes the original round-2 Code verdict; the original report remains historical evidence. Remediation round 2 is exhausted, so this is a stopped gate, with no third remediation proposed.

---

## 0. Evidence base

The owner supplied newly completed broader regression evidence: 497 tests, four failures and one skip. I independently ran the expressly authorized command:

```powershell
$env:PYTHONPATH='tests'
../.venv/Scripts/python.exe -B -m unittest test_references
```

Result: **22 tests run; four failures**, in **10.796 seconds**:

| Test | Independently reproduced failure |
| --- | --- |
| `test_default_callback_counts_context_slot_but_not_other_slot` | Reported occurrence belongs to `usedClock`, while the expected unused slot is `unusedClock`. |
| `test_method_without_type_parameter_still_belongs_to_its_signature_instance` | Two unused `ping` occurrences instead of one. |
| `test_templated_signature_reports_concrete_types_and_exact_used_instance` | Missing receiver-qualified used edge for `accept(value: Text): Text`. |
| `test_using_one_context_method_does_not_satisfy_its_other_methods` | Two missing-callable findings instead of one. |

Inspected:

- `resolver.py:524–531`, including the round-2 reference reconstruction.
- `references.py`, particularly `receiver`, `called`, `expression`, `context_methods` and report reachability.
- `model.py:115–136`, defining `Ref` with `eq=False` and a separate semantic `identity()` method.
- The four complete reproductions in `tests/test_references.py:152–214`.
- Relevant reference-observer call sites in `semantics.py`.

A no-write instrumented analysis probe using the existing `provider.used()` fixture reported:

```text
CALL used registered_object False
same_symbol_entries [(False, True, 'provider')]
```

The stored method reference and returned method reference are different Python objects with equal semantic identities. The report incorrectly identifies both `used` and `unused` as missing callable uses.

As a diagnostic counterfactual only, an in-memory wrapper transferred an already-recorded receiver association onto the returned method reference when their semantic identities matched uniquely. All four failing tests then passed in 2.361 seconds. No files were changed; this counterfactual is causal evidence, not a proposed production implementation.

No writes, git mutations or backend/database operations occurred. HEAD remained unchanged.

## Problem, requirement provenance, and scope

The authorized outcome requires shared template/context integration while preserving supported check/analyze behavior and existing reference consumers. The original round-2 correction explicitly changes successful reference rebuilding and therefore must preserve the observer associations attached to those references.

This is a demonstrated regression introduced by the correction range, not a request to complete the deferred Gate 3 visitor inventory. Existing supported context-method reference behavior fails because the new reconstructed reference loses an association registered immediately before reconstruction.

A localized correction at the observer/reference handoff is sufficient. No dependency, infrastructure, backend or broader reference architecture change is necessary.

## 1. Findings

### [P2-4] Rebuilding a method reference after registering its receiver loses executable-use tracking

**Classification:** Local root cause: reference-adapter reconstruction fails to preserve an object-keyed observer association. This is one root causing all four reproduced failures, not four independent roots.

**Location:** `garns/frontend/resolver.py:524–531`, specifically:

```python
self.references.receiver(result, ref)
return replace(result, substituted=result.substituted | ref.substituted)
```

Consumers are `garns/frontend/references.py`, particularly `receiver`, `called` and `expression`. `Ref` is declared with `eq=False` in `model.py`.

**Violated invariant:** Successful reference rebuilding must preserve both causal substitution evidence and the receiver association required to attribute executable method use to the exact required context slot and selected instance.

**Reproduction:**

```garns
module Data {
    signature Context {
        function used():Text
        function unused():Text
    }
    requires context provider:Context
    operation run() {
        returns {provider.used()}
    }
}
world App {
    create Data as data
}
create App as app
build mainBuild {
    world app
}
```

Analyze through the existing reference-analysis entry point.

Expected: only `unused` receives `E_REFERENCE_FUNCTION`.

Actual: both `used` and `unused` receive the finding.

**Failure sequence:**

1. `Resolver.member` resolves the context method.
2. `References.receiver(result, ref)` stores its receiver under the resolved `Ref` object.
3. The new `replace` constructs and returns another `Ref`.
4. `Ref` equality and hashing use object identity because its dataclass declares `eq=False`.
5. `References.called` cannot retrieve the receiver using the returned object; `References.expression` likewise fails its receiver-map membership check.
6. The receiver-qualified method-use edge is omitted, so coverage incorrectly reports an executed context method as unused.

The instrumented probe confirmed an absent object-keyed association despite equal semantic identities. The diagnostic in-memory association transfer made all four regression tests pass.

**Impact:** Supported analysis produces false missing-callable diagnostics and omits exact receiver-qualified method edges. Templated signature instances lose correct executable-use attribution. This is a concrete compatibility and diagnosability defect in the reference propagation changed by the final remediation.

**Required correction:** Ensure receiver registration refers to the final returned method reference, or explicitly preserve the association when rebuilding it. Retain the new substitution tokens and exact slot/instance isolation. Do not compensate by broadly satisfying every method or every instance of a signature.

**Closure/regression evidence required:** The four named existing tests must pass on an actual corrected settled tree, together with `test_references` and the focused Gate 2 group. Verify the returned method reference has the registered receiver, the executed method has its receiver-qualified edge, and unused sibling methods, context slots and selected instances remain independently diagnosed.

The remediation cap prevents treating this required correction as authorization for another patch round.

## Prior-finding closure table

| Finding | Status after this addendum |
| --- | --- |
| Code P2-1: specialization declaration-kind mismatch | **Closed**, unchanged from the independently verified round-2 report. |
| Code P2-2: chained reference causal evidence | **Closed** for the original counterexamples. P2-4 is a separate observer-association regression introduced while repairing reference reconstruction. |
| Code P2-3: general alias publication conflated with schema types | **Closed**, unchanged from the independently verified round-2 report. |
| Code P2-4: reconstructed method reference loses receiver association | **Open; blocks Gate 2.** |

## 2. Invariant analysis

The original 166-test focused gate passed, but omitted the reference-analysis group that independently exposes this regression. Its passing result therefore does not establish compatibility of the changed observer handoff.

Causal substitution-token propagation and receiver attribution are separate invariants. The corrected reference carries the tokens, but the observer retains its association with the discarded object. Equal canonical or semantic identities do not repair a dictionary keyed by object identity.

The four failures share this same concrete root. The in-memory counterfactual supports that classification without changing the reviewed tree.

**New-root classification:** one local root; zero architectural roots. The recorded ledger consequently increases from one architectural and ten local roots to **one architectural and eleven local roots**, subject to the lane owner’s merged accounting.

## 3. Risks and next action

The Code verdict is **NO-GO** at the unchanged settled tuple. Existing Code findings remain closed, but P2-4 blocks acceptance.

This is the second and final remediation round. The next action is to record Gate 2 as stopped and report the unresolved defect to the operator for disposition. No third remediation is proposed.

HEAD remained `bd6244e70260958b2717e9abb63afe59c02839c3` at completion.
