# Concepts Gate A: narrowly bounded local exception

Status: correction plan only; Gate A remains NO-GO.
Reviewed workspace 6e3cc85a9c99941bdfe929da19a2a96e2a25215e; member
4490904b6b7424eda4d452c0c4b4ab7e4267b36a. Code reports GO and all its
findings closed. State closes its earlier findings but raises local P2-6.

The normal two remediation rounds have been used. The review-loop SKILL.md
explicitly permits: "A third round confined to non-architectural corrections is
permitted; any architectural root cause found in it triggers the cap."
This is that explicit exception, recorded rather than silently extending the
budget. Existing operator authorization to complete implementation covers this
local correction; no new feature, scope or architectural decision is taken.

| Finding | Bounded correction | Closure evidence |
|---|---|---|
| State P2-6 | Refine/compare partially known nested list types recursively inside existing ExpressionType/probe_expression contract | Generic-only pending declaration, concrete integer/string matching lists, reversed order, genuinely dependent incompatible nested lists fallback, independent known conflicting nested lists remain hard |

Editable source: expression_probe.py and focused tests only. Existing adapters,
shared interfaces, binding/evaluation/selection owners and architecture remain
unchanged. No unrelated root fixes or broad Gate B/C integration in this patch.
Same two reviewers verify the settled revision and original closures. Any
architectural finding stops the lane; do not issue another correction by default.
