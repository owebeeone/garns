"""Later instructions on the resolver. Preserve the original Phase 3 verdict."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Workspace, Quality
from performance import PerformanceDirection, Deferral, FinalPerformance

class Continuation(Source):
    """Attributed owner voice conversation on December 13, 2026."""
    direction = 'After deferring performance resolution, the owner instructed the team to proceed through the remaining phases as written and seek input only when needed. Continue without routine approval requests.'
    start = '93aab6c9f99e1e4c4edcfc8161f2ef427064bfb7 da8c30ea28713b2b159e8e36bb76f5a06b3e38b0'
    scope = 'Phase 4 engine and conformance work, Phase 5 facade and single product transition with validation, Phase 6 evidence review and conditional oracle retirement, then the deferred performance task. The December schedule amendment applies to the two named performance regressions only.'

class RemainingWork(Policy):
    """Keep implementation and validation in dependency order."""
    now = 'Engine queries, conformance adapter and tests in the local resolver-redesign lane. Root architecture records, index and evidence checks. The assignment for each step is the pinned native/conformance/phase1/coverage/check.py --step 4.N result. Preserve original scripts and expectations.'
    ownership = 'One integration writer for shared files and commits. Isolated drafts for signatures and binding, pattern registration and ranking, requirements and concepts, scalar values, packs and applications. Application work covers member access, creation and context replay. Separate support for rendering. Two independent gate reviewers.'
    later = 'After engine acceptance, native/resolver, tests, examples and Cargo wiring only as set out by transition.gyld.py. Check native imports, graph and Python tests before the prepared cutover. Review cases against independent rules before any promotion. Keep the oracle if review cannot finish. Preserve access to the pinned reference for final measurements.'
    preserved = 'Grammar, parser, syntax, values, applications, Python sources, third-party packages, Gyld tooling and other products remain reference-only. No kernel or query contract change without a further ruling. No push, tag, merge or deep in-place repair.'
    evidence = 'At each gate report actual revisions, sizes, failures, omissions and independent review. A missing permission or a new language decision returns to the owner. A defect with a fix inside the approved scope goes back to its implementer.'
    cites = Cites[Continuation, PerformanceDirection, Design, Workspace, Quality]

class EntryReplay(Source):
    """Phase 3 tip replayed with the full Phase 4 inventory before integration."""
    platform = 'Apple Silicon macOS, Rust 1.96.0. Release garns_conformance::check_case with slice::Slice, loading every fixture under native/conformance/cases. Use each case’s order class.'
    counts = '597 of 1152 files passed. Authoritative 122 of 166, captured 475 of 986. Of 555 failing files, 497 mismatched and 58 were outside adapter support. Of those 58, 49 required a site other than an alias and nine required another script form. These counts do not measure distinct semantic defects.'

@model
class ResolverContinuation(Component):
    instruction = use(Continuation)
    previous = use(PerformanceDirection)
    deferral = use(Deferral)
    final_task = use(FinalPerformance)
    design = use(Design)
    workspace = use(Workspace)
    quality = use(Quality)
    boundaries = use(RemainingWork)
    entry = use(EntryReplay)
