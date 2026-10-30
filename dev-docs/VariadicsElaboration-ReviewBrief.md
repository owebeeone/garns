# Variadic templates and elaboration: combined draft review brief

30 October 2026. One combined draft-stage review package, two independent axes,
with separate per-document GO/NO-GO verdicts. Not an implementation or release gate.
Exact committed member/workspace revisions are supplied in generated prompts.

## Original operator authority and requested deliverables

The operator requested a standalone variadic-template draft, explicitly separate
from elaboration. They selected a single heterogeneous pack: types, values and
modules may be interleaved; ordinary typed formals enforce categories when unpacking.
They endorsed leading/trailing ellipsis as a draft proposal, requested commit/push,
and explicitly superseded alias ID.

The operator separately requested an elaboration draft covering computed identifiers,
structural record composition and the stages for names, effective symbol tables and
validation. The motivating outcome is configurable logical schemas, including
functions that can be checked against fully specified records, with field properties
and migration annotations preserved. Physical schema lowering remains a separate
workstream; elaboration is not a new prerequisite for existing lowering.

The current explicit instruction is to run the review-loop skill on BOTH documents
as ONE coherent package. Variadic templates remain separately useful and separately
reviewable, but are a necessary prior feature for the proposed variable-length,
heterogeneous-argument interface used by elaboration. The operator requested separate
GO/NO-GO decisions for variadics and elaboration. Do not substitute an aggregate
package verdict for either decision.

Authorized deliverables: settled drafts, this brief, canonical generated prompts,
verbatim reviewer reports, bounded remediation documents and separate merged
verdicts/checkpoint. Source, grammar, runtime, graph, external projects and database
services are reference-only. Committing synthetic probe/fixture evidence records
work the operator already requested; it is not a compiler implementation. No
independent evidence bug is authorized for correction merely by this review.

## Why these features and how they connect

Computed identifiers solve names, not variable-length input or assembly. Fixed
composition combines a stated set of chunks, but does not itself accept arbitrary
heterogeneous inputs. Recursive specialization can drive repeated composition;
a count suffices for uniformly generated fields. For externally provided distinct
names, types and properties, the proposed API needs an ordered sequence that can
retain type entities, compile-time values and bound modules without erasing kinds.
That is the independent service supplied by variadic parameters.

The interface between documents is:

1. Variadics capture ordered typed argument bindings, allow typed head/remainder
   matching and forward the remaining pack under shared specialization rules.
2. Elaboration consumes bound specification arguments, selects structural chunks,
   computes names, assembles an effective symbol inventory, then validates concrete
   definitions and their functions.
3. The backend subsequently lowers a complete logical graph. Naming a physical
   object or executing a migration is not variadic capture or logical composition.

The necessity claim is scoped to THIS pack-driven variable-length API. Fixed schemas,
fixed composition or other future sequence APIs do not logically require variadics.
Do not broaden this dependency into a claim that all elaboration or lowering is
impossible without packs. Assess the simpler supported route and actual probe
before treating any broader architecture as necessary.

## Review object and evidence

Controlling drafts: VariadicTemplates-DRAFT.md and Elaboration-DRAFT.md at the exact
committed revision. The superseded IdentifierAliases-DRAFT.md is history, not an
active alternative to implement. Current supported syntax is in TEMPLATES.md and
LALR-CST-Contract.md. Concepts-GateC-Verdict.md records the accepted reference baseline.

Reference evidence: RecordComposition-Probe.md, RecordComposition-RecursiveExample.md,
dev-docs/examples/record-composition/*.garns and tools/probes/record_composition.py.
The runnable probe uses existing syntax and explicit SQL mappings. It reproduces
trait lookup versus graph enumeration and local-precedence mismatches; the explicit
flat control works. It does not implement include, computed names, variadics,
constraint transfer or migration hint generation. Proposed snippets are not claimed
to pass the current compiler. Review evidence strength accordingly.

Drafts openly retain unresolved policies. This review assesses coherence, safety,
independent usefulness and what still prevents a precise specification. GO here
accepts a coherent exploratory design within its stated scope; it does not silently
choose every proposed default, erase open decisions or certify implementation
readiness. A concrete contradiction, missing critical boundary or unsatisfied
operator outcome must still be reported at its appropriate severity.

## Axes and verdict contract

Exactly two reviewers for the package, peer-blind:

- Consistency plus Surface: read both examples cold first, then check category
  admission, syntax, argument identity, forwarding/recursive deduction, ordering,
  module/family distinctions, stages and composition scope. Verify all cross-document
  dependencies and requirements are explicit and compatible.
- Safety: trace false/pending/dependent/hard errors, independent sibling failures,
  selected-body barriers, cycles, captures, shared-AST immutability, collisions,
  rebinding, self/source references, provenance and complete graph publication.

Each complete report must state:

- **Variadic templates: GO or NO-GO**, reasons and document-owned finding IDs.
- **Elaboration: GO or NO-GO**, reasons and document-owned finding IDs.
- **Integration assessment**, with concrete seam findings attributed to one owner
  (cross-reference the other document). An integration defect that prevents the
  elaboration contract blocks elaboration; it blocks variadics only if its standalone
  contract is independently defective. State dependency limitations explicitly.

The owner merges the two axis verdicts separately for each document. Two GO results
are required for that document's acceptance. No third reviewer or separate integration
review axis. Findings use the skill's P0-P3 definitions; P0-P2 block. File reports
verbatim. Merge all blocking findings into one bounded remediation per revision;
maximum two remediation rounds, same reviewers unless skill replacement rules apply.
Do not promote unresolved operator language choices into chosen policy through a fix.

## Process and inspection

Applicable instructions: workspace/member AGENTS.md, workspace AGENTS_GWZ.md and
C:/Users/gianni/.codex/skills/review-loop/SKILL.md with its canonical prompt template.
No CurrentProgramCheckpoint.md or AgentProcessRules.md exists in the previously
checked workspace/member dev-docs locations. This brief records this object's tier
as draft-stage dual Consistency/Safety.

Review read-only immutable git-show bytes and verify tuple/document blobs at start
and end. No source edits, builds, installs, commits/pushes or current peer-report
access. The existing probe may be run read-only with temporary outputs/cache outside
the repository. No proposed feature test is expected to pass today's grammar.
