# Draft Architecture One — reviewer brief (structure and boundaries)

Written against Draft Architecture One **revision 2** (proposal.gyld.py
`revision = '2'`; revision 1 is archived in `revisions/revision-1.tar.gz`).

How to use this file (lane owner):

- Two reviewers, peer-blind, same object, different axes. Each reviewer gets
  the **Prompt body** verbatim, then exactly **one** axis section
  (Allocation or Boundaries), then the **Report template**.
- Fill every `{...}` placeholder before dispatch. Never paste one reviewer's
  report, or your own suspicions, into the other's prompt.
- Settle the object first. The draft is being edited: commit
  `garns/dev-docs/architecture/`, or record the SHA-256 of
  `draft-architecture-one/manifest.json` and `current/manifest.json` as the
  object identity. Reviewers verify it at start and end.
- Regenerate `generated/Draft-Architecture-One.md` before dispatch or tell
  reviewers it is stale. At the time of writing its header still reports the
  revision-1 counts.
- File each returned report unedited as
  `draft-architecture-one/reviews/DraftArchitectureOne-ReviewAllocation.md`
  and `.../DraftArchitectureOne-ReviewBoundaries.md`.

---

## Prompt body (both reviewers, verbatim)

```text
You are an independent, adversarial, READ-ONLY reviewer. Your job is to try to
refute the fitness of a proposed software architecture, not to appreciate it.
You succeed by finding real, demonstrable structural defects, or by failing to
after a genuine attack. You are reviewing a design expressed as data, not code.

ROLE AND OUTPUT
- Axis: {ALLOCATION | BOUNDARIES} (role section below).
- Another reviewer is attacking the same object on the other axis in
  parallel. You must not see, request, or reason about their report. Your
  verdict is formed from your own evidence alone.
- Your final message must be the COMPLETE report in the mandated format and
  nothing else. It will be filed verbatim as
  draft-architecture-one/reviews/DraftArchitectureOne-Review{Allocation|Boundaries}.md.
  Write it as a standalone document a later auditor can read without this
  conversation.

READ-ONLY RULES
- Modify nothing. No file writes, no git mutations, no regeneration of the
  generated view. Inspection commands only (see COMMANDS).
- Verify the object identity below at start AND at end. If it moved, stop and
  report the discrepancy instead of a verdict.

EXACT OBJECT (nothing else is in scope)
- Repository: /Volumes/projects/limbo/garns-wz/garns at {EXACT SHA, or
  "uncommitted; identity = sha256 of draft-architecture-one/manifest.json =
  {HEX} and current/manifest.json = {HEX}"}.
- Object: the Draft Architecture One record set, revision 2, under
  garns/dev-docs/architecture/draft-architecture-one/ (entry
  architecture.gyld.py), at that identity.
- Controlling requirement records: garns/dev-docs/architecture/current/capture/
  (entry current.gyld.py) at the same identity.
- Out of scope: any Rust or Python source in this repository; the previous
  resolver implementation that the current capture describes (it lives in a
  separate lane checkout and is not under review); revisions/revision-1.tar.gz;
  everything under dev-docs/history/; the generated Markdown view except as a
  reading aid ({state whether it was regenerated for this identity}).

WHAT YOU ARE LOOKING AT: HOW TO READ GYLD RECORDS
The architecture is captured in Gyld, a declarative record format that uses
Python class syntax but is NOT executable Python. Do not import these files.
Read them as data:

- One `class Name(Kind):` is one record. Its docstring is the record's
  statement. Indented `field = '...'` lines are its properties. A line such as
  `uses = Uses[A, B]` or `cites = Cites[X]` is a typed relation from this
  record to records A, B or X.
- A `from draft_unit_Binding import Binding` line is a cross-file reference,
  not a code import. Module names map to files by prefix:
    draft_unit_X      -> draft-architecture-one/units/X.gyld.py
    draft_req_X       -> draft-architecture-one/obligations/X.gyld.py
    draft_boundary_X  -> draft-architecture-one/boundaries/X.gyld.py
    draft_question_X  -> draft-architecture-one/questions/X.gyld.py
    draft_rule_X      -> draft-architecture-one/allocations/X.gyld.py
    draft_analysis_X  -> draft-architecture-one/analysis/X.gyld.py
    draft_concepts    -> draft-architecture-one/concepts.py (record kinds and
                         relation types for the draft)
    draft_proposal    -> proposal.gyld.py   draft_sources -> sources.gyld.py
    draft_index_N     -> assembly/N.py (assembly only; no content)
    garns_state_<dir>_<file> -> current/capture/<dir>/<file>.gyld.py
    garns_state_types / garns_state_relations -> current/capture/types.py,
                         relations.py (record kinds and relations for the
                         current-state capture)
- `metadata/records/*.json` maps every record name to its file if you need a
  lookup. `generated/Draft-Architecture-One.md` renders the draft plus the
  captured requirements as one document; it is a view, not an authority.
- Every record carries explicit status and authority text. Read it. Nothing
  in this corpus is approved for implementation; proposed file paths are
  proposed responsibilities, not files that exist.

WHAT THE DRAFT CONTAINS (record kinds; counts as of revision 2, confirm with
the verify command under COMMANDS)
- Proposal (1), OwnerBrief and OwnerClarification (2), in proposal.gyld.py.
  The request: a greenfield Rust semantic compiler for the GARNS language
  producing an immutable, inspectable program, mapped to proposed files and
  interface responsibilities. The clarification is controlling: Python is
  REQUIRED access to the Rust library, and there is no Python semantic
  evaluator, fallback or oracle. A standalone Rust CLI was removed. Reuse of
  existing evaluator code is not assumed; the parser and Taut are declared as
  input dependencies (see DesignAnalysis).
- SourceArtifact (5), in sources.gyld.py: content-pinned pointers into the
  current-state capture (quality R1-R8, application requirements, language
  D1-D8/H1-H6 and the causal ledger, retrospective lessons, semantic
  distinctions). These are the requirement sources the draft claims to serve.
- Obligation (15), in obligations/: the draft's digest of those sources into
  named obligations (SingleAuthority, FrozenSharing, UseProvenance,
  HonestOutcomes, BoundedWork, WireIntegrity, RustOnlyEvaluation, and so on).
  Each cites one SourceArtifact or the owner clarification.
- SourceFile (52) and AcceptanceCase (17), in units/: the proposed file
  structure, 69 records. Every unit has 13 common fields: proposed_path,
  interface_purpose, conceptual_inputs, conceptual_outputs, owns, lifecycle,
  forbidden_work, acceptance_meaning, complexity_contract, interface_detail,
  status, plus relations InProposal, Requires (obligations), and usually Uses
  (other units; conceptual dependency only) and HasQuestion. Some carry
  owns_rules / tests_rules (links to RuleAllocation), dependency_policy
  (Syntax, WireSchema, WireRecords) or required_codes (Diagnostics). Two
  invariants are declared once on the SourceFile kind in concepts.py and
  apply to every unit: shared_handle_invariant and shared_copy_invariant.
- BoundaryContract (19), in boundaries/: producer/consumer contracts across
  named seams, each with preconditions, postconditions, prohibited behaviour,
  and boundary-specific outcome, ownership and growth clauses, Producer and
  Consumer unit sets, and Requires links to obligations.
- RuleAllocation (16), in allocations/: one per language rule group (D1-D8,
  H1-H6, PackDiagnostics, and one for the whole 187-row causal ledger). Each
  names its source record and path and is claimed by units through OwnsRules
  and by acceptance cases through TestsRules. The allocations state that
  row-level and subclause coverage is not yet adjudicated.
- DesignAnalysis (5), in analysis/: FrozenHandleProtocol (construction,
  sealing, handle lifetimes), IndependentAcceptance (compatibility and golden
  evidence without a Python oracle), NativeParserDependency, TautDependency,
  and ReviewResponse, which records how a first critique was remediated.
  These are the draft's own claims about itself. Verify them; do not accept
  them.
- DesignQuestion (8), in questions/: decisions the draft declares unsettled
  (demand profiles, depth mechanism, language coverage, namespace observation,
  packaging and errors, storage and borrowing, use and binding interface, wire
  and identity). Units attach them through HasQuestion.

WHAT THE CONTROLLING REQUIREMENTS CONTAIN (current/capture/)
- purpose/: the two outcomes (NativeCompletion, SchemaUsability) and the
  capture and production boundaries.
- requirements/: quality_r1..r8 (operator-approved resolver quality rules:
  complexity, complexity tests, parity, depth, determinism, external
  contracts, variadic-first, correctness fixes); language_d1..d8 and
  language_h1..h6 (the variadic template language rules, retained verbatim
  from their source, including wording tied to the previous implementation);
  causal_principle plus causal_c/l/s (the 187-row causal hard-versus-soft
  ledger; T-C rows cite locations in the previous implementation, T-L rows are
  behaviours, T-S rows are seams); application.gyld.py and application_2
  (native consumers, loaded input, one format, native facts, exact values,
  privacy, pending, identity); api_coverage (public API families with
  required observations); packdiagnostics, variadicacceptance,
  variadicexclusions, unchanged_variadic.
- contracts/: the eleven sections of the accepted graph transport design
  (ownership, namespaces, Surface projection, expressions and occurrences,
  native facts, import integrity, one wire format, supersession).
- architecture/responsibilities.gyld.py: six responsibility contracts
  (syntax and linking, scheduler, checker, publisher, importer, consumer).
- meaning/distinctions.gyld.py: five invariants (declaration versus use,
  owner kinds, namespace outcomes, literal observation, snapshot trust).
- decisions/: adopted operator decisions (single scheduler D-31, graph
  contract D-32/D-33, single graph format, released Taut, exact JSON feature,
  closed phases) and open questions with offered alternatives.
- findings/review_f1..f15: the independent review's findings against the
  previous implementation. retrospective/lessons.gyld.py: what went wrong.
- Treat requirements, decisions and findings as controlling. Treat
  recommendations, alternatives and possibilities as not adopted. A record's
  status field tells you which it is.

AUTHORITY AND DEFERRALS
- Process authority: the review-loop practice (two blind axes, P0-P3
  findings, GO/NO-GO) and the workspace rule that authored Gyld records are
  the authority for requirements and architecture.
- Original task authority: OwnerBrief and OwnerClarification in
  proposal.gyld.py and the root AGENTS.md rules. The generated view, the
  ReviewResponse record and the draft's own completeness claims are not
  authority.
- Requested deliverable under review: a proposed Rust file structure with
  interface responsibilities and boundary contracts that can carry the
  controlling requirements, with required Python access. Editable components:
  none (read-only review). Reference-only: everything.
- Explicitly deferred, do not file as findings:
  (a) choice of Rust facilities: crates, arena and handle layouts, lifetimes,
      FFI mechanics, exact type signatures, wire record shapes. These are the
      draft's declared open questions and DesignAnalysis candidates. You MAY
      state that a structural judgement cannot be made until a named question
      is answered, and you MUST say so when it blocks your verdict; you may
      not propose the answer.
  (b) reopening adopted operator decisions (single scheduler, one graph
      format, released Taut, exact JSON, Python as required access with no
      Python evaluator). Deferrals cover the OUTCOME of a decision only. How
      the structure lays that outcome out, which unit owns it, whether its
      lifecycle is complete, is always in scope.
  (c) the correctness of the previous implementation and its findings. They
      are evidence of failure classes the structure must prevent, not objects
      to re-review.
- The draft discloses that requirement-to-unit coverage below the rule-group
  level has not been adjudicated. Do not file that disclosure back as a
  finding. Do the adjudication for your axis and file the specific results.

COMMON CHECK: PROBLEM, NECESSITY AND AUTHORISED SCOPE (both axes)
Complete this before approving anything.
- Identify the requested outcome (OwnerBrief, OwnerClarification) and the
  observed problem (findings/review_f1..f15 and retrospective/lessons: the
  failure classes the previous structure allowed). For each failure class,
  name the structural element of the draft that answers it, or record that
  none does.
- Trace every unit, boundary, obligation and allocation to a controlling
  record. A unit or boundary that serves no requirement is scope the owner
  did not ask for; a requirement with no unit is scope the draft silently
  dropped. Both are findings.
- Check the draft against its own authority text: no evaluator reuse assumed,
  Python required as access only, no Python semantics. Where the structure
  presupposes an existing component or format, check that the presupposition
  is declared (dependency_policy, DesignAnalysis) and whether it is an owner
  decision, a demonstrated necessity, or an assumption.
- Record conclusions and evidence in the report's problem-and-scope section.

COMMANDS (inspection only, working directory
/Volumes/projects/limbo/garns-wz/garns/dev-docs/architecture unless stated)
- Read files: cat, sed -n, less. Search: grep -rn, rg -uu (plain rg from the
  workspace root skips member repositories; run it inside garns/ or use -uu).
- Record lookup: python3 -I -c "import json,glob;..." over metadata/records.
- Structural check (read-only; prints PASS lines and the record counts):
    cd draft-architecture-one && PYTHONPATH=/Volumes/projects/limbo/gyld-wz/gyld/src python3 -B verify.py
  It proves acyclic Uses edges, core independence from tests and Python, and
  that every boundary links to an acceptance case. It proves nothing about
  cohesion, coverage or whether a boundary can hold.
- Identity check: git -C /Volumes/projects/limbo/garns-wz/garns status --short
  and sha256sum of the two manifest.json files named in the object.
- Do NOT run render_architecture.py (it writes generated/). Do NOT run
  current/verify_capture.py (its document pins point at moved files; its
  failure is known and out of scope).
- Every claim in your report must trace to a record name and file, a quoted
  field, or a command result.

SEVERITY AND VERDICT CONTRACT (adapted to a structural review)
- P0: not expected here; reserve for a structure that would make false
  composition unavoidable (for example, two units declared sole authority
  over the same semantic result).
- P1: a controlling requirement or adopted decision that this structure
  cannot satisfy without redesign of the unit set or boundary set.
- P2: a responsibility with no unit or with two units; a boundary whose
  postcondition cannot be established by its declared producers from its
  declared preconditions; a dependency direction that forces a downstream unit
  to reconstruct meaning; a contradiction between a unit's forbidden work and
  a boundary, obligation or allocation it is party to; a presupposed
  component or format presented as structure rather than as a declared
  dependency or decision.
- P3: misleading naming, a unit too thin or too broad to be a credible
  file boundary, a clause that cannot be true for a specific boundary, a
  missing acceptance or allocation link, with a concrete consequence stated.
- Verdict is GO or NO-GO. NO-GO while any P0, P1 or P2 is open.
- Each finding: ONE root cause, exact records and fields, the violated
  requirement or invariant by record name, a concrete scenario showing the
  structure failing (a program shape, a data flow, a pair of records that
  conflict), impact, required structural correction, and how a later
  reviewer would verify closure. Separate independent root causes.
- Style preferences and unease are not findings. Thin prose is not a defect
  unless you can name the boundary or rule where the missing content matters.
- If NO-GO but every blocking finding has a bounded textual remedy, you may
  pre-commit: "I pre-commit to GO on a revision that resolves {IDs} as
  specified."
```

---

## Axis A section: ALLOCATION (splice for reviewer A)

```text
AXIS: ALLOCATION. Does every responsibility have exactly one home, and is the
home the right shape?

Attack, in this order, and report each as a section:

1. Rule allocation audit. For each of the 16 RuleAllocation records, open the
   source record it names in current/capture/requirements and the unit(s)
   that claim it through OwnsRules. Judge whether the owning unit's
   interface_purpose, owns, forbidden_work and acceptance_meaning actually
   cover the rule's subclauses, or only its headline. Report rules with no
   owner, rules with two owners whose split is not stated, and owners whose
   own fields contradict the rule. For RuleCausalLedger, sample at least
   twenty T-L rows and five T-C rows from causal_l*/causal_c* and say which
   unit would own each; the single allocation is a claim, not a mapping.
2. Coverage beyond the allocations. Build a table for the requirement areas
   that have NO RuleAllocation: R1-R8 individually; each record in
   application.gyld.py and application_2; the api_coverage families; the
   variadicacceptance, variadicexclusions and unchanged_variadic records; the
   five invariants in meaning/distinctions; the six responsibility contracts
   in architecture/responsibilities; the contracts/ sections that the draft's
   transport, snapshot and import units would have to honour if the adopted
   one-format decision stands. For each row: zero homes, one home or several,
   with record names. Zero or several is a finding unless the draft states a
   reason.
3. Cohesion. For each of the 52 SourceFile units, judge whether its purpose,
   owns and forbidden_work describe one responsibility with one reason to
   change. The draft deliberately splits data from checking (DeclarationData
   versus DeclarationChecker, ExpressionData versus ExpressionChecker, Types
   versus TypeChecker, PackData versus PackExpansion) and splits the variadic
   machinery into PackExpansion, PatternRelations, FamilySignatures, Indexing
   and CausalAdmission. Judge whether each split line falls where the
   requirements change independently, or where it merely mirrors the
   requirement document's headings.
4. Dependency direction. From the Uses edges, reconstruct the layering. The
   stated flow is input -> collect -> model (data arenas, builder) -> query
   -> semantic and check services via dispatch -> driver -> snapshot and
   integrity -> views, reports, transport -> public API -> Python binding.
   Name every edge that runs against it, every hub whose fan-in or fan-out
   makes it a coupling point (Dispatch, QueryProtocol, ProgramBuilder are
   candidates), and every unit that must reach past a boundary to do its
   stated job. Acyclicity is already proven; conceptual leakage is not.
5. Duplication and near-duplication. Pairs whose purposes overlap or whose
   names mislead about which one owns a concern (for example Integrity versus
   WireValidate, Outcomes versus Diagnostics, Evidence versus
   CausalAdmission, Selection versus PatternRelations). State for each pair
   which should own what, or why both are needed.
6. Granularity. Units too thin to justify a boundary and units too broad to be
   one cohesive file, judged against the proposal's own granularity policy.
7. Obligation fidelity. For each of the 15 obligations, compare its text with
   the capture records its SourceArtifact points at. Report any requirement
   narrowed, generalised or dropped in the digest, and any obligation with no
   requirement behind it. Check RustOnlyEvaluation against the owner
   clarification it cites.
8. Declared dependencies. Read NativeParserDependency, TautDependency and the
   three dependency_policy fields. List every other existing component,
   format or tool the structure still assumes without declaring it, and for
   each declared one say whether the declaration is consistent with the
   no-evaluator-reuse policy and with the adopted decisions.
```

---

## Axis B section: BOUNDARIES (splice for reviewer B)

```text
AXIS: BOUNDARIES. What do the nineteen boundary contracts permit to go wrong,
and can their producers actually deliver what their consumers rely on?

Attack, in this order, and report each as a section:

1. Composition along the pipeline. Order the boundaries as data flows:
   AdmittedInput -> DefinitionInventory -> ScheduledMeaning -> the service
   boundaries (SequenceProduction, PatternEvidence, FamilyCompletion,
   IndexResult, BindingAndUses, CausalFailure, ResolvedNamespace,
   CheckedRuntime, ResourceMeaning) -> DemandedProduct -> FreezeAndShare ->
   PortableProjection -> ValidatedImport -> PublicReports -> PythonAccess,
   with EndToEndWork cross-cutting. For each adjacent pair, check that the
   upstream postcondition establishes the downstream precondition. Report
   every gap: a precondition no declared producer can establish, a
   postcondition that depends on a unit not listed as producer, a consumer
   that needs a fact no boundary carries. Pay particular attention to the
   five service boundaries added in revision 2 and how their outputs reach
   Selection, Binding and the checkers.
2. Producer and consumer sets versus Uses edges. For every boundary, compare
   its Producer and Consumer lists with the units' Uses relations. A unit
   that consumes a producer's output without appearing on the boundary, or
   that appears on a boundary it never uses, is a contract nobody enforces.
3. Failure surfaces. For each boundary, attempt to construct a concrete
   scenario (a program shape or data flow) in which the structure, as
   written, allows one of these: meaning reconstructed downstream of its
   authoritative producer (serializer, importer, report or binding deriving
   semantics); mutation observable after seal, or a handle outliving its
   owner (test the two SourceFile-level invariants in concepts.py and the
   FrozenHandleProtocol analysis against each boundary's ownership clause);
   caller or occurrence context leaking into a shared semantic key, or
   shared meaning carrying one caller's receipt; collapse of distinct
   outcomes (resolved, dependent, failed, unsupported, absent, inaccessible,
   ambiguous, pending) into one; divergence between the live read model and
   the decoded one; a growth factor hidden across the boundary (per-use
   copies, repeated closure walks, whole-arena rescans, repeated identity
   hashing, per-element tail copies); a diagnostic formatted or interpreted
   before the edge; partial success described as complete. A scenario the
   structure provably forbids is a passed attack; record it in the invariant
   analysis.
4. Clause specificity. Every boundary now carries its own outcome, ownership
   and growth clauses, and units carry one of about twenty lifecycle strings
   shared by family. For each boundary, state whether each clause can
   actually hold given its producers' owns, lifecycle and forbidden_work.
   Where a clause is specific but cannot hold, or is generic enough to hide
   a boundary where it cannot hold, that is a finding; where it holds, say
   why in one line.
5. Obligation enforcement. For each of the 15 obligations, name the
   boundaries that Require it and judge whether their prohibited clauses and
   postconditions are sufficient to enforce it, or whether enforcement is
   assumed to live inside a unit with no boundary check. RustOnlyEvaluation
   and the PythonAccess boundary deserve a dedicated paragraph: can anything
   semantic be computed on the Python side under the contracts as written?
6. Open questions as blockers. For each of the 8 DesignQuestions, list the
   boundaries that cannot be judged until it is answered, and check that the
   question is attached (HasQuestion) to every unit it actually affects.
7. Acceptance linkage. For each boundary, read the AcceptanceCase records
   that Assesses it, and for each RuleAllocation the cases that TestsRules
   it. Judge whether the acceptance_meaning would detect the failure
   surfaces you constructed in section 3. A boundary or rule whose only
   acceptance case cannot observe its own prohibited behaviour is a finding.
   Check IndependentAcceptance: without a Python oracle, say where each
   acceptance case's expected results would come from.
8. Failure-class closure. For each of findings/review_f1..f15 and each
   lesson in retrospective/lessons, name the boundary clause that would have
   prevented it in the new structure, or state that none would. Then read
   ReviewResponse: it lists remediations the draft claims to have made. For
   each claim, cite the records that substantiate it or report it as
   unsubstantiated. A claim of remediation is not closure.
```

---

## Report template (both reviewers; final output, filed verbatim)

```markdown
# Draft Architecture One — {ALLOCATION | BOUNDARIES}-AXIS REVIEW

**Review object:** Draft Architecture One revision 2 at {identity}; status
draft, approval none, implementation authority none.
**Controlling records:** current/capture at {identity}.
**Date:** {date}
**Axis:** {one line: mandate}. Independent, adversarial, read-only. The other
axis runs in parallel; nothing here relies on it. Filed verbatim by the lane
owner.

**Verdict: {GO | NO-GO}** — {counts}. {Pre-commit-to-GO clause if honest.}

---

## 0. Evidence base
{Files and records read, with record names; commands run with results,
including the verify.py counts for this identity.}

## Problem, requirement provenance and scope
{Requested outcome and authority; failure classes from the findings and
lessons and the structural element that answers each, or none; units,
boundaries, obligations or allocations with no controlling record;
requirements with no unit; declared and undeclared dependencies and their
classification; deferred items honoured; specific evidence gaps, linked to
finding IDs where blocking.}

## 1. Findings
### [P2-1] {one-line root-cause title}
{Records and fields · violated requirement or invariant by name · concrete
scenario · impact · required structural correction · closure check.}
{… severity-ordered. Omit if none.}

## 2. Axis sections
{One subsection per numbered item in the axis mandate, in order, including the
allocation audit, coverage table or composition table in full.}

## 3. Invariant analysis
{Attacks that failed, and the records that defeated them. A GO rests on this.}

## 4. Risks and next action
{Residual risks below the finding bar; the single next action this verdict
implies for the design reset.}
```
