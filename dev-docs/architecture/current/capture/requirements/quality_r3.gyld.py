"""requirements/quality_r3: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement, SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR3(Requirement):
    """
    Full source-qualified text is retained in the linked QualityR3Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_id = 'R3'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

class QualityR3Part1(SourcePassage):
    """
    **R3. Parity on the existing language.** Every existing program behaves as in the
    baseline:
    - all existing tests pass unchanged, except the listed categories: retired candidate-
      route tests (Phase 0 inventory), tests that pin the old depth limits (they pass a
      small `--max-template-depth`), the R8 correctness fixes, and the dated operator
      differences listed below;
    - `report_harness.py compare` reports 0 differences against the Python baseline on
      every promoted-route call, resolved-graph walk and analyzer report, except the listed
      R8 differences and the dated operator differences below. The baseline is taken after the
      Phase 0 report canonicalization, so results that record work done rather than
      outcomes cannot differ merely because the Rust resolver repeats less work.
      Candidate-route recordings are not compared; that route is retired.
    - **Decided P0-1 differences, listed like R8** (amended 1 November 2026, operator
      decision D-8 (2)): the P0-1 rules the operator decided (RustResolver-Phase0-Log.md
      section 5) whose expected outcome differs from the `2382018` baseline. In that
      original record rules 1 and 4 kept the promoted rule; the later causal-precision
      decisions D-9 and D-14 below record the affected differences explicitly.
      - Rule 2, equivalent dependent paths unify and ordering continues on the other
        arguments: the Python reference reports `E_SPECIALIZATION_AMBIGUOUS`; the
        carry-over fixture records the Rust expectation (`rust_expected_codes`).
      - Rule 3, a primary's `public` formal is a member of every instance: the Python
        reference reports `E_MEMBER`; the Rust expectation is likewise in
        `rust_expected_codes`.
      - Rule 5, a cycle of declared types is `E_ALIAS_CYCLE` at the declaration: `239197f`
        made the same change in the Python reference (`garns/frontend/semantics.py`,
        `templates.py`), so both resolvers differ from the baseline, on the two cyclic-type
        programs.
    
    **Additional dated operator differences, 1 November 2026, G6AU.** The operator
    approved the qualified decisions in RustResolver-DecisionRequests.md, not every
    historical recommendation as originally worded. Only the following named behavior
    classes are added to R3's exceptions; each still needs direct tests and an exact
    Stage 5 record inventory. An unknown count is not permission to discard records.
    
    | Decision | Expected difference from the reference | Completion evidence |
    |---|---|---|
    | D-9 | An independent failure stays hard even when Python carries an unused argument's token 
    through the instance. | Count every affected existing-language record under the already 
    approved causal rule. |
    | D-14 | Family-admission kind/signature failures may reject when their decisive property 
    genuinely depends on the current argument; fixed declared signatures remain closed. | 
    Dependent/closed direct controls and the exact affected record count; later result-surface 
    proofs remain Phase 4 P4-041. |
    | D-15 | H2 nested family checks and family-pattern admission apply to existing scalar 
    programs; typed value candidates register distinctly. Alpha-identical patterns/signatures plus
     identical normalized guards are duplicates; equivalent non-identical signatures tie at 
    selection. | Tests for all four classes and affected existing-program counts. Guard 
    normalization uses the supported token representation, not a new logical-equivalence 
    evaluator. |
    | D-20 | An unknown guard that can change selection keeps it pending instead of establishing a
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[QualityR3]
    cites = Cites[ResolverPlan]

