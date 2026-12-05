"""Assembly only: no duplicated domain information."""
from gyld import Component, use
from garns_state_purpose_boundaries import (
    CaptureBoundary,
    ProductionBoundary,
    CoverageDeclaration,
)
from garns_state_purpose_outcomes import (
    NativeCompletion,
    SchemaUsability,
)
from garns_state_requirements_quality_r1 import (
    QualityR1,
)
from garns_state_requirements_quality_r2 import (
    QualityR2,
)
from garns_state_requirements_quality_r3 import (
    QualityR3,
)
from garns_state_sources_CanonicalGrammar import (
    CanonicalGrammar,
)
from garns_state_sources_CapturePractice import (
    CapturePractice,
)
from garns_state_sources_CstContract import (
    CstContract,
)
from garns_state_sources_FrontEndStructure import (
    FrontEndStructure,
)
from garns_state_sources_FrontendRevision import (
    FrontendRevision,
)
from garns_state_sources_GraphApiDocument import (
    GraphApiDocument,
)
from garns_state_sources_MigrationBacklog import (
    MigrationBacklog,
)
from garns_state_sources_PublicGraphAbcs import (
    PublicGraphAbcs,
)
from garns_state_sources_SchemaAcceptance import (
    SchemaAcceptance,
)
from garns_state_sources_TemplateReference import (
    TemplateReference,
)

class StateIndex2(Component):
    """Flat root slots; record ownership is not code/deployment ownership."""
    graphapidocument = use(GraphApiDocument)
    templatereference = use(TemplateReference)
    frontendrevision = use(FrontendRevision)
    cstcontract = use(CstContract)
    frontendstructure = use(FrontEndStructure)
    migrationbacklog = use(MigrationBacklog)
    schemaacceptance = use(SchemaAcceptance)
    publicgraphabcs = use(PublicGraphAbcs)
    canonicalgrammar = use(CanonicalGrammar)
    capturepractice = use(CapturePractice)
    nativecompletion = use(NativeCompletion)
    schemausability = use(SchemaUsability)
    captureboundary = use(CaptureBoundary)
    productionboundary = use(ProductionBoundary)
    coveragedeclaration = use(CoverageDeclaration)
    qualityr1 = use(QualityR1)
    qualityr2 = use(QualityR2)
    qualityr3 = use(QualityR3)
