# ValidationInputs — STATE-AXIS REVIEW

**Review object:** DRAFT validationinputs.gyld.py, GARNS 63fe271a66febdcd6247111307308a85455427b6, GWZ 56ba6dde4fcadc42266e41367e0f36ece1ba6c02  
**Baseline:** GARNS 7cfba65, GWZ 1744002, committed diffs and `git show`. Tuple verified twice.  
**Date:** 2026-12-22  
**Axis:** Deferred state and fail-closed checking. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on resolving P2-1 as specified.

## 0. Evidence base

Read constantplan Routing, both predecessor verdicts, changed Rust, tests/test_validation_inputs.py 1–59 and supplied logs. Installed 262 and unit 1242 passed. Ran isolated installed snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized existing-rule Rust corrections for runtime validation falling through to constant evaluation. Routing requires dependent checks to wait for binding. Local resolver and test changes suffice. No dependency, parser, application, SQL or policy change required.

## 1. Findings

### [P2-1] Unknown result constructor rejected before binding

`analysis/calls.rs:430` requires an immediately recognizable builtin application. Probe

```
world M[type T] {signature S {function values():T} requires context options:S intent I:Text requires $ in options.values()} create M[list[Text]] as w build mainBuild {world w}
```

`check()` rejects at 1:107 with E_TYPE while `analyze("a")` succeeds. Defer unknown provider shape, retain obligation and recheck concrete bindings. Test both orders, unbound completeness, valid list and rejection of Text and list[Integer].

## 2. Invariant analysis

Duplicate reads deduplicated. Distinct slots survived. Missing fields and incompatible elements failed.

## 3. Risks and next action

Keep existing reader failures separate. Recheck P2-1 after remediation.
