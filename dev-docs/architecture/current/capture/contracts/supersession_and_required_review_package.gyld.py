"""contracts/supersession_and_required_review_package: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract, SourcePassage
from garns_state_relations import Cites, Constrains, PartOf
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection11(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection11Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Supersession and required review package'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection11Part1(SourcePassage):
    """
    ## Supersession and required review package
    
    | Earlier normative rule | Consolidated replacement |
    | --- | --- |
    | Retain v1 read/write, explicit legacy producer, downgrade and parallel compatibility goldens
     | Operator requires one current format: remove compatibility paths, reject unsupported 
    versions, migrate all 22 current snapshots while preserving semantic assertions. |
    | Component roles limited to primary/base/definition and owning membership only | Add non-
    owning Surface projection role/links/complete known partition; canonical ownership/inventory 
    unchanged. |
    | Named base contributes only alias | Named base contributes inherited member domain plus 
    alias; retain actual context before dereference. |
    | Every ambiguity needs two distinct declarations | Bounded canonical-formal exception with 
    two distinct actual provider/definition/full-binding contexts. |
    | All inspectable namespaces have complete finite universes; unknown always miss | Explicit 
    complete/pending universe, exact known rows, unsupported unknown remainder. |
    | Empty projected public subset has no row and always E_MEMBER; inline excluded outcomes | 
    Every known partition name has a root-keyed row; explicit absent distinguishes checked absence
     from private error. No competing inline excluded-outcome fields. |
    | Target contextual domain derives only Resource.fields/row links; referent must belong to 
    record | Include actual resource-owned canonical fields, especially rowless identity key, 
    without changing Resource.fields. |
    | Literal result_type always required/intrinsic; raw declaration results globally Type-only | 
    Preserve actual None and scoped actual Declaration observations/classes; validate intrinsic 
    only when Some. |
    | Physical occurrence record equals public semantic identity | ViewConstant uses typed value 
    identity; other occurrence records explicitly link canonical semantic references. Physical 
    origins/arguments remain per-use without changing canonical identity. |
    
    The review object includes this full contract and coverage ledger, original Component/Literal 
    drafts, both earlier Namespace reports, remediation history and parent's exact operator-
    decision record. The same two axes assess technical correctness, scope/provenance, source-
    owner prerequisites, minimality, open choices and history classification. A fresh replacement 
    is appropriate only if the review interface materially changed; do not exceed two simultaneous
     review agents or reset history by renaming.
    
    Required proofs include: same/cross-owner generic rows; Source/View and governed Target API 
    classes; rowless extern key; canonical versus contextual fields and nested suffixes; 
    complete/malformed reverse domains; Surface 
    public/private/unmarked/formal/alias/empty/bound/generic/specialization-family cases; 
    Left/Surface known-private and at least two unknown pending names; selected bound shared 
    diamond; named/unqualified bases, distinct equal-binding providers and repeated same-provider 
    deduplication; scalar actual Declaration classes; explicit/default/named/forwarded duplicate-
    value Concept arguments with semantic identity and per-use origins; literal None versus 
    observed runtime type and no-value/null separation; requirements/attachments; every admitted 
    type/callable/query/member row in the ledger; stable IDs with changed origins; live/imported 
    visitor behavior; migrated current-format goldens and unsupported-version rejection; malformed
     categories/links/omissions including unused records; generated Rust/Python JSON/CBOR 
    roundtrips; supplied-CST/no-Python/no-source-reopen execution.
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection11]
    cites = Cites[TransportContract, TransportAcceptance]

class TransportSection11Part2(SourcePassage):
    """
    **Wire design versus implementation:** semantic_reference, contextual domains, 
    status/projection/absent behavior and owner-aware serialization are specified here. Complete 
    bound-argument provenance, every native IdentityRole path, anonymous/query rows and per-kind 
    admission remain implementation proof obligations under those shapes, not claims of current 
    completeness. A producer failure cannot be hidden by claiming the format is sufficient. Both 
    replacement reviews must return GO before implementation resumes; the user has authorized 
    proceeding autonomously after that gate. Source review, full acceptance gates and production 
    cutover remain required; no additional user confirmation is required merely to start the 
    already-authorized post-GO implementation.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection11]
    cites = Cites[TransportContract, TransportAcceptance]

