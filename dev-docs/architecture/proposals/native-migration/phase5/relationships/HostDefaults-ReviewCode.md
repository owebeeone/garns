# HostDefaults — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/hostdefaults.gyld.py` at GARNS `7ebef5798a4df9e12bdc1cf377294173079d03da`, GWZ `c77d21d8a703510f5dac80d7f6c5ab8fbc3be11d`  
**Baseline:** GARNS `59938dc`, GWZ `a0db13d`, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Code and compatibility. Independent, adversarial, read-only. No reliance on the parallel axis. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 defects. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both SHAs before and after. Read workspace instructions, architecture index, committed README, recordrulesverdict, complete candidate diff, `library.rs` 303–334 and 806–839, `analysis/calls.rs` 278–320 and 540–895. Ran isolated release-wheel synthetic probes through `test_host_defaults.py`’s `docs`.

## Problem, requirement provenance, and scope

Owner-directed compiler parity covers the observed constant/runtime confusion. Reusing Rust slot checking is localized and authorized. No dependency, parser, SQL, CLI or wire changes required. Both failures violate the draft’s direct carrier and generic binding requirements.

## 1. Findings

### [P2-1] Carrier lookup bypasses intent formals

`calls.rs` 315–319 uses enclosing scope. In `world App {type U = Text intent I[type U]:U requires pure function f():Text record R {x:I[Integer] default f()}} create App as app build mainBuild {world app}`, library and selected checks incorrectly pass. Removing outer U and using `I[Text]` yields E_NAME. Resolve in intent parameter scope with applied frame. Test both cases expecting rejection and success respectively.

### [P2-2] Carrier dependency disappears

`calls.rs` 318–319, 779–795 discard carrier dependency. `module M[type T] {intent I:T requires pure function f():Text record R {x:I default f()}} export create M[Text] as m` fails E_TYPE even uninstantiated. Propagate pending carrier comparison. Assert ordinary/complete exits 0/3 and reject Integer binding.

## 2. Invariant analysis

Named and positional Text literals passed. Integer and unresolved arguments failed.

## 3. Risks and next action

Correct both locally and replay independently before acceptance. No phase waiver.
