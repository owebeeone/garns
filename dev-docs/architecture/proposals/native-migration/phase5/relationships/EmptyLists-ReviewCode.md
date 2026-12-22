# EmptyLists — CODE-AXIS REVIEW

**Review object:** GARNS 7610c9170b742458c95f928316e6ed11f6bbcd04, GWZ 3f07de53a615f457399d42d4d037463ec184c483, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/emptylists.gyld.py`  
**Baseline:** GARNS b39e6c5, GWZ 32b0664, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Verified both HEADs unchanged at start and finish. Read workspace rules, committed README lines 1–40, architecture index, emptyobjectsverdict, DRAFT, full GARNS diff, GWZ diff statistics, `defaults.rs` 1–445, `library.rs` 303–328, 661–685 and 816–840, `facade.rs` 122–131. Installed release `runpy` passed all five focused tests. Logs show 255 installed and 1,235 unit tests passed.

## Problem, requirement provenance, and scope

The owner requested stored empty list support after the preceding verdict identified 97 suspect diagnostic lines. Native admission can supply missing element context locally using existing carrier traversal and field evaluation. The change stays within that component, synthetic tests, Gyld and managed metadata. Parser, dependencies, SQL, wire contracts and historical expectations remain untouched. No extra prerequisite or public interface change.

## 2. Invariant analysis

Independent installed probes alternated analyze/check/analyze over two instances of one generic provider exposing `format F:T`. Both creation orders and both union orders accepted the list carrier, while the Text-only instance consistently failed with `E_CONSTANT_INVALID_VALUE`. Recursive optional format cycles terminated. Concrete list alternatives succeeded even beside cyclic formats. Unknown parameters deferred under strict checking. Transparent and optional object carriers with unknown values still rejected `[]`. Mismatched unions preserved `E_CONSTRAINT`. Changed branches use braces.

## 3. Risks and next action

Confirm final Rust suite completion before recording acceptance. The reader log still reports 26 application failures. This focused verdict leaves Phase 5 open.
