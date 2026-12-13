"""First gate review of the six-step revision, before corrections."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from execution_baseline import Design, Quality
from mandate import Direction
from candidate import Steps, KernelChecks

class IndependentJudgments(Source):
    """Both reviewers read the exact Steps.binding revision independently."""
    scope = 'Same Mac, Rust 1.96.0. Compare Steps.binding with Direction.start. Both verified scope and 14 declaration widenings, unmodified packs, carried tests, 204 passing checks, structure lint and tripwires. Production and oracle compatibility checks were assigned to the lead.'
    safety = 'GO for safety subject to the production and reference runs. A cold chain stopped at depth 65536 with 65537 evictions. Warming its leaf enabled completion. A cached root was free at zero. A 65536-member cycle ran twice with distinct component IDs. The reviewer flagged the registration behaviour as historical, for adjudication before 4.3.'
    semantic = 'NO-GO. Shared raw nodes produce different keys after normalization. Repeated expression positions in a fixed sequence lose deferred checks. LanguageD4Part2 requires replay for each position. Separate probes passed 10240 binder schedules and a 513-node limit and retry.'
    disposition = 'Reject the integrated pair. A passing safety review does not close either semantic issue. Require controls and fresh reviews of the corrected pair.'

class Occurrences(Source):
    """Three related forms of sharing at the matcher boundary."""
    registration = 'Pick[B[Text], B[Text]] and Pick[B[Text], B[Label]], Label = Text, identical guards. Normalization strips the wrapper, then emits a second equal Application node. The key depends on which original terms shared an ID. The registry accepts a duplicate.'
    replay = 'Two occurrences of one pending value in a fixed sequence against [5,5] yield a single check, while [5,7] yields two. A second identical sequence loses both of its sites. Reusing semantic work must preserve the checks at their input positions.'
    projection = 'For [Holder[A], Holder[A]] with typed A and actuals [Holder[Integer], Holder[Integer]], the second occurrence lost its argument Kind. A transparent alias on the second Integer restored that read. Projection through a synthetic Kind-only binding changes classification. Source reachability of that last split is unknown.'

class KeyRepair(Source):
    """Correction committed separately from the occurrence change."""
    pair = '15c662dfb65cdb98b85b5be88b7688091fab1b16 ad23204d80cb2ab391c9b6bf0caa02bfc4812a1a 89 7'
    choice = 'Apply D-15 alpha identity after the existing wrapper normalization. Intern each resulting shape in deterministic first-traversal order. Keep signatures, repeated-variable identities, consuming types and guard tokens distinct. No rule of mutual subsumption is used to infer registration identity.'
    checks = 'kernel/tests/registration.rs failed before the fix and passed after it. It exercises both orders, nested applications and sequences, nominal references and different guards. Thirteen matcher and sixteen template tests passed. A shared three-child pattern at depths 2, 5, 16, 32, 64 and 96 used 7, 13, 35, 67, 131 and 195 normalization steps.'

class RegistrationEvidence(Policy):
    """Historical discrepancies for separate engine-level assessment."""
    observed = 'In sixteen synthetic cold and warm scripts, the frozen resolver reports E_SPECIALIZATION_AMBIGUOUS with one Label wrapper under variadic B, but E_DUPLICATE_SPECIALIZATION with zero or two. Under B[type T] all report duplicate. For a transparent declared type Types.Named = Integer, a direct pattern reports duplicate, while list[Types.Named] and list[list[Types.Named]] are accepted. A name alias in those same list cases reports duplicate.'
    impact = 'At product registration the diagnostic or selected outcome may change. This is not eligible for the December representation-only exception. The kernel removes an accidental dependency on sharing, but cannot establish source-level registration or authorize a ledger change.'
    proposal = 'At 4.3 run authoritative cold and warm registration controls in both orders for these cases. Check guards, typed value constraints and non-identical signatures independently. Use the differential review rules for each changed outcome. No edits to the oracle, product or discrepancy ledger in Phase 2.'
    cites = Cites[Design, Quality, Direction, Steps, IndependentJudgments, Occurrences, KeyRepair]

@model
class FirstKernelReview(Component):
    authority = use(Direction)
    design = use(Design)
    quality = use(Quality)
    steps = use(Steps)
    checks = use(KernelChecks)
    reviews = use(IndependentJudgments)
    sharing = use(Occurrences)
    fix = use(KeyRepair)
    later = use(RegistrationEvidence)
