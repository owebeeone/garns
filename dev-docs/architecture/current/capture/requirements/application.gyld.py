"""requirements/application: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites, Supports
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_CstContract import (
    CstContract,
)
from garns_state_sources_ExactNumbers import (
    ExactNumbers,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_PhaseThree import (
    PhaseThree,
)
from garns_state_sources_ProductReadme import (
    ProductReadme,
)
from garns_state_sources_SchedulerPhaseTwo import (
    SchedulerPhaseTwo,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportAuthority import (
    TransportAuthority,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class NativeConsumers(Requirement):
    """
    Production entry points shall obtain semantic resolution, diagnostics and graph facts from the Rust scheduler. No silent Python semantic fallback. The current source still routes to Python and therefore does not satisfy the target.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[PhaseThree, OperatorDecisions]
    supports = Supports[NativeCompletion]

class OutputAndPending(Requirement):
    """
    D-32(a) requires existing public graph contracts plus explicit generic dependencies: pending applications, symbolic inputs/bindings, origins and dependent declarations. Narrowing to namespace-only pending needs an explicit scope decision, not a reviewer preference.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[OperatorDecisions, PhaseThree]
    supports = Supports[NativeCompletion]

class LoadedCst(Requirement):
    """
    from_documents consumes already loaded validated CST snapshots; resolve_garns loads once. Native failure does not trigger source reopen/reparse or a second semantic resolver.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[PhaseThree, CstContract, TransportContract]
    supports = Supports[NativeCompletion]

class OneFormat(Requirement):
    """
    One current graph format only; reject other versions before linking; remove compatibility readers/producers/downgrades. Preserve root/library/scalar semantics and do not invent worlds to encode them.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[TransportAuthority, TransportAcceptance, TransportContract]
    supports = Supports[NativeCompletion]

class GoldenProduct(Requirement):
    """
    Migrate all 22 existing graph JSON snapshots to actual current-format production output, preserving source programs, root outcomes, identity/sharing and stable order. A changed semantic result needs contract evidence. No parallel v1 corpus.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[TransportContract, PhaseThree]
    supports = Supports[NativeCompletion]

class NativeFacts(Requirement):
    """
    Retain actual owner, binding/use provenance, query roots, requirements and attachments in same-session checked facts before publication. Serializer/importer cannot reconstruct missing meaning from report text.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[TransportContract]
    supports = Supports[NativeCompletion]

class ExactValues(Requirement):
    """
    Preserve arbitrary-size integers exactly. Graph typed integer payloads remain decimal strings; report JSON numbers use the approved arbitrary_precision feature. Literal observations and semantic constant identity remain distinct.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[ExactNumbers, TransportContract]
    supports = Supports[NativeCompletion]

class CompleteVsPassed(Requirement):
    """
    A successful partial check is not complete analysis. Pending obligations and coverage status remain separate, with existing CLI/report semantics and no fabricated empty success.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[PhaseThree, ProductReadme]
    supports = Supports[NativeCompletion]

class Privacy(Requirement):
    """
    Access and candidate selection retain proper scope and caller permissions. Shared alias success cannot grant private access; failed access cannot poison an authorised caller. Import validates structure, not source/compiler truth.
    """
    status = 'source-backed requirement; satisfaction not asserted'
    cites = Cites[SchedulerPhaseTwo, TransportContract]
    supports = Supports[NativeCompletion]

