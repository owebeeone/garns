"""Machine diagnostics guidance accompanying DR-8. No compiler change is authorised."""
from gyld import Component, Relation, OneOrMore, role, model, use
from execution_concepts import Policy, Source, Cites
from execution_baseline import Design, Quality, PhaseZero
from execution_decisions import Diagnostics
from december import OwnerReview, DiagnosticCompatibility

class Guides(Relation):
    targets = role(DiagnosticCompatibility, cardinality=OneOrMore)

class MachineAudience(Source):
    """Owner guidance during the December 12 voice review, attributed summary."""
    direction = 'LLMs are primary users. A structured compiler response may expose more diagnostic detail than the human presentation. GWZ JSON and JSONL are examples.'
    limit = 'No particular spelling, new endpoint or schema version was requested.'

class ExistingOutput(Source):
    """GARNS already separates the report from its stream of positioned diagnostics."""
    member = 'bb0b1f95397011ca1ccb7fe0c615a2d795bc2953'
    sources = 'README.md Diagnostic output, garns/diagnostics.py record and emit, garns/validator.py main, tests/test_diagnostic_output.py'
    route = 'python -m garns check model.garns --json --diagnostic-format=jsonl'
    behaviour = 'Read garns.frontend.v1 on stdout when a report exists. Read each garns.diagnostic.v1 line independently on stderr. Check the exit code even when stdout is empty or the report passed with incomplete obligations.'
    evidence = 'A local missing-path usage check with both options emitted E_CLI. Static inspection shows that check forwards related notes but does not populate candidate and provenance details for ordinary semantic errors.'

class MachineGuidance(Policy):
    """Proposed use of existing channels for agent-facing explanations."""
    recommendation = 'Use the existing structured route first. Keep DR-8 codes, anchors and order consistent with human rendering. Preserve schema and exit semantics. Record raw messages without using prose for classification.'
    example = 'For a zip failure, identify the conflicting packs, lengths, source positions and which lengths are fixed. For specialization failure, distinguish rejected candidates from a hard error and identify the decisive condition.'
    boundary = 'Those examples are proposed content. Assess available facts and compatibility before adding fields or a versioned interface. No extra output channel is a prerequisite for the engine.'
    guides = Guides[DiagnosticCompatibility]
    cites = Cites[MachineAudience, ExistingOutput]

@model
class StructuredOutput(Component):
    """Scope and evidence for machine-readable diagnostics."""
    owner = use(OwnerReview)
    design = use(Design)
    quality = use(Quality)
    phase_zero = use(PhaseZero)
    question = use(Diagnostics)
    ruling = use(DiagnosticCompatibility)
    direction = use(MachineAudience)
    observation = use(ExistingOutput)
    guidance = use(MachineGuidance)
