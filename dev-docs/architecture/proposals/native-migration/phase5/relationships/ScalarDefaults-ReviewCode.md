# ScalarDefaults — CODE-AXIS REVIEW

**Review object:** GARNS 7c6268244ca95d38f930bdee6a5e41f8b3f0f4c2, GWZ c25b64337e233d24f8a19a2abdd4ca44b701597f, DRAFT `phase5/relationships/scalardefaults.gyld.py`  
**Baseline:** GARNS e1506fd, GWZ 183b9a0, committed diffs and `git show HEAD:README.md`  
**Date:** 2026-12-22  
**Axis:** Code, independent adversarial read-only review. No reliance on the parallel axis. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs at start and end. Read workspace instructions, architecture index, review-loop, scalar draft, host defaults verdict, full diff, `library.rs` 303–333, 645–716, 810–836 and `analysis/calls.rs` 281–320. Inspected installed2, unit2, rust, sfinal2 and reader logs. Ran isolated installed-wheel snapshot probes. No CLI surface changed.

## Problem, requirement provenance, and scope

The owner requested shared compiler parity fixes. The draft identifies rejected direct scalar and required defaults. Local resolver changes suffice. Tests and records stay authorized. Parser, dependencies, SQL and expectations remain untouched.

## 1. Findings

### [P2-1] Present defaults stop after one optional layer

`analysis/defaults.rs` 49 and 83–94 unwrap once via `host_result_constraint` or inline matching. Existing `library.rs` 303–333 admits present scalar defaults through repeated optional layers. Probe `world App {intent I:Text requires value s:Text record R {x:optional[optional[I]] default "ok"}} create App as app build mainBuild {world app}` fails check and analyze with E_CONSTRAINT. Substituting `s` yields E_TYPE. Double optional Text accepts `"ok"` and single optional I accepts both inputs. This is incomplete coverage of direct defaults, no demonstrated regression. Traverse successive optional payloads, preserving exact matches before descending. Test both modes, wrong carriers, null and distinct intents.

## 2. Invariant analysis

Shadowed generic frames selected outer types correctly. Negative integers, booleans and strings rejected incompatible carriers.

## 3. Risks and next action

Recheck the bounded correction. Corpus reader failures remain separate.
