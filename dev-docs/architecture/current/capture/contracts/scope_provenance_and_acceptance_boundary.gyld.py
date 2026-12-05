"""contracts/scope_provenance_and_acceptance_boundary: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract
from garns_state_relations import Cites, Constrains
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection1(Contract):
    """
    ## Scope, provenance and acceptance boundary
    
    The deliverable is one coherent GARNS graph contract covering existing public declaration/expression APIs, component namespaces, contextual field references, Surface projection and honest pending inspection. It incorporates the accepted ComponentTransport design (`f07930e9976830749d69a5a48155618d95c34eea`), the accepted LiteralTransport design (`96d92c68ced70a2b617ab158cef192633c0db994`), and the confirmed completeness findings below. Their unchanged requirements remain in force; the explicit supersession table here identifies changes. This document replaces the earlier append-only normative sections of this NamespaceReference draft.
    
    Potential implementation is limited to GARNS-owned schema/generated records, same-session native fact bridges, publisher/importer/immutable views, and existing Python graph bindings. **The installed released `taut-proto==0.11.1` compiler/runtime and grammar remain reference-only. Sibling Taut source checkouts are not build or review inputs.** The independently authorized release switch is pinned at root `60262712dcedc0fc27edfe37845932d5f9621ac5`, GARNS `0dbd82a2f165c2e7d1d4cd4f9452c3866fe85ebf`. Existing supported enum/message/nullable-reference/sequence generation routes suffice for the proposed wire deltas; no dependency change is demonstrated necessary. There is no query execution, provider backend, new workflow semantics, Python checker fallback, second resolver run or generic dynamic-message payload.
    
    Both review axes must return GO on the replacement contract before the user-authorized implementation proceeds autonomously. A design GO is not source acceptance. Full acceptance requires the API coverage matrix, actual-source/live/imported tests, corruption checks, migrated current-format JSON goldens and source review. The wire choices below are normative design decisions. Their producer and source-to-import tests are implementation acceptance obligations, not claims that the unfinished producers already exist. An unwired existing field does not justify a new field by itself.
    """
    source_heading = 'Scope, provenance and acceptance boundary'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

