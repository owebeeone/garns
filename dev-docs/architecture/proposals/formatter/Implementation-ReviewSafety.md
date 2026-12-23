# Formatter implementation — SAFETY-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/formatter/implementation.gyld.py`, proposal, 2026-12-23  
**Baseline:** Root `bc5c4200465f2281bd248638687e7f77394c79e6`, garns `d3617a3685ee8622b8f3de54b6b2a4ae58917f15`, via `git show`.  
**Date:** 2026-12-23  
**Axis:** Preservation and write safety. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2. I pre-commit to GO on resolving P2-1 as specified.

---

## 0. Evidence base

Verified both commits before and after inspection. Read workspace/member rules, architecture README, formatter plan, text-addition, verdict, prior Safety approval, implementation 1–229, grammar 19–60 and 204–216, 393–396, native syntax 178–233. No builds.

## Problem, requirement provenance, and scope

Owner requests spaces, 100-column target, word splits ≥60 and unconditional parsed `++` conversion. Latest clarification supersedes mandatory removal at 10–18, 167–186. Retain grammar support, omit rejection tests and separate compiler changes. Formatter, bindings, CLI and tests suffice. Migration and dependencies remain reference-only.

## 1. Findings

### [P2-1] DOC terminator conflicts with exact comparison

Local contract defect, implementation 61–77 and plan 36–38. Format `module M {\n/// note\r\nmodule N;\n}\n`. Grammar 394 and native syntax 224–227 include CR in DOC. Mixed-input LF normalization changes token text, forcing oracle rejection. Preserve raw reconstruction, then classify only CR immediately preceding LF as terminator for comment rendering and comparison. Test mixed and uniform endings, attachment, exact payload and second-pass stability.

## 2. Invariant analysis

Raw slice checks protect separators. Grouping protects precedence. Staging limits partial failures per file.

## 3. Risks and next action

Rename races remain documented. Revise the comparison contract and record the owner override.
