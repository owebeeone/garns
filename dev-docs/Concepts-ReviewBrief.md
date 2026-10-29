# Concepts design review brief

29 October 2026. Object: Concepts-DRAFT.md only, at the exact committed revision
provided in the generated reviewer prompts. Draft-stage dual Consistency/Safety
review, maximum two remediation rounds. The owner drafts; two peer-blind read-only
reviewers return complete reports, which the owner files verbatim. No implementation
acceptance, branch, push, PR or source modification is authorized by this review.

## Original operator authority

The operator requested a plan/specification for concepts while the expression
values/shared-template implementation continues in a separate chat. During this
discussion the operator made these decisions:

- Use `concept` for reusable named conditions and `requires` for template guards.
- Concepts produce Boolean eligibility only; retain existing pattern ordering.
- Ordinary `requires` is candidate-local, including on the primary.
- `requires all` is primary-only, applies to the entire family, and can coexist
  with a local guard. Specializations cannot override that family-wide condition.
- Prefer explicit `supports(...)` and `evaluate(...)` over the subtle difference
  between bare expressions and nested `requires` in a C++ requirements block.
- Add BooleanValue to the values library for this extension, distinct from Integer.
- Concepts get full shared template support, including full/partial specialization.
- Allow identical patterns with different conditions; ambiguity is diagnosed at
  applications leaving equally specific eligible candidates. No logical strength
  inference or declaration-order tie-break.
- The operator explicitly asked: "send ... a review loop onto that".

These are the governing outcomes. Review their actual expression, consistency,
scope and completeness; do not reopen them merely to prefer C++ semantics. The
concrete ability meaning proposed in the draft is successful resolution/type
checking without execution; review whether it is precise enough to implement.

## Scope and evidence

Editable deliverables: this brief, Concepts-DRAFT.md, review prompts, verbatim
reports, merged remediation plans and verdict ledger in dev-docs. Compiler source,
tests, external dependencies and the separate running implementation are reference-only.
Other untracked design drafts are outside this object.

Controlling related contracts: ExpressionValues-DRAFT.md and its accepted design
verdict; ExpressionValues-ImplementationPlan-DRAFT.md and the integration matrix
describe the shared-service requirement. Concepts intentionally extends the initial
value kinds with Boolean and adds declaration guards; that delta is authorized.
Earlier implementation NO-GO or unrelated implementation gaps are not defects
of a documentation-only concepts proposal unless they demonstrate an actual
contradiction or an infeasible necessary prerequisite in this design.

Repository instructions: workspace/member AGENTS.md and workspace AGENTS_GWZ.md.
No CurrentProgramCheckpoint.md or AgentProcessRules.md exists at the workspace
or member dev-docs locations checked for this object. The review-loop skill and
its canonical prompt template govern this review.

The workspace is shared with the active implementation chat. Its working tree
and HEAD may advance. Review only immutable `git show <review-sha>:<path>` bytes;
verify the immutable object/document blob at start and end. Moving HEAD is not
a movement of this document object. Do not read other current-round reports,
modify files, stage or commit, run builds/tests, or contact the other chat.

## Review focus

Consistency: read syntax/examples cold first (Surface), then trace selected rules,
condition modes, parameter/capture/identity contracts, same-pattern selection,
guard placement on every selected declaration kind and Boolean integration.
Assess whether an implementer can determine concrete results without guesses.

Safety: false versus invalid versus pending, immediate substitution versus selected
body barriers, active/cached speculative effects, recursion, mode nesting and
runtime-expression boundaries. Use small written counterexamples and state traces.

Report concrete P0/P1/P2/P3 roots and GO/NO-GO with evidence, scope/necessity section,
location, reproduction, impact, bounded remedy and closure test. Do not inflate
style preferences into blockers or demand implementation before design acceptance.
