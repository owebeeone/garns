# Draft Architecture One — generated architecture and requirements

> GENERATED VIEW. Edit the linked Gyld records and regenerate; do not maintain this as a separate plan.

**Lifecycle: draft. Approval: none. Implementation authority: none.**

This projects the compiled Gyld proposal and captured requirement corpus. It does not approve the architecture,
certify complete requirements, or claim any Rust implementation or acceptance test exists.

## Contents

- [Coverage and limits](#coverage-and-limits)
- [Proposal and provenance](#proposal-and-provenance)
- [File/interface structure](#fileinterface-structure)
- [Boundary contracts](#boundary-contracts)
- [Draft obligations and allocations](#draft-obligations-and-allocations)
- [Open design questions](#open-design-questions)
- [Captured requirements](#captured-requirements)
- [Requirement context and qualifications](#requirement-context-and-qualifications)
- [Capture-practice requirements](#capture-practice-requirements)

## Coverage and limits

The view includes all 69 proposed file/interface records, 19 boundary contracts,
15 draft obligations, 8 open design questions, 244 captured Requirement records,
34 source-passage continuations, and 9 capture-practice requirements.

**Are all actual requirements captured? Not established.** These are all requirements in the selected Gyld corpus,
not proof that the corpus exhausts the language, public APIs, source instructions or future consumers.

- Detailed causal ledger cells and broader language/API material remain source-linked; a captured row identifier is not the full cell contract.
- The broad captured requirements have not been individually allocated/adjudicated against every draft file and acceptance case.
- Draft obligation allocations below are explicit Requires links; they are not implementation or passing evidence.
- No mapping is inferred from similar names, prose mentions, source citations or old test counts.
- Capture records include dated historical requirements and supersession qualifiers; they are not all new greenfield decisions.
- Eight explicit definition questions remain open. Exact signatures, data layouts, wire shapes and complete coverage decisions remain unsettled.
- Relative references inside captured passages are shown literally; no historical documents or references are repaired.
- This validates authoring pins and compiles Gyld. It does not repair/revalidate every historical external document path after archival.
- Backend implementation and private schemas are outside this frontend proposal. Python is the required access layer; no Python evaluator, fallback or oracle tests. No standalone Rust CLI is proposed.
- New workspace instructions and uncaptured owner decisions still require explicit capture/adjudication; this view cannot infer them.

## Proposal and provenance

### OwnerBrief

*SourceArtifact · [Gyld source](../proposal.gyld.py)*

Owner requested a greenfield Rust architecture in Gyld, mapped to proposed files and interface responsibilities, with Python access; later clarification below is controlling.

**source kind:** attributed conversation summary, 3 November 2026

**authority:** authoring this draft only; no Rust implementation, deletion, reuse or release approval

### OwnerClarification

*SourceArtifact · [Gyld source](../proposal.gyld.py)*

Owner requires Python as access to the Rust library, not a Python evaluator or reference oracle; requests remediation of the first architecture critique.

**authority:** requirements clarification and draft remediation only; architecture remains unapproved

**provenance:** attributed conversation summary, not an exported transcript

### DraftArchitectureOne

*Proposal · [Gyld source](../proposal.gyld.py)*

A Rust semantic compiler and immutable inspectable program, designed without assuming existing implementation reuse.

**title:** Draft Architecture One

**lifecycle:** draft

**revision:** 2

**completeness:** structured candidate; detailed signatures, storage layouts and coverage adjudication remain open

**approval:** none

**implementation authority:** none

**reuse policy:** requirements and lessons first; assess code reuse only after the architecture is selected

**source root:** unselected future Rust project; proposed paths are relative, not created files

**python policy:** required Python access to Rust library; no Python semantic evaluator, fallback or oracle tests

**standalone rust cli:** not required and removed from the proposal

**granularity:** file boundaries are proposed cohesive responsibilities, not a mandate to multiply helper files

**change policy:** preserve reviewed content identity; later acceptance must explicitly name an exact revision

**Cites:** OwnerClarification, OwnerBrief

### QualitySource

*SourceArtifact · [Gyld source](../sources.gyld.py)*

R1 through R8 sibling records are controlling quality requirements; full clauses remain at their captured paths.

**path:** ../current/capture/requirements/quality_r1.gyld.py

**sha256:** dd7db2c1f9bc192d860bb17433ab09b0dfe6b40e99a43a119ac3b523f57a54c4

**reference inventory sha256:** dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953

**evidence scope:** requirement/lesson source, not evidence of implementation acceptance

### ApplicationSource

*SourceArtifact · [Gyld source](../sources.gyld.py)*

Native facts, loaded input, one format, pending, exact values, privacy and consumer obligations.

**path:** ../current/capture/requirements/application.gyld.py

**sha256:** 9f8562fe9365398c91297691eccf1ac28940fb2e48d1918da6e1e5f5b994b8e0

**reference inventory sha256:** dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953

**evidence scope:** requirement/lesson source, not evidence of implementation acceptance

### LanguageSource

*SourceArtifact · [Gyld source](../sources.gyld.py)*

D/H and causal requirement siblings retain the language rules; no blanket conformance claim.

**path:** ../current/capture/requirements/language_d1.gyld.py

**sha256:** 3b61167d948ec6e138154de3a084e54981cfc816ae4ca69af80c92450b1b838f

**reference inventory sha256:** dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953

**evidence scope:** requirement/lesson source, not evidence of implementation acceptance

### LessonSource

*SourceArtifact · [Gyld source](../sources.gyld.py)*

Do not confuse scheduler tests with publication or consumer acceptance; recognise substantial work packages.

**path:** ../current/capture/retrospective/lessons.gyld.py

**sha256:** 0a9f7bacba0713170458443023db1fdf5291f7f0e1c499d63590bc21eb17bd07

**reference inventory sha256:** dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953

**evidence scope:** requirement/lesson source, not evidence of implementation acceptance

### MeaningSource

*SourceArtifact · [Gyld source](../sources.gyld.py)*

Semantic identity/use, owner roles, outcomes, literal observations and snapshot trust.

**path:** ../current/capture/meaning/distinctions.gyld.py

**sha256:** 8846e834971bd07493beab97249ed8a78d915b9fec93aadf9695176d35fb4db6

**reference inventory sha256:** dc519de96931e7347cc117963fd9b80a8fe94f0ff7f7278b39f97e1f9967f953

**evidence scope:** requirement/lesson source, not evidence of implementation acceptance

## Semantic ownership and design analysis

### RuleCausalLedger

*RuleAllocation · [Gyld source](../allocations/RuleCausalLedger.gyld.py)*

shared causal decision procedure; 187 captured rows remain individually subject to producer/test adjudication

**source record:** causal ledger row family

**source path:** ../current/capture/requirements/causal_principle.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** 187 row-level mappings not yet adjudicated; common procedure does not certify every case

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD1

*RuleAllocation · [Gyld source](../allocations/RuleD1.gyld.py)*

pack syntax, formal positions and bracket receiver syntax

**source record:** LanguageD1

**source path:** ../current/capture/requirements/language_d1.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD2

*RuleAllocation · [Gyld source](../allocations/RuleD2.gyld.py)*

trailing primary pack, specialization capture headers and positional/default binding

**source record:** LanguageD2

**source path:** ../current/capture/requirements/language_d2.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD3

*RuleAllocation · [Gyld source](../allocations/RuleD3.gyld.py)*

forwarding, elementwise zip, concatenation, pending lengths and expansion context

**source record:** LanguageD3

**source path:** ../current/capture/requirements/language_d3.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD4

*RuleAllocation · [Gyld source](../allocations/RuleD4.gyld.py)*

sequence matching, deduction, repeated captures and subsumption ordering

**source record:** LanguageD4

**source path:** ../current/capture/requirements/language_d4.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleD5

*RuleAllocation · [Gyld source](../allocations/RuleD5.gyld.py)*

pack indexing and selected element identity/provenance

**source record:** LanguageD5

**source path:** ../current/capture/requirements/language_d5.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleD6

*RuleAllocation · [Gyld source](../allocations/RuleD6.gyld.py)*

known/dependent/unknown-length representation, one pack slot and empty versus unbound

**source record:** LanguageD6

**source path:** ../current/capture/requirements/language_d6.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD7

*RuleAllocation · [Gyld source](../allocations/RuleD7.gyld.py)*

pack formal kind/default/visibility restrictions and consumption

**source record:** LanguageD7

**source path:** ../current/capture/requirements/language_d7.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleD8

*RuleAllocation · [Gyld source](../allocations/RuleD8.gyld.py)*

formed scalar/pack kind, nominal constraint, family and component admission

**source record:** LanguageD8

**source path:** ../current/capture/requirements/language_d8.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleDiagnostics

*RuleAllocation · [Gyld source](../allocations/RuleDiagnostics.gyld.py)*

positioned pack and reused argument/family/selection/cycle diagnostic contracts

**source record:** PackDiagnostics

**source path:** ../current/capture/requirements/packdiagnostics.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleH1

*RuleAllocation · [Gyld source](../allocations/RuleH1.gyld.py)*

consumption never re-forms; scalar auto-application differs from captured family consumption

**source record:** LanguageH1

**source path:** ../current/capture/requirements/language_h1.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleH2

*RuleAllocation · [Gyld source](../allocations/RuleH2.gyld.py)*

satisfies relation, reversed nested signatures, formal-default completion and family-pattern ordering

**source record:** LanguageH2

**source path:** ../current/capture/requirements/language_h2.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleH3

*RuleAllocation · [Gyld source](../allocations/RuleH3.gyld.py)*

classify by syntax and actual receiver; runtime/unknown receivers not guessed

**source record:** LanguageH3

**source path:** ../current/capture/requirements/language_h3.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**Cites:** LanguageSource

**InProposal:** DraftArchitectureOne

### RuleH4

*RuleAllocation · [Gyld source](../allocations/RuleH4.gyld.py)*

shared depth budget, flat iterative packs, all recursion paths and R4 policy

**source record:** LanguageH4

**source path:** ../current/capture/requirements/language_h4.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleH5

*RuleAllocation · [Gyld source](../allocations/RuleH5.gyld.py)*

every templatable kind and admitted site routes through shared owners; unsupported is not a skip

**source record:** LanguageH5

**source path:** ../current/capture/requirements/language_h5.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### RuleH6

*RuleAllocation · [Gyld source](../allocations/RuleH6.gyld.py)*

constant list indexing is language-wide, not a pack-only evaluator fork

**source record:** LanguageH6

**source path:** ../current/capture/requirements/language_h6.gyld.py

**allocation status:** draft authoritative service assignment, not an implementation/acceptance claim

**detailed coverage:** full source-qualified rule/parts remain controlling; exact acceptance cases must cover all subclauses

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

### FrozenHandleProtocol

*DesignAnalysis · [Gyld source](../analysis/FrozenHandleProtocol.gyld.py)*

Candidate construction, sealing and handle-lifetime design

**mechanism:** Definition collection freezes authored source/scopes first. Semantic Session then exclusively owns append-only arenas/interner indexes. Existing records are immutable; insertions return typed IDs, not references retained across vector growth. Finish consumes Session/ProgramBuilder and transfers arenas to Snapshot, dropping mutation capabilities. Frozen views retain one shared owner. Pending outcomes can be sealed if explicit; getters cannot resume evaluation. Import constructs an unpublished candidate and passes the same integrity gate.

**limits:** Exact arena representation, session branding and physical sharing granularity remain open; no implicit incremental Session after finish is promised.

**status:** concrete draft candidate; not owner approval of architecture

**InProposal:** DraftArchitectureOne

**Cites:** OwnerClarification

### IndependentAcceptance

*DesignAnalysis · [Gyld source](../analysis/IndependentAcceptance.gyld.py)*

Requirements-derived compatibility and golden evidence

**mechanism:** Python is required access, never a semantic oracle. Preserve required admitted behavior and explicitly approved corrections with independently adjudicated expected results. CompatibilityTests owns code/message/position/order checks; GoldenContractTests owns the 22 current-format source fixtures and semantic assertions. Historical Python-comparison wording does not re-authorise running that evaluator.

**limits:** Complete baseline inventory, every causal row and public API observation still require adjudication; do not declare completeness from aggregate pass counts.

**status:** concrete draft candidate; not owner approval of architecture

**InProposal:** DraftArchitectureOne

**Cites:** OwnerClarification

### NativeParserDependency

*DesignAnalysis · [Gyld source](../analysis/NativeParserDependency.gyld.py)*

Explicit native parser/CST dependency

**mechanism:** Syntax wraps the existing native Rust parser and canonical grammar/CST contract, or validates already supplied syntax. Parser reuse is a named input dependency, not reuse of evaluator implementation. No new grammar/parser project or Python semantic interpreter is assumed.

**limits:** Exact crate/version and syntax-decoder boundary remain to select; invalid input/depth errors retain required contracts.

**status:** concrete draft candidate; not owner approval of architecture

**inspected current boundary:** root native/syntax returns an owned Value; resolver borrows &Value; native/parser value_dict constructs PyDict/PyList copies. This observation does not change parser code.

**boundary correction candidate:** reuse grammar/parser computation behind Syntax, but expose an immutable native result wrapper to required Python access; do not inherit mutable serialization as the primary interface

**InProposal:** DraftArchitectureOne

**Cites:** OwnerClarification

### ReviewResponse

*DesignAnalysis · [Gyld source](../analysis/ReviewResponse.gyld.py)*

First critique disposition

**mechanism:** Explicit variadic services and D/H allocations replace passing mentions. Distinct lifecycle and boundary contracts replace repeated text. Model/data names are separated from checking operations. Parser and Taut dependencies are declared. Dedicated compatibility/golden cases added. Required Python access replaces optional binding; standalone Rust CLI removed.

**limits:** This is remediation of draft structure, not architecture approval or source implementation; 187-row detail remains explicitly open.

**status:** concrete draft candidate; not owner approval of architecture

**InProposal:** DraftArchitectureOne

**Cites:** OwnerClarification

### TautDependency

*DesignAnalysis · [Gyld source](../analysis/TautDependency.gyld.py)*

Explicit proposed Taut generation dependency

**mechanism:** Taut supplies generated Rust records/codecs at build time. This does not select the prior lane wire representation or reuse its semantic publisher. The schema follows the revised semantic/use model. Ordinary library use does not invoke a Python compiler.

**limits:** Exact Taut pin and wire layouts remain open; this technology choice is still part of an unapproved draft.

**status:** concrete draft candidate; not owner approval of architecture

**InProposal:** DraftArchitectureOne

**Cites:** OwnerClarification

## File/interface structure

These are paths relative to a future Rust project. They are proposed responsibilities, not created implementation files.

| Proposed file | Gyld record | Role |
| --- | --- | --- |
| `bindings/python/src/lib.rs` | [PythonBinding](../units/PythonBinding.gyld.py) | SourceFile |
| `bindings/python/tests/contracts.rs` | [PythonContractTests](../units/PythonContractTests.gyld.py) | AcceptanceCase |
| `schema/resolved_graph.taut.py` | [WireSchema](../units/WireSchema.gyld.py) | SourceFile |
| `src/check/definitions.rs` | [DeclarationChecker](../units/DeclarationChecker.gyld.py) | SourceFile |
| `src/check/expressions.rs` | [ExpressionChecker](../units/ExpressionChecker.gyld.py) | SourceFile |
| `src/check/queries.rs` | [CheckQueries](../units/CheckQueries.gyld.py) | SourceFile |
| `src/check/resources.rs` | [CheckResources](../units/CheckResources.gyld.py) | SourceFile |
| `src/check/types.rs` | [TypeChecker](../units/TypeChecker.gyld.py) | SourceFile |
| `src/collect.rs` | [Collect](../units/Collect.gyld.py) | SourceFile |
| `src/diagnostics.rs` | [Diagnostics](../units/Diagnostics.gyld.py) | SourceFile |
| `src/dispatch.rs` | [Dispatch](../units/Dispatch.gyld.py) | SourceFile |
| `src/driver.rs` | [Driver](../units/Driver.gyld.py) | SourceFile |
| `src/input/imports.rs` | [Imports](../units/Imports.gyld.py) | SourceFile |
| `src/input/sources.rs` | [Sources](../units/Sources.gyld.py) | SourceFile |
| `src/input/syntax.rs` | [Syntax](../units/Syntax.gyld.py) | SourceFile |
| `src/lib.rs` | [PublicApi](../units/PublicApi.gyld.py) | SourceFile |
| `src/model/builder.rs` | [ProgramBuilder](../units/ProgramBuilder.gyld.py) | SourceFile |
| `src/model/declarations.rs` | [DeclarationData](../units/DeclarationData.gyld.py) | SourceFile |
| `src/model/evidence.rs` | [Evidence](../units/Evidence.gyld.py) | SourceFile |
| `src/model/expressions.rs` | [ExpressionData](../units/ExpressionData.gyld.py) | SourceFile |
| `src/model/identities.rs` | [Identities](../units/Identities.gyld.py) | SourceFile |
| `src/model/integrity.rs` | [Integrity](../units/Integrity.gyld.py) | SourceFile |
| `src/model/namespaces.rs` | [Namespaces](../units/Namespaces.gyld.py) | SourceFile |
| `src/model/outcomes.rs` | [Outcomes](../units/Outcomes.gyld.py) | SourceFile |
| `src/model/packs.rs` | [PackData](../units/PackData.gyld.py) | SourceFile |
| `src/model/references.rs` | [References](../units/References.gyld.py) | SourceFile |
| `src/model/types.rs` | [Types](../units/Types.gyld.py) | SourceFile |
| `src/model/uses.rs` | [UseRecords](../units/UseRecords.gyld.py) | SourceFile |
| `src/model/values.rs` | [Values](../units/Values.gyld.py) | SourceFile |
| `src/query/engine.rs` | [QueryEngine](../units/QueryEngine.gyld.py) | SourceFile |
| `src/query/limits.rs` | [Limits](../units/Limits.gyld.py) | SourceFile |
| `src/query/protocol.rs` | [QueryProtocol](../units/QueryProtocol.gyld.py) | SourceFile |
| `src/query/work.rs` | [WorkCounters](../units/WorkCounters.gyld.py) | SourceFile |
| `src/report.rs` | [Reports](../units/Reports.gyld.py) | SourceFile |
| `src/report/naming.rs` | [NamingReport](../units/NamingReport.gyld.py) | SourceFile |
| `src/report/usage.rs` | [UsageReport](../units/UsageReport.gyld.py) | SourceFile |
| `src/semantic/admission.rs` | [CausalAdmission](../units/CausalAdmission.gyld.py) | SourceFile |
| `src/semantic/binding.rs` | [Binding](../units/Binding.gyld.py) | SourceFile |
| `src/semantic/composition.rs` | [Composition](../units/Composition.gyld.py) | SourceFile |
| `src/semantic/constants.rs` | [Constants](../units/Constants.gyld.py) | SourceFile |
| `src/semantic/expansion.rs` | [PackExpansion](../units/PackExpansion.gyld.py) | SourceFile |
| `src/semantic/families.rs` | [FamilySignatures](../units/FamilySignatures.gyld.py) | SourceFile |
| `src/semantic/indexing.rs` | [Indexing](../units/Indexing.gyld.py) | SourceFile |
| `src/semantic/lookup.rs` | [Lookup](../units/Lookup.gyld.py) | SourceFile |
| `src/semantic/patterns.rs` | [PatternRelations](../units/PatternRelations.gyld.py) | SourceFile |
| `src/semantic/selection.rs` | [Selection](../units/Selection.gyld.py) | SourceFile |
| `src/snapshot.rs` | [Snapshot](../units/Snapshot.gyld.py) | SourceFile |
| `src/transport/decode.rs` | [Decode](../units/Decode.gyld.py) | SourceFile |
| `src/transport/encode.rs` | [Encode](../units/Encode.gyld.py) | SourceFile |
| `src/transport/generated.rs` | [WireRecords](../units/WireRecords.gyld.py) | SourceFile |
| `src/transport/identity.rs` | [PortableIdentity](../units/PortableIdentity.gyld.py) | SourceFile |
| `src/transport/validate.rs` | [WireValidate](../units/WireValidate.gyld.py) | SourceFile |
| `src/views.rs` | [ReadViews](../units/ReadViews.gyld.py) | SourceFile |
| `tests/contracts/binding.rs` | [BindingContractTests](../units/BindingContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/causality.rs` | [CausalContractTests](../units/CausalContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/compatibility.rs` | [CompatibilityTests](../units/CompatibilityTests.gyld.py) | AcceptanceCase |
| `tests/contracts/demand.rs` | [DemandContractTests](../units/DemandContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/expressions.rs` | [ExpressionContractTests](../units/ExpressionContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/freeze.rs` | [FreezeContractTests](../units/FreezeContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/graph_goldens.rs` | [GoldenContractTests](../units/GoldenContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/growth.rs` | [GrowthContractTests](../units/GrowthContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/identity.rs` | [IdentityContractTests](../units/IdentityContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/indexing.rs` | [IndexContractTests](../units/IndexContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/input.rs` | [InputContractTests](../units/InputContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/namespaces.rs` | [NamespaceContractTests](../units/NamespaceContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/resources.rs` | [ResourceContractTests](../units/ResourceContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/schema.rs` | [SchemaContractTests](../units/SchemaContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/transport.rs` | [TransportContractTests](../units/TransportContractTests.gyld.py) | AcceptanceCase |
| `tests/contracts/variadic_relations.rs` | [VariadicRelationTests](../units/VariadicRelationTests.gyld.py) | AcceptanceCase |

### PythonBinding

*SourceFile · [Gyld source](../units/PythonBinding.gyld.py)*

Adapt loaded syntax, Rust public operations and frozen views to Python.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** bindings/python/src/lib.rs

**interface purpose:** Provide required Python access to Rust parsing/checking/analysis/snapshots and views.

**conceptual inputs:** Python API arguments or already loaded validated syntax

**conceptual outputs:** Python wrappers/results over the Rust-owned product

**owns:** FFI wrappers retain shared snapshot owner and validate argument lifetimes

**lifecycle:** required Python wrappers retain snapshot owner; no Python semantic state

**forbidden work:** Python semantic evaluator, fallback resolver, Python-oracle comparison tests or per-wrapper graph copies

**acceptance meaning:** native-unavailable actionable; no panic escape; loaded syntax route works without source files

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**parse result policy:** required Python API wraps native immutable parsed-document and snapshot owners; no default CST copy into mutable dictionaries/lists

**InProposal:** DraftArchitectureOne

**Requires:** ConsumerContract, FrozenSharing, RustOnlyEvaluation, InputOnce

**HasQuestion:** PackagingAndErrors

**Uses:** Decode, Encode, ReadViews, Reports, PublicApi

### PythonContractTests

*AcceptanceCase · [Gyld source](../units/PythonContractTests.gyld.py)*

Execute contract assertions: required Python access: existing required call/report observations with no Python semantics

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** bindings/python/tests/contracts.rs

**interface purpose:** Execute contract assertions: required Python access: existing required call/report observations with no Python semantics

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** required Python access: existing required call/report observations with no Python semantics

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**HasQuestion:** PackagingAndErrors

**Uses:** PythonBinding

**Assesses:** PythonAccess

**Requires:** ConsumerContract, RustOnlyEvaluation, InputOnce

### WireSchema

*SourceFile · [Gyld source](../units/WireSchema.gyld.py)*

Describe one portable record vocabulary for the chosen semantic product.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** schema/resolved_graph.taut.py

**interface purpose:** Describe one portable record vocabulary for the chosen semantic product.

**conceptual inputs:** approved semantic distinctions and observation obligations

**conceptual outputs:** generation input for Rust wire records/codecs

**owns:** build-time schema; not a Python semantic runtime

**lifecycle:** build-time/generated immutable data definitions; no semantic-session ownership

**forbidden work:** selecting language meaning, a second compatibility schema or runtime dynamic messages

**acceptance meaning:** schema represents each required boundary result; exact shapes remain unsettled

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**dependency policy:** Taut is an explicit build-time generation dependency proposed for records/codecs; wire semantics come from this new model, not copied old record shapes; version pin remains to select

**HasQuestion:** PackagingAndErrors, WireAndIdentity

**Requires:** WireIntegrity, UseProvenance, SingleAuthority

**InProposal:** DraftArchitectureOne

### DeclarationChecker

*SourceFile · [Gyld source](../units/DeclarationChecker.gyld.py)*

Check generic headers, declared contracts and deferred obligations without inventing instantiations.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/check/definitions.rs

**interface purpose:** Check generic headers, declared contracts and deferred obligations without inventing instantiations.

**conceptual inputs:** authored declaration, bindings and demand profile

**conceptual outputs:** checked declaration facts and explicit dependent obligations

**owns:** one authoritative fact set per semantic context

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** declaring complete merely because no diagnostics or skipping generic bodies indiscriminately

**acceptance meaning:** generic signatures/requirements, symbolic inputs and honest partial completion

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Outcomes, QueryProtocol, DeclarationData

**HasQuestion:** LanguageCoverage, DemandProfiles

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, LanguageContract, SingleAuthority

### ExpressionChecker

*SourceFile · [Gyld source](../units/ExpressionChecker.gyld.py)*

Check runtime expressions once and retain actual type/callee/local/use facts.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/check/expressions.rs

**interface purpose:** Check runtime expressions once and retain actual type/callee/local/use facts.

**conceptual inputs:** syntax, defining context, expected-type profile and demand

**conceptual outputs:** typed expression graph and precise diagnostics

**owns:** one checked expression owner per context; syntax shared

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** re-resolving already checked helpers in caller scope or evaluating runtime bodies

**acceptance meaning:** method receiver/callee, defaults/policies, helper alias shadowing and raw literal controls

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** DemandProfiles

**InProposal:** DraftArchitectureOne

**Requires:** ExactValues, LanguageContract, UseProvenance, SingleAuthority

**Uses:** UseRecords, ExpressionData, QueryProtocol

### CheckQueries

*SourceFile · [Gyld source](../units/CheckQueries.gyld.py)*

Check Source/View/Query bindings, joins, locals and structural projected rows.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/check/queries.rs

**interface purpose:** Check Source/View/Query bindings, joins, locals and structural projected rows.

**conceptual inputs:** query syntax, selected resources and defining contexts

**conceptual outputs:** typed query/row/local/read-dependency facts

**owns:** query binder identities and structural rows in semantic store

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** query execution, report-JSON-as-row or losing local ownership

**acceptance meaning:** empty/projected rows, exact local identity, inverse/alias joins and defining-context helpers

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**Uses:** UseRecords, ExpressionData, QueryProtocol, Types

**InProposal:** DraftArchitectureOne

**Requires:** LanguageContract, SingleAuthority, OwnerSeparation

### CheckResources

*SourceFile · [Gyld source](../units/CheckResources.gyld.py)*

Check resources, keys, identity roles, relationships and creation target attachments.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/check/resources.rs

**interface purpose:** Check resources, keys, identity roles, relationships and creation target attachments.

**conceptual inputs:** resolved resource/row/member references and selected components

**conceptual outputs:** checked field/key/relationship/attachment facts

**owns:** resource-role facts reference actual selected owners

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** backend placement/SQL or reconstructing identity from names

**acceptance meaning:** rowless implicit key; two owners over one row; contextual fields and target scopes

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**Requires:** LanguageContract, SingleAuthority, OwnerSeparation

**Uses:** Evidence, References, QueryProtocol, Types

**InProposal:** DraftArchitectureOne

### TypeChecker

*SourceFile · [Gyld source](../units/TypeChecker.gyld.py)*

Check type formation, declared constraints, conformance and callable signatures.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/check/types.rs

**interface purpose:** Check type formation, declared constraints, conformance and callable signatures.

**conceptual inputs:** resolved type/reference requests and declarations

**conceptual outputs:** canonical type facts plus conformance evidence

**owns:** type facts in semantic store

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** unproved semantic equivalence inferred from spellings or report text

**acceptance meaning:** nominal/structural/identity-role controls and purpose-specific optional/null rules

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** LanguageContract, SingleAuthority, OwnerSeparation

**HasQuestion:** LanguageCoverage

**InProposal:** DraftArchitectureOne

**Uses:** Evidence, QueryProtocol, Types

### Collect

*SourceFile · [Gyld source](../units/Collect.gyld.py)*

Collect declarations/scopes/formals and implicit language-defined members.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/collect.rs

**interface purpose:** Collect declarations/scopes/formals and implicit language-defined members.

**conceptual inputs:** admitted syntax and linked imports

**conceptual outputs:** indexed definition inventory and collection diagnostics

**owns:** exclusive definition builder before semantic queries

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** binding applications or evaluating runtime expressions

**acceptance meaning:** duplicate declarations/imported names and implicit resource keys are explicit

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Imports, DeclarationData, Diagnostics

**InProposal:** DraftArchitectureOne

**Requires:** LanguageContract, OwnerSeparation, InputOnce

### Diagnostics

*SourceFile · [Gyld source](../units/Diagnostics.gyld.py)*

Represent positioned diagnostic evidence and format it deterministically at outer boundaries.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/diagnostics.rs

**interface purpose:** Represent positioned diagnostic evidence and format it deterministically at outer boundaries.

**conceptual inputs:** typed failure codes, source spans and related evidence

**conceptual outputs:** owned diagnostics with stable ordering and context

**owns:** diagnostic records referencing source-map identity

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** choosing semantic outcomes from formatted messages

**acceptance meaning:** causal permissions, source positions, nested related evidence and stable ordering

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**required codes:** E_PACK_POSITION, E_PACK_MULTIPLE, E_PACK_PUBLIC, E_PACK_UNEXPANDED, E_EXPANSION_NOT_PACK, E_PACK_NESTED_EXPANSION, E_PACK_EXPANSION_CONTEXT, E_PACK_PATTERN, E_PACK_LENGTH_MISMATCH, E_PACK_ELEMENT_RUNTIME, E_PACK_ELEMENT_UNTYPED, E_PACK_INDEX, E_INDEX_EMPTY; reused E_ARITY/E_ARGUMENT_KIND/E_CONSTRAINT/E_FAMILY_SIGNATURE/E_NO_SPECIALIZATION/E_SPECIALIZATION_AMBIGUOUS/E_TEMPLATE_REQUIREMENT/E_INDEX_TYPE/E_CONSTANT_INVALID_VALUE and positioned cycle/depth codes

**OwnsRules:** RuleDiagnostics

**InProposal:** DraftArchitectureOne

**Requires:** DepthAndRecovery, HonestOutcomes, DeterministicIdentity

**HasQuestion:** PackagingAndErrors

### Dispatch

*SourceFile · [Gyld source](../units/Dispatch.gyld.py)*

Route each typed semantic request to its sole authoritative rule service.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/dispatch.rs

**interface purpose:** Route each typed semantic request to its sole authoritative rule service.

**conceptual inputs:** scheduled query and shared production context

**conceptual outputs:** rule step requesting dependencies or completing a typed outcome

**owns:** dispatch table; no semantic result cache independent of engine

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** a second resolver or duplicate per-consumer rule implementation

**acceptance meaning:** all semantic routes go through same dependency scheduling and result protocol

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** SingleAuthority, BoundedWork

**HasQuestion:** PackagingAndErrors

**OwnsRules:** RuleH5

**Uses:** Lookup, TypeChecker, PatternRelations, CausalAdmission, CheckQueries, FamilySignatures, Constants, Composition, Indexing, DeclarationChecker, ExpressionChecker, QueryEngine, Binding, PackExpansion, CheckResources, Selection

**InProposal:** DraftArchitectureOne

### Driver

*SourceFile · [Gyld source](../units/Driver.gyld.py)*

Apply explicit parse/check/analyze/publish demand profiles and assemble required closure.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/driver.rs

**interface purpose:** Apply explicit parse/check/analyze/publish demand profiles and assemble required closure.

**conceptual inputs:** loaded input, root demands, options and requested observations

**conceptual outputs:** checked program with per-root completion/failure and required observations

**owns:** semantic session and query engine lifecycle

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** serializer-selected roots, full language eager expansion or per-root state losing selection context

**acceptance meaning:** mixed success/failure/pending roots; selected inheritance facts; no invented worlds

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** DemandProfiles, StorageAndBorrowing

**Uses:** Dispatch, ProgramBuilder, Collect, Snapshot

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, SingleAuthority, RustOnlyEvaluation, InputOnce

### Imports

*SourceFile · [Gyld source](../units/Imports.gyld.py)*

Load/deduplicate import closure and link file names at the loading boundary.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/input/imports.rs

**interface purpose:** Load/deduplicate import closure and link file names at the loading boundary.

**conceptual inputs:** entry sources, decoded import strings, loader capability

**conceptual outputs:** one admitted document per file plus import graph

**owns:** load-session file identity and cycle state

**lifecycle:** admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape

**forbidden work:** native-path syntax changes or special server-path behavior

**acceptance meaning:** same file imported twice parsed once; backslash import error before lookup

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Requires:** InputOnce, BoundedWork

**Uses:** Syntax, Sources, Diagnostics

### Sources

*SourceFile · [Gyld source](../units/Sources.gyld.py)*

Own source bytes, logical names and source maps; accept supplied parsed documents.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/input/sources.rs

**interface purpose:** Own source bytes, logical names and source maps; accept supplied parsed documents.

**conceptual inputs:** file/source requests or caller-owned loaded syntax

**conceptual outputs:** stable source handles and positions

**owns:** source store; buffers shared into frozen snapshot

**lifecycle:** admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape

**forbidden work:** semantic lookup or allocation-dependent public names

**acceptance meaning:** same logical source names across checkout locations

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** DeterministicIdentity, InputOnce

**InProposal:** DraftArchitectureOne

**HasQuestion:** StorageAndBorrowing

### Syntax

*SourceFile · [Gyld source](../units/Syntax.gyld.py)*

Parse or validate supplied canonical syntax and expose immutable syntax handles.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/input/syntax.rs

**interface purpose:** Adapt the existing native Rust parser and canonical CST contract; validate supplied syntax without reparsing.

**conceptual inputs:** source handles or positioned supplied CST

**conceptual outputs:** syntax graph, tokens/spans or positioned syntax failures

**owns:** syntax arena; immutable once document admitted

**lifecycle:** admission owns mutable buffers/indexes; admitted source/syntax objects freeze before semantic handles escape

**forbidden work:** a replacement language grammar or a semantic resolver

**acceptance meaning:** supplied syntax accepted without parse; malformed/depth-invalid syntax rejected

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**dependency policy:** native parser/CST is an explicit external input dependency, not reuse of the abandoned semantic implementation; no new grammar/parser project

**public parse result:** publish a read-only Rust-owned parsed-document handle; Python wrapper retains its owner rather than materializing mutable dict/list trees

**supplied document policy:** foreign mutable CST input is an explicit validated snapshot-import route; do not retain caller mutation capability or silently reread source

**OwnsRules:** RuleD1

**Requires:** DepthAndRecovery, InputOnce

**InProposal:** DraftArchitectureOne

**Uses:** Sources, Diagnostics

**HasQuestion:** PackagingAndErrors

### PublicApi

*SourceFile · [Gyld source](../units/PublicApi.gyld.py)*

Expose Rust parse/check/analyze/snapshot operations and read-only handles.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/lib.rs

**interface purpose:** Expose Rust parse/check/analyze/snapshot operations and read-only handles.

**conceptual inputs:** owned sources or validated syntax plus options

**conceptual outputs:** explicit result, diagnostics and optional frozen snapshot

**owns:** public result lifetimes; caller owns returned snapshot

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** semantic rules, implicit filesystem rereads and hidden Python fallback

**acceptance meaning:** public Rust calls exercise same contract as driver

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** PackagingAndErrors

**InProposal:** DraftArchitectureOne

**Requires:** ConsumerContract, HonestOutcomes, RustOnlyEvaluation

**Uses:** Driver, ReadViews, Diagnostics

### ProgramBuilder

*SourceFile · [Gyld source](../units/ProgramBuilder.gyld.py)*

Own the developing semantic product and expose controlled insert/intern/finalize operations.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/builder.rs

**interface purpose:** Own the developing semantic product and expose controlled insert/intern/finalize operations.

**conceptual inputs:** frozen syntax/definitions, canonical facts and receipts

**conceptual outputs:** consistent semantic store and an explicitly sealed data owner

**owns:** exclusive semantic-session arenas and interning indexes; frozen declaration/source owners shared, not mutated

**lifecycle:** exclusive owner of semantic arenas; finish consumes the builder and drops all mutable capabilities

**forbidden work:** per-consumer semantic copies or mutable semantic state behind published views

**acceptance meaning:** no handle escape across snapshots; sealed object cannot be changed through public API

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**HasQuestion:** StorageAndBorrowing

**Uses:** Evidence, Namespaces, Values, UseRecords, WorkCounters, ExpressionData, DeclarationData, Types

**Requires:** FrozenSharing, SingleAuthority, BoundedWork

### DeclarationData

*SourceFile · [Gyld source](../units/DeclarationData.gyld.py)*

Store authored declarations, lexical scopes, formals, visibility and syntax links.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/declarations.rs

**interface purpose:** Store authored declarations, lexical scopes, formals, visibility and syntax links.

**conceptual inputs:** collected syntax references and scope edges

**conceptual outputs:** frozen definition inventory and indexed lexical names

**owns:** immutable authored declaration/scope store; no application state or synthetic-row insertion after declaration seal

**lifecycle:** collection then declaration seal; never mutated by later instantiation

**forbidden work:** application state or per-use declaration clones

**acceptance meaning:** definition identity is unchanged by number/order of applications

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Syntax, Identities

**InProposal:** DraftArchitectureOne

**Requires:** FrozenSharing, LanguageContract, OwnerSeparation

**HasQuestion:** StorageAndBorrowing

### Evidence

*SourceFile · [Gyld source](../units/Evidence.gyld.py)*

Retain structured dependency and failure evidence for caller-relative causal decisions.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/evidence.rs

**interface purpose:** Retain structured dependency and failure evidence for caller-relative causal decisions.

**conceptual inputs:** semantic proof recipes, input dependencies and contradiction structure

**conceptual outputs:** interned proof/evidence handles and explicit projection result

**owns:** shared evidence DAG; caller permission distinct from canonical producer result

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** flattening independent contradictions into one pair or expanding entire cause chains per caller

**acceptance meaning:** zip ownership truth table, warm/cold order and shared-body work bounds

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** UseAndBindingInterface

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

**InProposal:** DraftArchitectureOne

**Uses:** Identities

### ExpressionData

*SourceFile · [Gyld source](../units/ExpressionData.gyld.py)*

Retain checked runtime expressions and queries with syntax, type and reference links.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/expressions.rs

**interface purpose:** Retain checked runtime expressions and queries with syntax, type and reference links.

**conceptual inputs:** checked operations, child expressions, locals, effects and optional observations

**conceptual outputs:** typed expression handles with real binding/callee/query relationships

**owns:** expression arena; shares syntax/types/references/use records

**lifecycle:** append checked nodes under a request, freeze with semantic session

**forbidden work:** backend SQL or reinterpreting helper bodies under caller context

**acceptance meaning:** runtime named arguments, locals, helpers and no-value body observations

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Outcomes, Values, UseRecords, Types

**InProposal:** DraftArchitectureOne

**Requires:** ExactValues, UseProvenance, SingleAuthority

**HasQuestion:** StorageAndBorrowing

### Identities

*SourceFile · [Gyld source](../units/Identities.gyld.py)*

Define distinct internal handles and nominal/structural identity domains.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/identities.rs

**interface purpose:** Define distinct internal handles and nominal/structural identity domains.

**conceptual inputs:** canonical semantic identity ingredients

**conceptual outputs:** small typed handles and interned semantic equality keys

**owns:** interner-owned canonical identity; no per-use source location in semantic equality

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** merging owners/roles or calling source coordinates semantic identity

**acceptance meaning:** equal meanings share; distinct nominal owners stay distinct

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**HasQuestion:** WireAndIdentity, StorageAndBorrowing

**Requires:** DeterministicIdentity, OwnerSeparation, BoundedWork

### Integrity

*SourceFile · [Gyld source](../units/Integrity.gyld.py)*

Validate linked semantic structure once under the same contract for live and imported candidates.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/integrity.rs

**interface purpose:** check ownership, reference/category consistency, use associations, cycles and coverage assertions on a linked candidate

**conceptual inputs:** unpublished linked semantic candidate including unused imported records

**conceptual outputs:** validated candidate or structured integrity errors before any public view escapes

**owns:** temporary validation indexes; no semantic Session, name lookup or evaluation

**lifecycle:** read-only candidate checks before exposure, shared by live and imported paths

**forbidden work:** prove compiler claims against original source, re-resolve, copy canonical declarations or create divergent live/import rules

**acceptance meaning:** same malformed relationship rejected for live and imported data; all unused records checked

**complexity contract:** indexed linear/output-sensitive checks; no full clone-equivalence proof

**interface detail:** exact candidate accessor and validated capability types remain open

**status:** draft file boundary; no implementation or conformance claimed

**InProposal:** DraftArchitectureOne

**Uses:** ProgramBuilder, Diagnostics

**Requires:** FrozenSharing, WireIntegrity, OwnerSeparation

### Namespaces

*SourceFile · [Gyld source](../units/Namespaces.gyld.py)*

Store the resolved known-name domain, contextual edges and explicit dependent remainder.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/namespaces.rs

**interface purpose:** Store the resolved known-name domain, contextual edges and explicit dependent remainder.

**conceptual inputs:** authoritative member/visibility/provider outcomes

**conceptual outputs:** immutable indexed namespace observations

**owns:** semantic namespace records shared by instances/views

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** discovering a semantic winner during import/read or flattening away private known results

**acceptance meaning:** known inaccessible/absent/ambiguous rows override unknown pending remainder

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** Outcomes, References

**Requires:** HonestOutcomes, SingleAuthority, OwnerSeparation

**HasQuestion:** NamespaceObservation

### Outcomes

*SourceFile · [Gyld source](../units/Outcomes.gyld.py)*

Provide explicit resolved/dependent/failed/unsupported result semantics.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/outcomes.rs

**interface purpose:** Provide explicit resolved/dependent/failed/unsupported result semantics.

**conceptual inputs:** facts, semantic obligations and evidence handles

**conceptual outputs:** typed outcomes with diagnostic evidence and completion information

**owns:** immutable outcome payloads; diagnostics formatted later

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** inferring pending from text, empty members or nullable values

**acceptance meaning:** every outcome survives check/publication/report handoffs unchanged

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** PackagingAndErrors

**Requires:** HonestOutcomes, SingleAuthority

**InProposal:** DraftArchitectureOne

**Uses:** Evidence, References

### PackData

*SourceFile · [Gyld source](../units/PackData.gyld.py)*

Represent concrete, dependent-element and unknown-length sequences plus normalized sequence patterns.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/packs.rs

**interface purpose:** Represent concrete, dependent-element and unknown-length sequences plus normalized sequence patterns.

**conceptual inputs:** formed element handles, fixed pattern prefix and optional trailing capture

**conceptual outputs:** interned pack/sequence handles, shape/length proofs and shared suffix views

**owns:** immutable canonical sequences in session arenas; use provenance stored separately

**forbidden work:** unknown length as zero; copied tails; flattening pending elements into concrete values

**acceptance meaning:** empty versus unbound packs, equal repeated captures, shared suffix work and every nested sequence

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** One child per primary formal; pack child is one sequence handle. Pattern contains a fixed prefix and at most one tail. Shape facts may be known while element values are pending.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** intern once; suffixes share parent storage; known/pending shape explicit

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**OwnsRules:** RuleD6

**HasQuestion:** UseAndBindingInterface

**InProposal:** DraftArchitectureOne

**Uses:** Evidence, References, Identities

### References

*SourceFile · [Gyld source](../units/References.gyld.py)*

Describe a semantic referent under its meaningful binding and instance context.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/references.rs

**interface purpose:** Describe a semantic referent under its meaningful binding and instance context.

**conceptual inputs:** declaration handle, environment, component and optional role context

**conceptual outputs:** canonical contextual semantic reference

**owns:** compact interned reference; shares declaration payload

**lifecycle:** intern immutable canonical reference/context records; never mutate existing entries

**forbidden work:** duplicate authored declaration records for each access

**acceptance meaning:** same canonical declaration with different legitimate contexts stays interpretable

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** UseAndBindingInterface

**Uses:** Identities, DeclarationData

**InProposal:** DraftArchitectureOne

**Requires:** FrozenSharing, UseProvenance, OwnerSeparation

### Types

*SourceFile · [Gyld source](../units/Types.gyld.py)*

Represent semantic types, structural/query rows and purpose-specific wrappers.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/types.rs

**interface purpose:** Represent semantic types, structural/query rows and purpose-specific wrappers.

**conceptual inputs:** canonical type arguments, field schemas and defining owners

**conceptual outputs:** typed handles with declared equality semantics

**owns:** type arena; synthetic semantic rows explicitly marked

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** pretending anonymous rows are authored definitions or selecting equality by convenience

**acceptance meaning:** nominal/structural controls; empty and projected row field identities

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** ExactValues, LanguageContract, OwnerSeparation

**HasQuestion:** StorageAndBorrowing

**Uses:** References, Identities

**InProposal:** DraftArchitectureOne

### UseRecords

*SourceFile · [Gyld source](../units/UseRecords.gyld.py)*

Store compact per-occurrence argument, default and forwarding receipts.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/uses.rs

**interface purpose:** Store compact per-occurrence argument, default and forwarding receipts.

**conceptual inputs:** source occurrence, canonical reference, formal associations and child uses

**conceptual outputs:** use handles carrying origin without changing semantic identity

**owns:** append-only use arena; explicit parent/child links and shared payload handles

**lifecycle:** append exact occurrence associations; canonical payload remains shared; freeze at session finish

**forbidden work:** event-history search or copied declaration metadata as origin storage

**acceptance meaning:** nested equal applications share meaning while origins and formal slots differ

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** FrozenSharing, UseProvenance, BoundedWork

**Uses:** Syntax, Values, References

**InProposal:** DraftArchitectureOne

**HasQuestion:** UseAndBindingInterface

### Values

*SourceFile · [Gyld source](../units/Values.gyld.py)*

Represent exact semantic constants independently from raw literal observations.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/model/values.rs

**interface purpose:** Represent exact semantic constants independently from raw literal observations.

**conceptual inputs:** admitted typed values and literal payloads

**conceptual outputs:** exact value handles and canonical equality

**owns:** value interner; raw spelling remains a source-use observation

**lifecycle:** canonical immutable records allocated through ProgramBuilder; indexes mutable only inside the owning session

**forbidden work:** float conversion of exact numbers or invented value kinds

**acceptance meaning:** large integers/decimals, false/zero/null remain precise and distinct

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** Identities, Types

**Requires:** ExactValues, BoundedWork

### QueryEngine

*SourceFile · [Gyld source](../units/QueryEngine.gyld.py)*

Run/intern memoized semantic requests, wait dependencies, detect cycles and resume outcomes.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/query/engine.rs

**interface purpose:** Run/intern memoized semantic requests, wait dependencies, detect cycles and resume outcomes.

**conceptual inputs:** query requests and dependency transitions

**conceptual outputs:** one completed producer result or explicit pending/failure

**owns:** session-local tasks, wait graph and results

**lifecycle:** session-local mutable queue/cache; nothing referencing mutable cache escapes finish

**forbidden work:** language-specific lookup/binding rules or a second fallback evaluator

**acceptance meaning:** repeat requests wait; quiescent cycle and genuinely pending inputs distinguished

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**HasQuestion:** DepthMechanism

**Uses:** Limits, WorkCounters, QueryProtocol

**Requires:** DepthAndRecovery, HonestOutcomes, BoundedWork

### Limits

*SourceFile · [Gyld source](../units/Limits.gyld.py)*

Apply validated depth/resource policy and safe execution boundaries.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/query/limits.rs

**interface purpose:** Apply validated depth/resource policy and safe execution boundaries.

**conceptual inputs:** user limits, semantic depth transitions and platform execution capability

**conceptual outputs:** budget diagnostics or safe execution permit

**owns:** per-session counters and scoped worker resources

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** silently reducing required depth, unchecked recursion or panics escaping FFI

**acceptance meaning:** all recursion paths, sibling recovery and worker-spawn failure controls

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Diagnostics

**OwnsRules:** RuleH4

**HasQuestion:** DepthMechanism

**InProposal:** DraftArchitectureOne

**Requires:** DepthAndRecovery

### QueryProtocol

*SourceFile · [Gyld source](../units/QueryProtocol.gyld.py)*

Define semantic request identity and the dependency-request interface used by rule services.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/query/protocol.rs

**interface purpose:** Define semantic request identity and the dependency-request interface used by rule services.

**conceptual inputs:** typed query kind, meaning-changing inputs and request-site context

**conceptual outputs:** canonical producer key plus separate occurrence/diagnostic context

**owns:** protocol contract, not query execution state

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** keying by incidental caller or returning caller-specific receipts as shared meaning

**acceptance meaning:** same meaningful request joins one producer; changed bindings stay distinct

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** HonestOutcomes, UseProvenance, SingleAuthority

**HasQuestion:** PackagingAndErrors, UseAndBindingInterface

**InProposal:** DraftArchitectureOne

**Uses:** Outcomes, UseRecords, WorkCounters, References

### WorkCounters

*SourceFile · [Gyld source](../units/WorkCounters.gyld.py)*

Measure actual semantic and publication work by named dimension.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/query/work.rs

**interface purpose:** Measure actual semantic and publication work by named dimension.

**conceptual inputs:** explicit operation increments from every relevant stage

**conceptual outputs:** per-stage and total work observations

**owns:** test/diagnostic accounting; not semantic selection state

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** using wall clock alone or omitting serializer/view/import work

**acceptance meaning:** 4x size growth by dimension and complete pipeline including shared structures

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Requires:** AcceptanceBeforeCompletion, BoundedWork

### Reports

*SourceFile · [Gyld source](../units/Reports.gyld.py)*

Format typed outcomes and derived reports without defining semantics.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/report.rs

**interface purpose:** Format typed outcomes and derived reports without defining semantics.

**conceptual inputs:** snapshot diagnostics, obligations, selection, usage and naming facts

**conceptual outputs:** public report records with passed and complete kept separate

**owns:** report-owned serialization; semantic product independent of report JSON

**lifecycle:** borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product

**forbidden work:** string-based semantic classification or report JSON as authoritative checker data

**acceptance meaning:** stable diagnostic order, exact numbers, honest unsupported/pending flags

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** NamingReport, UsageReport, Snapshot, Diagnostics

**HasQuestion:** PackagingAndErrors

**Requires:** ExactValues, ConsumerContract, HonestOutcomes

### NamingReport

*SourceFile · [Gyld source](../units/NamingReport.gyld.py)*

Project authored naming/configuration observations and selected inventory into reports.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/report/naming.rs

**interface purpose:** Project authored naming/configuration observations and selected inventory into reports.

**conceptual inputs:** snapshot checked configuration and selected component inventory

**conceptual outputs:** deterministic logical naming inputs and proposals where required

**owns:** derived observations; no storage/backend side effects

**lifecycle:** borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product

**forbidden work:** invented physical schemas, codecs or rewriting input files

**acceptance meaning:** required naming behavior, symbolic pending and explicit limits retained

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**InProposal:** DraftArchitectureOne

**Requires:** ConsumerContract, DeterministicIdentity

**Uses:** ReadViews, Snapshot

### UsageReport

*SourceFile · [Gyld source](../units/UsageReport.gyld.py)*

Aggregate checked use/read/relationship facts into coverage reports.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/report/usage.rs

**interface purpose:** Aggregate checked use/read/relationship facts into coverage reports.

**conceptual inputs:** snapshot use/fact graph and selected roots

**conceptual outputs:** deterministic usage groups and dependency report observations

**owns:** derived report values; shares semantic facts

**lifecycle:** borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product

**forbidden work:** a report-side semantic walker resolving names again

**acceptance meaning:** coverage reflects actual checked reads and selected roots, not every known component

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** ReadViews, Snapshot

**HasQuestion:** DemandProfiles

**Requires:** ConsumerContract, DeterministicIdentity, BoundedWork

### CausalAdmission

*SourceFile · [Gyld source](../units/CausalAdmission.gyld.py)*

Apply one hard-versus-soft procedure for formed arguments, family admission and candidate/probe boundaries.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/admission.rs

**interface purpose:** Apply one hard-versus-soft procedure for formed arguments, family admission and candidate/probe boundaries.

**conceptual inputs:** decisive property evidence, boundary role, substituted-input ownership and all contradiction facts

**conceptual outputs:** hard failure, admissible rejection or pending with structured proof

**owns:** caller-relative proof projection; shared producer results never include caller permission

**forbidden work:** union all causes, retain one zip witness, soften from unused arguments or retry a selected inner family

**acceptance meaning:** independent fixed contradictions, alias transparency, non-alias body barriers, cold/warm query orders

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Kind, nominal constraint and family checks consume existing formed identities. Only a genuine dependency on the current input permits rejection. Unsupported checks stay explicit; selected body barriers and transparent aliases keep their declared roles.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** project shared proofs with caller-local permission; never rewrite cached producer evidence

**Uses:** Evidence, Outcomes, QueryProtocol, Types

**HasQuestion:** UseAndBindingInterface

**InProposal:** DraftArchitectureOne

**OwnsRules:** RuleCausalLedger, RuleH1, RuleD8

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

### Binding

*SourceFile · [Gyld source](../units/Binding.gyld.py)*

Associate supplied/defaulted/deduced arguments with actual formal identities.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/binding.rs

**interface purpose:** Bind fixed positional arguments/defaults and one trailing pack; request formation, family satisfaction and causal admission from their sole owners.

**conceptual inputs:** family/formals, argument terms and occurrence associations

**conceptual outputs:** canonical environment/application inputs plus separate binding-use receipt

**owns:** interned bindings; source-use record refers to actual supplied/default operation

**lifecycle:** query-local formation/receipt state; immutable canonical bindings and per-use receipts recorded separately

**forbidden work:** universal formal/actual zipping or copying an outer environment per use

**acceptance meaning:** positional/defaulted/forwarded packs, equal values in distinct slots, unresolved packs

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** One binding per primary formal including one PackData entry. Scalar auto-application and consuming already formed pack elements remain distinct H1 operations.

**status:** draft file boundary; no implementation or passing test claimed

**OwnsRules:** RuleD2, RuleD7

**HasQuestion:** UseAndBindingInterface

**Requires:** LanguageContract, UseProvenance, BoundedWork

**InProposal:** DraftArchitectureOne

**Uses:** Evidence, UseRecords, QueryProtocol, Types

### Composition

*SourceFile · [Gyld source](../units/Composition.gyld.py)*

Form component instances, bound bases, shared providers and namespace views.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/composition.rs

**interface purpose:** Form component instances, bound bases, shared providers and namespace views.

**conceptual inputs:** selected application, instance parent and composition clauses

**conceptual outputs:** actual instance/provider edges, contextual member facts and namespace status

**owns:** instance arena; declaration owner/provider/role remain separate

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** copying member declarations into every instance or guessing owners from paths

**acceptance meaning:** same-provider diamond, distinct providers, named bases, protected/private pending edges

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** HonestOutcomes, LanguageContract, OwnerSeparation

**HasQuestion:** NamespaceObservation

**InProposal:** DraftArchitectureOne

**Uses:** Namespaces, References, QueryProtocol, DeclarationData

### Constants

*SourceFile · [Gyld source](../units/Constants.gyld.py)*

Evaluate admitted compile-time expressions under declared semantic context.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/constants.rs

**interface purpose:** Evaluate admitted compile-time expressions under declared semantic context.

**conceptual inputs:** checked constant operations, arguments and budget

**conceptual outputs:** exact constant or dependent/failure/unsupported outcome

**owns:** value handles and shared evidence; controlled speculative effects

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** evaluating runtime queries or fallback computation in serialization

**acceptance meaning:** constant cycles, exact arithmetic, supported pack operations and safe depth limits

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** Request the same Indexing service in every constant context; no pack-only indexing fork. Exact value operations are not runtime evaluation.

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** ExactValues, DepthAndRecovery, LanguageContract

**Uses:** Evidence, Values, QueryProtocol

**InProposal:** DraftArchitectureOne

### PackExpansion

*SourceFile · [Gyld source](../units/PackExpansion.gyld.py)*

Form/classify pack actuals and perform forwarding, elementwise substitution, zip and concatenation.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/expansion.rs

**interface purpose:** Form/classify pack actuals and perform forwarding, elementwise substitution, zip and concatenation.

**conceptual inputs:** receiver category, argument-purpose syntax and already formed pack/use handles

**conceptual outputs:** ordered actual sequence or dependent/failure outcome with all decisive length proofs

**owns:** expansion request state; canonical elements reused with per-use receipts

**forbidden work:** reparse names; execute runtime expressions; auto-apply captured families; wait when known lengths already contradict

**acceptance meaning:** D3 zip mismatch with unknown sibling; no inner/outer double expansion; every H5 entry kind

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Receiver dispatch determines application versus indexing. Capture classifies once; consuming a pack element never re-forms it. Several expansions concatenate; nested sequence matching is not elementwise expansion.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**Uses:** Evidence, UseRecords, QueryProtocol, PackData

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**HasQuestion:** UseAndBindingInterface

**InProposal:** DraftArchitectureOne

**OwnsRules:** RuleD3, RuleH3

### FamilySignatures

*SourceFile · [Gyld source](../units/FamilySignatures.gyld.py)*

Check family satisfies signature, complete formal-family applications and order family patterns.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/families.rs

**interface purpose:** Check family satisfies signature, complete formal-family applications and order family patterns.

**conceptual inputs:** supplied family/signature, formal signature, positional arguments and actual dependency facts

**conceptual outputs:** satisfaction witness or precise failed/dependent rule; formal-default completed arguments

**owns:** signature proof cache keyed by canonical signatures; occurrence completion receipt separate

**forbidden work:** supplied-family defaults replacing formal defaults; unconstrained logical-equivalence invention or runtime probing

**acceptance meaning:** H2 length/default/kind/constraint table, reversed nested signatures, family-pattern order and equivalent-signature ties

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Satisfaction checks accepted argument-list inclusion: length domains, kinds, conservative constraint identity and reversed nested-family relation. Completion uses formal signature defaults before applying supplied family; pending shape delays only genuinely undecidable checks.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**OwnsRules:** RuleH2

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**Uses:** Evidence, PatternRelations, QueryProtocol, PackData

**HasQuestion:** UseAndBindingInterface

**InProposal:** DraftArchitectureOne

### Indexing

*SourceFile · [Gyld source](../units/Indexing.gyld.py)*

Dispatch bracket/index operations by receiver kind and preserve pack versus constant-list rules.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/indexing.rs

**interface purpose:** Dispatch bracket/index operations by receiver kind and preserve pack versus constant-list rules.

**conceptual inputs:** formed receiver and index under argument/constant context

**conceptual outputs:** selected existing element/use handle or exact dependent/typed error

**owns:** query result and evidence; sequence/value storage remains canonical

**forbidden work:** one pack-only constant evaluator, negative indexing shortcuts or runtime execution during argument classification

**acceptance meaning:** D5 pack and H6 list boundaries, empty bracket error, pending receiver and language-wide constant contexts

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Families route to application; packs use pack-index semantics; constant lists use constant indexing; runtime indexable values remain runtime. Noninteger/out-of-range/empty errors retain their distinct codes and positions.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**Requires:** ExactValues, HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**InProposal:** DraftArchitectureOne

**Uses:** Values, UseRecords, QueryProtocol, PackData

**OwnsRules:** RuleH6, RuleD5

### Lookup

*SourceFile · [Gyld source](../units/Lookup.gyld.py)*

Resolve lexical/member names and access in the correct meaningful context.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/lookup.rs

**interface purpose:** Resolve lexical/member names and access in the correct meaningful context.

**conceptual inputs:** query request, definitions, bound namespace and access scope

**conceptual outputs:** typed found/absent/inaccessible/ambiguous/pending outcome

**owns:** lookup facts; callers retain occurrence context

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** visibility bypass by cached success or publisher-side name resolution

**acceptance meaning:** inside/outside private access in both query orders and warm repeats

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** NamespaceObservation

**Requires:** HonestOutcomes, LanguageContract, OwnerSeparation

**Uses:** Namespaces, References, QueryProtocol, DeclarationData

**InProposal:** DraftArchitectureOne

### PatternRelations

*SourceFile · [Gyld source](../units/PatternRelations.gyld.py)*

Match normalized scalar/sequence patterns, deduce captures and compute subsumption relations.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/patterns.rs

**interface purpose:** Match normalized scalar/sequence patterns, deduce captures and compute subsumption relations.

**conceptual inputs:** candidate pattern, actual sequence, kind domains and deferred value-expression obligations

**conceptual outputs:** capture bindings or mismatch/pending proof; pairwise subsumption result

**owns:** candidate-local capture map with rollback; interned patterns and shared sequence views

**forbidden work:** split guessing, declaration-order ranking, guard-strength ranking or capture leakage between candidates

**acceptance meaning:** D4 fixed/tail relation cases, repeated captures, independent tails in nested sequences and mutual ties

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Matching: exact fixed length without a tail; minimum prefix length with a tail. Subsumption follows fixed-prefix/tail inclusion per sequence. Value-expression positions replay after deduction. Duplicate registration and selection equivalence remain separate.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** temporary captures rolled back on failure; successful handles refer to interned sequence terms

**OwnsRules:** RuleD4

**HasQuestion:** UseAndBindingInterface

**Uses:** Evidence, QueryProtocol, PackData, Types

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

### Selection

*SourceFile · [Gyld source](../units/Selection.gyld.py)*

Select eligible specializations with dependent guards and causal rejection rules.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/semantic/selection.rs

**interface purpose:** Coordinate candidate eligibility and select the unique undominated specialization using PatternRelations, FamilySignatures and CausalAdmission outcomes.

**conceptual inputs:** canonical applications, candidates and requested dependent proofs

**conceptual outputs:** selected definition, honest pending or structured failure

**owns:** candidate-local controlled effects and shared proof recipes

**lifecycle:** request-local working state over frozen declarations; records typed results by stable handle; no mutable reference escapes request completion

**forbidden work:** unknown guard exposing a primary body or treating all dependent errors as rejection

**acceptance meaning:** closed/dependent controls, ambiguity, duplicate patterns and zip contradiction ownership

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** No local matcher, subsumption algorithm or alternate hard/soft rule; unknown selection-changing guards keep the application pending.

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

**Uses:** Evidence, Outcomes, QueryProtocol

**HasQuestion:** UseAndBindingInterface

**InProposal:** DraftArchitectureOne

### Snapshot

*SourceFile · [Gyld source](../units/Snapshot.gyld.py)*

Validate and seal the demanded semantic product for shared read-only consumption.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/snapshot.rs

**interface purpose:** Validate and seal the demanded semantic product for shared read-only consumption.

**conceptual inputs:** completed checked store, roots, observations, obligations and source owner

**conceptual outputs:** immutable owned snapshot with stable internal handles

**owns:** snapshot owns/transitively shares frozen arenas; no external mutation capability

**lifecycle:** owns moved frozen arenas and shared immutable source/declaration owners; no live Session retained

**forbidden work:** resolving missing facts during freeze or copying canonical payloads into another semantic graph

**acceptance meaning:** live structure validation before exposure; repeat reads do not change identity/completion

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** Integrity, ProgramBuilder, Outcomes, Diagnostics

**Requires:** FrozenSharing, HonestOutcomes, SingleAuthority

**HasQuestion:** DemandProfiles, StorageAndBorrowing

### Decode

*SourceFile · [Gyld source](../units/Decode.gyld.py)*

Build the same immutable read model from validated portable records.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/transport/decode.rs

**interface purpose:** Build the same immutable read model from validated portable records.

**conceptual inputs:** one-format bytes/records with validated linking plan

**conceptual outputs:** owned snapshot supporting identical public views

**owns:** import-owned frozen arenas, linked once by IDs

**lifecycle:** construct private linked candidate, run shared Integrity, seal before returning any handle

**forbidden work:** a parallel view hierarchy or permissive fallback for old formats

**acceptance meaning:** live/imported identities, contexts, origins and completion outcomes agree

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** WireAndIdentity, StorageAndBorrowing

**Uses:** WireRecords, WireValidate, Snapshot

**Requires:** FrozenSharing, WireIntegrity, SingleAuthority

**InProposal:** DraftArchitectureOne

### Encode

*SourceFile · [Gyld source](../units/Encode.gyld.py)*

Project a frozen product into the one current portable format.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/transport/encode.rs

**interface purpose:** Project a frozen product into the one current portable format.

**conceptual inputs:** snapshot plus deterministic portable identity map

**conceptual outputs:** wire records/JSON with shared references and explicit pending data

**owns:** export-local buffers; no cloned semantic declarations

**lifecycle:** borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product

**forbidden work:** binding, selection, source reread or completing missing semantic facts

**acceptance meaning:** frozen source-to-consumer assertions and serialization growth include repeated uses

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** WireAndIdentity

**InProposal:** DraftArchitectureOne

**Requires:** ExactValues, WireIntegrity, SingleAuthority, BoundedWork

**Uses:** WireRecords, Snapshot, PortableIdentity

### WireRecords

*SourceFile · [Gyld source](../units/WireRecords.gyld.py)*

Provide generated Rust wire records and codec hooks.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/transport/generated.rs

**interface purpose:** Provide generated Rust wire records and codec hooks.

**conceptual inputs:** released Taut compiler plus selected schema

**conceptual outputs:** versioned wire data types and structural codec support

**owns:** generated transport storage only

**lifecycle:** build-time/generated immutable data definitions; no semantic-session ownership

**forbidden work:** handwritten semantic rules in generated output

**acceptance meaning:** generation reproducible; no source-checkout requirement or hand-edited output

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**dependency policy:** generated Rust only; released Taut tooling is a build dependency, not a runtime Python semantic dependency

**Requires:** ExactValues, WireIntegrity

**HasQuestion:** WireAndIdentity

**Uses:** WireSchema

**InProposal:** DraftArchitectureOne

### PortableIdentity

*SourceFile · [Gyld source](../units/PortableIdentity.gyld.py)*

Assign deterministic portable IDs/order to canonical and use identities.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/transport/identity.rs

**interface purpose:** Assign deterministic portable IDs/order to canonical and use identities.

**conceptual inputs:** frozen snapshot and language-defined identity ingredients

**conceptual outputs:** collision-checked portable identifiers and stable record order

**owns:** one export-local mapping; canonical/use identity domains separate

**lifecycle:** borrows frozen snapshot; owns derived index/output buffers; cannot mutate semantic product

**forbidden work:** hashing entire growing paths repeatedly, allocation IDs or source coordinates as semantic identity

**acceptance meaning:** reversed traversal, unrelated declarations and shifted lines preserve semantic identity

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Requires:** UseProvenance, DeterministicIdentity, BoundedWork

**Uses:** WorkCounters, Snapshot

**HasQuestion:** WireAndIdentity

### WireValidate

*SourceFile · [Gyld source](../units/WireValidate.gyld.py)*

Validate all records and reference relationships before exposure.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/transport/validate.rs

**interface purpose:** Validate wire version, scalar/discriminator shape, categories and ID references; linked semantic invariants use shared Integrity at sealing.

**conceptual inputs:** decoded wire records and declared coverage/completion metadata

**conceptual outputs:** validated linking plan or precise format errors

**owns:** temporary validation indexes; no semantic Session

**lifecycle:** untrusted wire indexes first; no semantic model mutation or evaluation

**forbidden work:** rerunning language semantics or accepting unused corrupt records

**acceptance meaning:** mismatched binding/use/owner links, cycles, missing known rows and wrong versions rejected

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** WireIntegrity, OwnerSeparation, BoundedWork

**Uses:** WireRecords, WorkCounters, Diagnostics

**InProposal:** DraftArchitectureOne

**HasQuestion:** WireAndIdentity, NamespaceObservation

### ReadViews

*SourceFile · [Gyld source](../units/ReadViews.gyld.py)*

Expose read-only declaration, type, expression, field and lookup observations.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** src/views.rs

**interface purpose:** Expose read-only declaration, type, expression, field and lookup observations.

**conceptual inputs:** snapshot handle and canonical/context/use handles

**conceptual outputs:** public views and explicit unavailable outcomes

**owns:** borrowed/shared snapshot references; optional caches change indexes only

**lifecycle:** borrows/retains frozen snapshot owner; cannot access builders or invoke semantics

**forbidden work:** semantic evaluation on getters or per-use copies of declarations

**acceptance meaning:** shared identities with distinct origins; API reads cannot mutate semantic state

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Uses:** UseRecords, WorkCounters, References, Snapshot

**Requires:** ConsumerContract, FrozenSharing, OwnerSeparation

**HasQuestion:** PackagingAndErrors

### BindingContractTests

*AcceptanceCase · [Gyld source](../units/BindingContractTests.gyld.py)*

Execute contract assertions: all applicable variadic/default/forwarding/formal association controls

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/binding.rs

**interface purpose:** Execute contract assertions: all applicable variadic/default/forwarding/formal association controls

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** all applicable variadic/default/forwarding/formal association controls

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Assesses:** ScheduledMeaning, BindingAndUses

**Uses:** Binding, UseRecords, Selection

**HasQuestion:** LanguageCoverage

**TestsRules:** RuleD6, RuleD1, RuleD2, RuleD7

**Requires:** LanguageContract, UseProvenance

**InProposal:** DraftArchitectureOne

### CausalContractTests

*AcceptanceCase · [Gyld source](../units/CausalContractTests.gyld.py)*

Execute contract assertions: zip contradiction ownership truth tables, sibling recovery, cold/warm orders

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/causality.rs

**interface purpose:** Execute contract assertions: zip contradiction ownership truth tables, sibling recovery, cold/warm orders

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** zip contradiction ownership truth tables, sibling recovery, cold/warm orders

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**TestsRules:** RuleCausalLedger, RuleD8

**Assesses:** ScheduledMeaning, CausalFailure

**Uses:** Evidence, QueryEngine, Selection

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, LanguageContract

### CompatibilityTests

*AcceptanceCase · [Gyld source](../units/CompatibilityTests.gyld.py)*

Pin required language outcomes, public reports and exact diagnostics without a Python evaluator oracle.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/compatibility.rs

**interface purpose:** Pin required language outcomes, public reports and exact diagnostics without a Python evaluator oracle.

**conceptual inputs:** versioned synthetic programs and independently adjudicated expected observations

**conceptual outputs:** stable required outcomes, exception ledger and diagnostic code/position/order assertions

**owns:** expected contract corpus, not generated current-result truth

**forbidden work:** running or maintaining the Python probe evaluator as reference baseline

**acceptance meaning:** existing admitted language plus owner-approved corrections, including actual required Python access

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** R3 semantic preservation remains; its old Python-comparison method is superseded by owner clarification. Changed expectations require rule/owner evidence, never automatic baseline refresh.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**HasQuestion:** LanguageCoverage

**Uses:** Reports, PythonBinding, PublicApi, Diagnostics

**Assesses:** PublicReports

**InProposal:** DraftArchitectureOne

**Requires:** ConsumerContract, LanguageContract, RustOnlyEvaluation, AcceptanceBeforeCompletion

**TestsRules:** RuleDiagnostics

### DemandContractTests

*AcceptanceCase · [Gyld source](../units/DemandContractTests.gyld.py)*

Execute contract assertions: generic check versus selected analysis/publish; successful, failed and pending roots

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/demand.rs

**interface purpose:** Execute contract assertions: generic check versus selected analysis/publish; successful, failed and pending roots

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** generic check versus selected analysis/publish; successful, failed and pending roots

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**Uses:** Driver, Reports, Snapshot

**Requires:** HonestOutcomes, SingleAuthority

**InProposal:** DraftArchitectureOne

**Assesses:** PublicReports, DemandedProduct

### ExpressionContractTests

*AcceptanceCase · [Gyld source](../units/ExpressionContractTests.gyld.py)*

Execute contract assertions: types, methods, helpers, raw/exact literals and no-value observations

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/expressions.rs

**interface purpose:** Execute contract assertions: types, methods, helpers, raw/exact literals and no-value observations

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** types, methods, helpers, raw/exact literals and no-value observations

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** ExactValues, LanguageContract, SingleAuthority

**HasQuestion:** LanguageCoverage

**InProposal:** DraftArchitectureOne

**Uses:** TypeChecker, Constants, ExpressionChecker

**Assesses:** CheckedRuntime, CausalFailure

### FreezeContractTests

*AcceptanceCase · [Gyld source](../units/FreezeContractTests.gyld.py)*

Execute contract assertions: construction mutation permitted, published mutation unavailable, shared owner lifetime

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/freeze.rs

**interface purpose:** Execute contract assertions: construction mutation permitted, published mutation unavailable, shared owner lifetime

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** construction mutation permitted, published mutation unavailable, shared owner lifetime

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** ProgramBuilder, ReadViews, Snapshot

**Requires:** FrozenSharing

**HasQuestion:** LanguageCoverage

**Assesses:** PythonAccess, FreezeAndShare

**InProposal:** DraftArchitectureOne

### GoldenContractTests

*AcceptanceCase · [Gyld source](../units/GoldenContractTests.gyld.py)*

Compare production graph JSON against the 22 required frozen graph fixtures and independent assertions.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/graph_goldens.rs

**interface purpose:** Compare production graph JSON against the 22 required frozen graph fixtures and independent assertions.

**conceptual inputs:** synthetic fixture sources plus versioned expected JSON and identity/error assertions

**conceptual outputs:** deterministic semantic regression results before and after import

**owns:** fixture corpus and expected current-format files

**forbidden work:** parallel legacy format or regeneration as correctness proof

**acceptance meaning:** all 22 source cases retain root outcomes, alias/value sharing, exact integers, stable logical names/order and failure sources

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Expected bytes are generated only after independent semantic assertions are established; no Python evaluator is used to establish truth.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**HasQuestion:** LanguageCoverage, WireAndIdentity

**InProposal:** DraftArchitectureOne

**Uses:** Decode, Encode, ReadViews, PublicApi

**Requires:** WireIntegrity, DeterministicIdentity, AcceptanceBeforeCompletion

**Assesses:** ValidatedImport, PortableProjection

### GrowthContractTests

*AcceptanceCase · [Gyld source](../units/GrowthContractTests.gyld.py)*

Execute contract assertions: R2 dimensions measured per stage and end to end; shared semantic payload versus many uses

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/growth.rs

**interface purpose:** Execute contract assertions: R2 dimensions measured per stage and end to end; shared semantic payload versus many uses

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** R2 dimensions measured per stage and end to end; shared semantic payload versus many uses

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**TestsRules:** RuleH4

**InProposal:** DraftArchitectureOne

**Assesses:** PublicReports, ScheduledMeaning, ValidatedImport, FreezeAndShare, PortableProjection, BindingAndUses, EndToEndWork

**Uses:** Decode, Encode, Reports, QueryEngine, WorkCounters

**Requires:** DepthAndRecovery, BoundedWork

**HasQuestion:** LanguageCoverage

### IdentityContractTests

*AcceptanceCase · [Gyld source](../units/IdentityContractTests.gyld.py)*

Execute contract assertions: nominal/contextual equality, traversal/order/location invariance

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/identity.rs

**interface purpose:** Execute contract assertions: nominal/contextual equality, traversal/order/location invariance

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** nominal/contextual equality, traversal/order/location invariance

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Requires:** DeterministicIdentity, OwnerSeparation

**InProposal:** DraftArchitectureOne

**Assesses:** DefinitionInventory, FreezeAndShare, PortableProjection

**HasQuestion:** LanguageCoverage

**Uses:** ReadViews, References, Identities, PortableIdentity

### IndexContractTests

*AcceptanceCase · [Gyld source](../units/IndexContractTests.gyld.py)*

Assert pack indexing, constant-list indexing and receiver classification.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/indexing.rs

**interface purpose:** Assert pack indexing, constant-list indexing and receiver classification.

**conceptual inputs:** boundary/empty/pending receiver cases in every admitted expression purpose

**conceptual outputs:** independent expected values, references and diagnostic locations

**owns:** isolated fixtures

**forbidden work:** testing list indexing only inside packs

**acceptance meaning:** D1/D5/H3/H6 across value arguments, guards, concepts and expansions

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Explicit E_PACK_INDEX versus E_INDEX_TYPE/E_INDEX_EMPTY/E_CONSTANT_INVALID_VALUE controls; no Python evaluator oracle.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**HasQuestion:** LanguageCoverage

**Requires:** ExactValues, HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**Assesses:** SequenceProduction, IndexResult

**InProposal:** DraftArchitectureOne

**Uses:** Constants, Indexing, PackExpansion

**TestsRules:** RuleH6, RuleH3, RuleD5

### InputContractTests

*AcceptanceCase · [Gyld source](../units/InputContractTests.gyld.py)*

Execute contract assertions: parsed/supplied syntax, import path and duplicate-file controls

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/input.rs

**interface purpose:** Execute contract assertions: parsed/supplied syntax, import path and duplicate-file controls

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** parsed/supplied syntax, import path and duplicate-file controls

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Requires:** DepthAndRecovery, InputOnce

**Assesses:** DefinitionInventory, AdmittedInput

**HasQuestion:** LanguageCoverage

**Uses:** Syntax, Imports, Sources

### NamespaceContractTests

*AcceptanceCase · [Gyld source](../units/NamespaceContractTests.gyld.py)*

Execute contract assertions: private/protected/public access, providers, Surface and pending names

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/namespaces.rs

**interface purpose:** Execute contract assertions: private/protected/public access, providers, Surface and pending names

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** private/protected/public access, providers, Surface and pending names

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, OwnerSeparation

**Uses:** Lookup, WireValidate, Composition

**HasQuestion:** LanguageCoverage

**Assesses:** DefinitionInventory, ResolvedNamespace

### ResourceContractTests

*AcceptanceCase · [Gyld source](../units/ResourceContractTests.gyld.py)*

Execute contract assertions: implicit keys, role/carrier, relationships, joins, structural rows and target attachments

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/resources.rs

**interface purpose:** Execute contract assertions: implicit keys, role/carrier, relationships, joins, structural rows and target attachments

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** implicit keys, role/carrier, relationships, joins, structural rows and target attachments

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**HasQuestion:** LanguageCoverage

**Requires:** LanguageContract, OwnerSeparation

**Assesses:** ResourceMeaning, ResolvedNamespace

**Uses:** CheckQueries, CheckResources

**InProposal:** DraftArchitectureOne

### SchemaContractTests

*AcceptanceCase · [Gyld source](../units/SchemaContractTests.gyld.py)*

Execute contract assertions: representative synthetic schema and hard boundary counterexamples through actual Rust entry

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/schema.rs

**interface purpose:** Execute contract assertions: representative synthetic schema and hard boundary counterexamples through actual Rust entry

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** representative synthetic schema and hard boundary counterexamples through actual Rust entry

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**InProposal:** DraftArchitectureOne

**Assesses:** ResourceMeaning, DemandedProduct, ValidatedImport, FreezeAndShare, PortableProjection, AdmittedInput

**Requires:** ConsumerContract, AcceptanceBeforeCompletion

**HasQuestion:** LanguageCoverage

**Uses:** Decode, Encode, ReadViews, Reports, PublicApi

### TransportContractTests

*AcceptanceCase · [Gyld source](../units/TransportContractTests.gyld.py)*

Execute contract assertions: real production encoding and malformed unused records, ownership/use mismatches

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/transport.rs

**interface purpose:** Execute contract assertions: real production encoding and malformed unused records, ownership/use mismatches

**conceptual inputs:** synthetic source/supplied syntax plus required boundary scenarios

**conceptual outputs:** independent assertions and attributed pass/fail evidence

**owns:** isolated test fixtures and measured work observations

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**forbidden work:** regeneration as semantic acceptance, private examples or passing claims without execution

**acceptance meaning:** real production encoding and malformed unused records, ownership/use mismatches

**complexity contract:** indexed/output-proportional work; R1/R2 where linked; explicit bounds for exceptions

**interface detail:** purpose and conceptual data flow only; exact signatures and layouts remain open

**status:** draft file boundary; no implementation or passing test claimed

**Uses:** Decode, Encode, WireValidate

**Requires:** WireIntegrity, UseProvenance

**InProposal:** DraftArchitectureOne

**Assesses:** ValidatedImport, PortableProjection

**HasQuestion:** LanguageCoverage

### VariadicRelationTests

*AcceptanceCase · [Gyld source](../units/VariadicRelationTests.gyld.py)*

Assert requirement-derived expansion, deduction, ordering and family-signature cases.

**shared handle invariant:** typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena

**shared copy invariant:** small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller

**proposed path:** tests/contracts/variadic_relations.rs

**interface purpose:** Assert requirement-derived expansion, deduction, ordering and family-signature cases.

**conceptual inputs:** synthetic D/H programs and independent expected results

**conceptual outputs:** positioned diagnostics, identities, captures and work assertions

**owns:** isolated test cases; no Python reference execution

**forbidden work:** marking a route unsupported as a skip or comparing to Python evaluator

**acceptance meaning:** all named D4/H2 tables plus H1 consumption and H5 cross-kind/site matrix

**complexity contract:** indexed and output-sensitive, including shared suffix/proof storage; no growing-history scans

**interface detail:** Expected cases are independently derived from captured rules and owner exceptions; retain two-sided positive/negative controls.

**status:** draft; no implementation, accepted signature or executed result

**lifecycle:** test-owned input/expected fixtures; consumes immutable observations and records evidence, not program state

**HasQuestion:** LanguageCoverage

**Uses:** PatternRelations, CausalAdmission, FamilySignatures, PackExpansion, PackData

**Assesses:** SequenceProduction, PatternEvidence, FamilyCompletion

**InProposal:** DraftArchitectureOne

**Requires:** HonestOutcomes, LanguageContract, UseProvenance, BoundedWork

**TestsRules:** RuleH1, RuleD4, RuleD3, RuleH5, RuleH2

## Boundary contracts

### AdmittedInput

*BoundaryContract · [Gyld source](../boundaries/AdmittedInput.gyld.py)*

one positioned immutable syntax document per file; logical source identity retained

**preconditions:** entry/supplied syntax and options are valid

**postconditions:** one positioned immutable syntax document per file; logical source identity retained

**prohibited:** reparse supplied CST or use working-directory-relative imports

**outcome contract:** admission error or immutable document; no semantic pending result

**ownership contract:** loader owns buffers until source/syntax admission; consumers receive stable source handles

**growth contract:** one parse per loaded file; supplied syntax validation once

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Syntax, Imports, Sources

**Requires:** DepthAndRecovery, InputOnce

**Consumer:** Collect

**InProposal:** DraftArchitectureOne

### BindingAndUses

*BoundaryContract · [Gyld source](../boundaries/BindingAndUses.gyld.py)*

shared canonical arguments plus exact per-use receipt/child associations

**preconditions:** formal identities and source occurrence are known; defaults actually bound

**postconditions:** shared canonical arguments plus exact per-use receipt/child associations

**prohibited:** zip arbitrary formals with equal-valued actuals or share one caller origin as meaning

**outcome contract:** bound canonical environment plus use receipt, dependent shape, or precise argument failure

**ownership contract:** binding temporaries private; stable semantic arguments shared, occurrence receipts distinct

**growth contract:** consume shared sequences by view; no tail/environment copy per element

**status:** draft contract; no execution, conformance or approval asserted

**InProposal:** DraftArchitectureOne

**Consumer:** Encode, ReadViews, Composition, Selection, ExpressionData

**Requires:** LanguageContract, UseProvenance, BoundedWork

**Producer:** Binding, UseRecords

### CausalFailure

*BoundaryContract · [Gyld source](../boundaries/CausalFailure.gyld.py)*

hard failure versus admissible candidate rejection remains correct for each caller

**preconditions:** caller-independent contradiction facts retained before projection

**postconditions:** hard failure versus admissible candidate rejection remains correct for each caller

**prohibited:** one witness pair replacing multiple independent zip contradictions

**outcome contract:** hard failure, permitted rejection or genuinely pending proof

**ownership contract:** immutable proof recipes shared; caller permission applied locally

**growth contract:** all participating zip shapes retained compactly; no expanded cause chain per caller

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Evidence, Selection

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

**Consumer:** Driver, QueryEngine, Diagnostics

**InProposal:** DraftArchitectureOne

### CheckedRuntime

*BoundaryContract · [Gyld source](../boundaries/CheckedRuntime.gyld.py)*

actual references/callees/types/locals/read facts retained once with syntax links

**preconditions:** defining environment and expression-specific expected-type policy established

**postconditions:** actual references/callees/types/locals/read facts retained once with syntax links

**prohibited:** rebind helper references under caller or reconstruct from report JSON

**outcome contract:** typed expression fact, dependent obligation or positioned failure

**ownership contract:** checker request owns local binder state; retained nodes reference immutable syntax/types

**growth contract:** one checked meaning per defining context; no caller-side helper recheck

**status:** draft contract; no execution, conformance or approval asserted

**Requires:** ExactValues, UseProvenance, SingleAuthority

**Consumer:** ProgramBuilder, ExpressionData, Snapshot

**Producer:** TypeChecker, CheckQueries, ExpressionChecker

**InProposal:** DraftArchitectureOne

### DefinitionInventory

*BoundaryContract · [Gyld source](../boundaries/DefinitionInventory.gyld.py)*

indexed lexical owner/formals/visibility inventory, not application clones

**preconditions:** collection/import diagnostics and scope identities are explicit

**postconditions:** indexed lexical owner/formals/visibility inventory, not application clones

**prohibited:** mutate published definitions or treat runtime instances as authored owners

**outcome contract:** frozen declaration inventory or positioned collection error

**ownership contract:** collector exclusively builds scopes; completed declaration store shared into semantic session

**growth contract:** indexed declaration/name insertion; no repeated full symbol rebuilding

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Collect, DeclarationData

**Consumer:** Lookup, DeclarationChecker, Binding

**Requires:** FrozenSharing, LanguageContract, OwnerSeparation

**InProposal:** DraftArchitectureOne

### DemandedProduct

*BoundaryContract · [Gyld source](../boundaries/DemandedProduct.gyld.py)*

per-root resolved/failed/pending results plus required closure; sibling failures isolated

**preconditions:** explicit root demands and completion policy selected

**postconditions:** per-root resolved/failed/pending results plus required closure; sibling failures isolated

**prohibited:** partial success described as complete or hidden eager generic expansion

**outcome contract:** per-root passed and complete separately; failed siblings do not hide healthy roots

**ownership contract:** driver owns session until terminal demand result; snapshot finish consumes mutable builder

**growth contract:** demand closure explicit and deduplicated; no consumer repeats semantic checking

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Driver

**InProposal:** DraftArchitectureOne

**Consumer:** Reports, Snapshot

**Requires:** HonestOutcomes, SingleAuthority, AcceptanceBeforeCompletion

### EndToEndWork

*BoundaryContract · [Gyld source](../boundaries/EndToEndWork.gyld.py)*

work accounted by stage and total, including publication/import/views

**preconditions:** fixed semantic inputs; output size and each scaling dimension explicit

**postconditions:** work accounted by stage and total, including publication/import/views

**prohibited:** scheduler-only passes presented as pipeline growth acceptance

**outcome contract:** attributed per-stage/total work counts, not a readiness flag

**ownership contract:** instrumentation observes actual operations without participating in semantic identity

**growth contract:** each R2 dimension and full pipeline measured; output size and documented exceptions explicit

**status:** draft contract; no execution, conformance or approval asserted

**InProposal:** DraftArchitectureOne

**Consumer:** Driver, PublicApi

**Producer:** Decode, Encode, Reports, QueryEngine, WorkCounters

**Requires:** AcceptanceBeforeCompletion, BoundedWork

### FamilyCompletion

*BoundaryContract · [Gyld source](../boundaries/FamilyCompletion.gyld.py)*

satisfaction proof, formal-default completed arguments or exact failing position/rule

**preconditions:** formal and supplied signature identities plus actual argument shape

**postconditions:** satisfaction proof, formal-default completed arguments or exact failing position/rule

**outcome contract:** satisfaction proof, formal-default completed arguments or exact failing position/rule

**ownership contract:** completion receipt belongs to occurrence; canonical signature proof shared

**growth contract:** index normalized signatures; no nested repeated scans or changed default owner

**prohibited:** independent alternate semantic algorithm in a consuming layer

**status:** draft boundary; exact Rust signatures open

**InProposal:** DraftArchitectureOne

**Consumer:** TypeChecker, Composition, Binding, Selection

**Producer:** FamilySignatures

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

### FreezeAndShare

*BoundaryContract · [Gyld source](../boundaries/FreezeAndShare.gyld.py)*

one immutable owned snapshot; shared handles preserve identity and use context

**preconditions:** demanded closure and live structural invariants checked

**postconditions:** one immutable owned snapshot; shared handles preserve identity and use context

**prohibited:** semantic mutation through caches or copying full declarations for callers

**outcome contract:** validated immutable snapshot or integrity diagnostics; pending facts may be sealed explicitly

**ownership contract:** finish moves arenas, drops builder/query mutation; shared source/declaration owners remain immutable

**growth contract:** one seal/integrity pass over stored nodes/edges including unused imported records

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Integrity, ProgramBuilder, Snapshot

**Consumer:** Encode, ReadViews, Reports

**Requires:** FrozenSharing, UseProvenance, DeterministicIdentity

**InProposal:** DraftArchitectureOne

### IndexResult

*BoundaryContract · [Gyld source](../boundaries/IndexResult.gyld.py)*

existing element identity/use, pending receiver or receiver-specific diagnostic

**preconditions:** actual receiver kind and index classified in its declared context

**postconditions:** existing element identity/use, pending receiver or receiver-specific diagnostic

**outcome contract:** existing element identity/use, pending receiver or receiver-specific diagnostic

**ownership contract:** index operation returns handle; canonical sequence/value storage never copied

**growth contract:** direct/indexed access; deferred requests share meaningful keys without source-use merging

**prohibited:** independent alternate semantic algorithm in a consuming layer

**status:** draft boundary; exact Rust signatures open

**Consumer:** Constants, ExpressionChecker, PackExpansion

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

**Producer:** Indexing

**InProposal:** DraftArchitectureOne

### PatternEvidence

*BoundaryContract · [Gyld source](../boundaries/PatternEvidence.gyld.py)*

deduced captures, mismatch/pending proof and subsumption relation

**preconditions:** normalized sequence patterns and formed actuals

**postconditions:** deduced captures, mismatch/pending proof and subsumption relation

**outcome contract:** deduced captures, mismatch/pending proof and subsumption relation

**ownership contract:** captures private until successful match; shared pattern/term IDs retained

**growth contract:** matching output-sensitive; ordering candidate-pair exception explicit and measured

**prohibited:** independent alternate semantic algorithm in a consuming layer

**status:** draft boundary; exact Rust signatures open

**Producer:** PatternRelations

**InProposal:** DraftArchitectureOne

**Consumer:** FamilySignatures, Selection

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

### PortableProjection

*BoundaryContract · [Gyld source](../boundaries/PortableProjection.gyld.py)*

deterministic one-format records, exact values, origins, owners and pending facts

**preconditions:** snapshot is sealed and schema version is supported

**postconditions:** deterministic one-format records, exact values, origins, owners and pending facts

**prohibited:** resolve/bind/evaluate during encoding or emit allocation-dependent IDs

**outcome contract:** one-format wire output or explicit encoding failure

**ownership contract:** encoder borrows snapshot and owns export indexes/buffers only

**growth contract:** one ID assignment/projection plus deterministic sorting; no re-resolution or clone proof

**status:** draft contract; no execution, conformance or approval asserted

**InProposal:** DraftArchitectureOne

**Producer:** Encode, WireRecords, Snapshot, PortableIdentity

**Requires:** ExactValues, WireIntegrity, DeterministicIdentity, BoundedWork

**Consumer:** Decode, WireValidate

### PublicReports

*BoundaryContract · [Gyld source](../boundaries/PublicReports.gyld.py)*

stable reports/diagnostics without changing meaning; unsupported remains explicit

**preconditions:** typed facts and exact completion state available

**postconditions:** stable reports/diagnostics without changing meaning; unsupported remains explicit

**prohibited:** classify semantic outcomes by message text or ignore unresolved obligations

**outcome contract:** required report fields, positioned codes/order, passed versus complete exact

**ownership contract:** adapters own report output only; no semantic Session available

**growth contract:** aggregate retained facts once; do not rescan full graph per report row

**status:** draft contract; no execution, conformance or approval asserted

**Requires:** ConsumerContract, HonestOutcomes, DeterministicIdentity

**InProposal:** DraftArchitectureOne

**Consumer:** Reports, PythonBinding

**Producer:** NamingReport, Outcomes, UsageReport, Snapshot, Diagnostics

### PythonAccess

*BoundaryContract · [Gyld source](../boundaries/PythonAccess.gyld.py)*

lifetime-safe shared snapshot wrappers and faithful reports/errors

**preconditions:** required Python binding built against supported native contract

**postconditions:** lifetime-safe shared snapshot wrappers and faithful reports/errors

**prohibited:** Python semantic fallback or whole-graph wrapper copies

**outcome contract:** Python public result/view or actionable input/native failure; no semantic fallback

**ownership contract:** required wrappers keep shared frozen Rust owner alive; no mutable arena pointers escape

**growth contract:** handle wrappers do not copy the graph or rerun getters semantically

**status:** draft contract; no execution, conformance or approval asserted

**Consumer:** PythonBinding

**Producer:** ReadViews, Reports, PublicApi

**InProposal:** DraftArchitectureOne

**Requires:** ConsumerContract, FrozenSharing, InputOnce

### ResolvedNamespace

*BoundaryContract · [Gyld source](../boundaries/ResolvedNamespace.gyld.py)*

known outcomes and dependent remainder distinguish absence, privacy, ambiguity and pending

**preconditions:** actual access context, provider routes and demanded known-name universe established

**postconditions:** known outcomes and dependent remainder distinguish absence, privacy, ambiguity and pending

**prohibited:** guess pending from diagnostic text or expose primary members before selection

**outcome contract:** found/private/ambiguous/absent/pending/unsupported explicit

**ownership contract:** namespace observations immutable; access context cannot be overwritten by later callers

**growth contract:** known-name lookup indexed; provider traversal cached without suppressing unknown remainder

**status:** draft contract; no execution, conformance or approval asserted

**Producer:** Lookup, Composition, Namespaces

**Requires:** HonestOutcomes, SingleAuthority, OwnerSeparation

**InProposal:** DraftArchitectureOne

**Consumer:** TypeChecker, ReadViews, CheckQueries, CheckResources, Snapshot

### ResourceMeaning

*BoundaryContract · [Gyld source](../boundaries/ResourceMeaning.gyld.py)*

identity/key/relationship/attachment/query-row facts reference real semantic owners

**preconditions:** selected actual owner and row/type identities established

**postconditions:** identity/key/relationship/attachment/query-row facts reference real semantic owners

**prohibited:** infer role owner from carrier type or perform backend placement/execution

**outcome contract:** owner-aware typed resource/query facts or explicit failed/dependent result

**ownership contract:** row fields belong to semantic row; resource role owner and identity carrier separate

**growth contract:** index field/local/provider associations; avoid cross-product scans unrelated to demanded output

**status:** draft contract; no execution, conformance or approval asserted

**Consumer:** ProgramBuilder, ReadViews, Snapshot

**Requires:** LanguageContract, SingleAuthority, OwnerSeparation

**Producer:** CheckQueries, CheckResources

**InProposal:** DraftArchitectureOne

### ScheduledMeaning

*BoundaryContract · [Gyld source](../boundaries/ScheduledMeaning.gyld.py)*

one producer per semantic key; explicit dependencies/outcomes; depth and cycles enforced

**preconditions:** meaning-changing inputs normalized; caller report context separate

**postconditions:** one producer per semantic key; explicit dependencies/outcomes; depth and cycles enforced

**prohibited:** direct fallback evaluation or caller provenance multiplying producers

**outcome contract:** one canonical typed outcome, or wait transition distinct from unbound external input

**ownership contract:** engine owns mutable tasks; services hold handles and request-local state only

**growth contract:** one producer per meaningful key plus counted dependency/proof work

**status:** draft contract; no execution, conformance or approval asserted

**Consumer:** Lookup, TypeChecker, CheckQueries, Constants, Composition, DeclarationChecker, ExpressionChecker, Binding, CheckResources, Selection

**InProposal:** DraftArchitectureOne

**Requires:** DepthAndRecovery, UseProvenance, SingleAuthority, BoundedWork

**Producer:** Dispatch, QueryEngine, QueryProtocol

### SequenceProduction

*BoundaryContract · [Gyld source](../boundaries/SequenceProduction.gyld.py)*

shared sequence/shape handles or precise pending/error; no element re-formation

**preconditions:** formed sequence terms and receiver category; actual source-use associations known

**postconditions:** shared sequence/shape handles or precise pending/error; no element re-formation

**outcome contract:** shared sequence/shape handles or precise pending/error; no element re-formation

**ownership contract:** expansion owns temporary cursors, storage owned by session, provenance retained per use

**growth contract:** O(output plus distinct term work), no copied suffix per step

**prohibited:** independent alternate semantic algorithm in a consuming layer

**status:** draft boundary; exact Rust signatures open

**Requires:** HonestOutcomes, LanguageContract, BoundedWork

**Consumer:** PatternRelations, Indexing, Binding

**InProposal:** DraftArchitectureOne

**Producer:** PackExpansion, PackData

### ValidatedImport

*BoundaryContract · [Gyld source](../boundaries/ValidatedImport.gyld.py)*

same read model as live snapshot, explicit format errors before exposure

**preconditions:** all records including unused ones satisfy structural contract

**postconditions:** same read model as live snapshot, explicit format errors before exposure

**prohibited:** semantic re-resolution or clone-equivalence work substituting direct references

**outcome contract:** fully linked/sealed snapshot or format/integrity errors before exposure

**ownership contract:** decoder owns unpublished candidate; shared Integrity consumes read-only candidate before seal

**growth contract:** indexed linking and cycle/ownership checks across all records, once

**status:** draft contract; no execution, conformance or approval asserted

**Consumer:** ReadViews, Reports

**Producer:** Decode, WireValidate

**Requires:** FrozenSharing, WireIntegrity, OwnerSeparation

**InProposal:** DraftArchitectureOne

## Draft obligations and allocations

Allocation means a proposed file or contract explicitly Requires an obligation. It does not mean the obligation is satisfied.

### AcceptanceBeforeCompletion

*Obligation · [Gyld source](../obligations/AcceptanceBeforeCompletion.gyld.py)*

Requirement-derived examples, negative controls, identity/provenance assertions and whole-pipeline work evidence precede completion claims.

**provenance detail:** Snapshots/round trips alone can preserve an incomplete product; no gate is claimed passed here.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** LessonSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** CompatibilityTests, DemandedProduct, EndToEndWork, GoldenContractTests, SchemaContractTests, WorkCounters

### BoundedWork

*Obligation · [Gyld source](../obligations/BoundedWork.gyld.py)*

No extra growing scan/copy factor; interning and indexed work; documented exceptions with reason, bound and measured growth.

**provenance detail:** QualityR1 and QualityR2; each dimension plus complete source-to-import pipeline, not resolution alone.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** QualitySource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** Binding, BindingAndUses, CausalAdmission, CausalFailure, Dispatch, Encode, EndToEndWork, Evidence, FamilyCompletion, FamilySignatures, GrowthContractTests, Identities, Imports, IndexContractTests, IndexResult, Indexing, PackData, PackExpansion, PatternEvidence, PatternRelations, PortableIdentity, PortableProjection, ProgramBuilder, QueryEngine, ScheduledMeaning, Selection, SequenceProduction, UsageReport, UseRecords, Values, VariadicRelationTests, WireValidate, WorkCounters

### ConsumerContract

*Obligation · [Gyld source](../obligations/ConsumerContract.gyld.py)*

Rust owns the semantic product. Required Python preserves the required public views/reports without carrying a Python resolver.

**provenance detail:** Owner clarification requires Python access and excludes Python evaluator/oracle tests; preserve applicable public contracts.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** OwnerClarification, ApplicationSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** CompatibilityTests, NamingReport, PublicApi, PublicReports, PythonAccess, PythonBinding, PythonContractTests, ReadViews, Reports, SchemaContractTests, UsageReport

### DepthAndRecovery

*Obligation · [Gyld source](../obligations/DepthAndRecovery.gyld.py)*

Preserve depth limits, cycle identity, positioned failure and independent sibling recovery without stack overflow.

**provenance detail:** QualityR4/R8 and named amendments; approved stack policy cannot be silently replaced.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** QualitySource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** AdmittedInput, Constants, Diagnostics, GrowthContractTests, InputContractTests, Limits, QueryEngine, ScheduledMeaning, Syntax

### DeterministicIdentity

*Obligation · [Gyld source](../obligations/DeterministicIdentity.gyld.py)*

Separate semantic and occurrence identity; portable IDs/order exclude allocation history and coordinates; nominal identity follows language.

**provenance detail:** QualityR5 plus captured identity requirements; deterministic sorting may be O(n log n).

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** QualitySource

**Explicit draft allocation:** Diagnostics, FreezeAndShare, GoldenContractTests, Identities, IdentityContractTests, NamingReport, PortableIdentity, PortableProjection, PublicReports, Sources, UsageReport

### ExactValues

*Obligation · [Gyld source](../obligations/ExactValues.gyld.py)*

Preserve exact integers and decimals, raw literals and normalized semantic constants without lossy conversion.

**provenance detail:** No accidental new template scalar category; explicit null/no-value/unsupported distinctions.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** ApplicationSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** CheckedRuntime, Constants, Encode, ExpressionChecker, ExpressionContractTests, ExpressionData, IndexContractTests, Indexing, PortableProjection, Reports, Types, Values, WireRecords

### FrozenSharing

*Obligation · [Gyld source](../obligations/FrozenSharing.gyld.py)*

Collect through exclusive ownership; publish one immutable product; shared references/handles never imply declaration copies.

**provenance detail:** Draft interpretation of owner-requested construct/freeze/share; read caches must not alter semantic state.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** MeaningSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** DeclarationData, Decode, DefinitionInventory, FreezeAndShare, FreezeContractTests, Integrity, ProgramBuilder, PythonAccess, PythonBinding, ReadViews, References, Snapshot, UseRecords, ValidatedImport

### HonestOutcomes

*Obligation · [Gyld source](../obligations/HonestOutcomes.gyld.py)*

Resolved, dependent, failed and unsupported are explicit; success, completion, absence and no-value observations do not collapse.

**provenance detail:** Pending applications, symbolic inputs/bindings, origins and dependent declarations remain required.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** ApplicationSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** CausalAdmission, CausalContractTests, CausalFailure, Composition, DeclarationChecker, DemandContractTests, DemandedProduct, Diagnostics, Driver, Evidence, FamilyCompletion, FamilySignatures, IndexContractTests, IndexResult, Indexing, Lookup, NamespaceContractTests, Namespaces, Outcomes, PackData, PackExpansion, PatternEvidence, PatternRelations, PublicApi, PublicReports, QueryEngine, QueryProtocol, Reports, ResolvedNamespace, Selection, SequenceProduction, Snapshot, VariadicRelationTests

### InputOnce

*Obligation · [Gyld source](../obligations/InputOnce.gyld.py)*

Loaded syntax is validated and consumed without rereading/reparsing; native filesystem loading uses canonical logical names and rejects backslash import spellings.

**provenance detail:** Loading and syntax-only admission remain distinct from semantic checking.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** ApplicationSource

**Explicit draft allocation:** AdmittedInput, Collect, Driver, Imports, InputContractTests, PythonAccess, PythonBinding, PythonContractTests, Sources, Syntax

### LanguageContract

*Obligation · [Gyld source](../obligations/LanguageContract.gyld.py)*

Language meaning includes declarations/imports/visibility, types, generic and variadic binding, selection, runtime expression checking, resources/queries and causal diagnostics.

**provenance detail:** D1-D8, H1-H6 and causal ledger; exact applicability must be mapped before implementing each area.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** LanguageSource

**Explicit draft allocation:** Binding, BindingAndUses, BindingContractTests, CausalAdmission, CausalContractTests, CausalFailure, CheckQueries, CheckResources, Collect, CompatibilityTests, Composition, Constants, DeclarationChecker, DeclarationData, DefinitionInventory, Evidence, ExpressionChecker, ExpressionContractTests, FamilyCompletion, FamilySignatures, IndexContractTests, IndexResult, Indexing, Lookup, PackData, PackExpansion, PatternEvidence, PatternRelations, ResourceContractTests, ResourceMeaning, Selection, SequenceProduction, TypeChecker, Types, VariadicRelationTests

### OwnerSeparation

*Obligation · [Gyld source](../obligations/OwnerSeparation.gyld.py)*

Lexical owner, component instance parent, namespace provider, resource role owner and identity carrier are distinct relationships.

**provenance detail:** No overloaded owner field or guessed contextual receiver.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** MeaningSource

**Explicit draft allocation:** CheckQueries, CheckResources, Collect, Composition, DeclarationData, DefinitionInventory, Identities, IdentityContractTests, Integrity, Lookup, NamespaceContractTests, Namespaces, ReadViews, References, ResolvedNamespace, ResourceContractTests, ResourceMeaning, TypeChecker, Types, ValidatedImport, WireValidate

### RustOnlyEvaluation

*Obligation · [Gyld source](../obligations/RustOnlyEvaluation.gyld.py)*

Python is required library access only. Rust owns every semantic operation. The Python probe evaluator is removed, not retained as fallback or oracle.

**provenance detail:** explicit owner clarification supersedes earlier optional-binding interpretation and old Python-oracle test method, not required language semantics

**status:** owner requirement; architecture remains unapproved

**Cites:** OwnerClarification

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** CompatibilityTests, Driver, PublicApi, PythonBinding, PythonContractTests

### SingleAuthority

*Obligation · [Gyld source](../obligations/SingleAuthority.gyld.py)*

Semantic rules have one authoritative home; checks retain typed facts; publication/import/report/binding layers never reconstruct meaning.

**provenance detail:** NativeFacts requirement and boundaries; supported query outcomes must survive every handoff.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** ApplicationSource

**Explicit draft allocation:** CheckQueries, CheckResources, CheckedRuntime, DeclarationChecker, Decode, DemandContractTests, DemandedProduct, Dispatch, Driver, Encode, ExpressionChecker, ExpressionContractTests, ExpressionData, Namespaces, Outcomes, ProgramBuilder, QueryProtocol, ResolvedNamespace, ResourceMeaning, ScheduledMeaning, Snapshot, TypeChecker, WireSchema

### UseProvenance

*Obligation · [Gyld source](../obligations/UseProvenance.gyld.py)*

Share canonical applications while retaining supplied/defaulted/forwarded arguments, formal slots and nested use origins.

**provenance detail:** Meaning-changing bindings belong in semantic keys; caller occurrence/report permissions do not automatically belong there.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**Cites:** MeaningSource

**InProposal:** DraftArchitectureOne

**Explicit draft allocation:** Binding, BindingAndUses, BindingContractTests, CausalAdmission, CheckedRuntime, ExpressionChecker, ExpressionData, FamilySignatures, FreezeAndShare, IndexContractTests, Indexing, PackData, PackExpansion, PatternRelations, PortableIdentity, QueryProtocol, References, ScheduledMeaning, TransportContractTests, UseRecords, VariadicRelationTests, WireSchema

### WireIntegrity

*Obligation · [Gyld source](../obligations/WireIntegrity.gyld.py)*

One current graph format; no parallel compatibility path; validate all records, references, categories, cycles and completion claims structurally.

**provenance detail:** Import does not rerun semantics and is not proof that source/compiler facts are true.

**status:** applicable source obligation or explicit draft interpretation; no satisfaction asserted

**InProposal:** DraftArchitectureOne

**Cites:** ApplicationSource

**Explicit draft allocation:** Decode, Encode, GoldenContractTests, Integrity, PortableProjection, TransportContractTests, ValidatedImport, WireRecords, WireSchema, WireValidate

## Open design questions

### DemandProfiles

*DesignQuestion · [Gyld source](../questions/DemandProfiles.gyld.py)*

Specify exactly what check, selected analysis and graph publication demand, including generic-definition checks and pending root closure. No indiscriminate eager evaluation.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

### DepthMechanism

*DesignQuestion · [Gyld source](../questions/DepthMechanism.gyld.py)*

Preserve R4 policy unless owner explicitly amends it. Decide exact worker stack sizing, explicit work-frame use, budget counting and recovery at each recursion path.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

### LanguageCoverage

*DesignQuestion · [Gyld source](../questions/LanguageCoverage.gyld.py)*

Map every applicable D/H/causal and public API obligation to a producer, boundary and acceptance case; this draft has not completed that adjudication.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

### NamespaceObservation

*DesignQuestion · [Gyld source](../questions/NamespaceObservation.gyld.py)*

Specify known-name domains, visibility-sensitive lookup outcomes, Surface pending policy and what evidence import can validate without resolving.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

### PackagingAndErrors

*DesignQuestion · [Gyld source](../questions/PackagingAndErrors.gyld.py)*

Choose crate split, public signatures, report schema mapping and required FFI ownership/error conversion; conceptual dependency directions are fixed only as draft candidates.

**status:** open; this file is an explicit definition question, not an approved interface

**python object choices:** analyse YIDL freezable dataclass wrappers over shared native handles versus native read-only binding objects; neither choice requires a second copied semantic tree

**python object criteria:** construction/freeze behavior, reachable mutability, native owner lifetime, identity preservation, wrapper allocation and avoiding whole-tree conversion; no choice adopted yet

**InProposal:** DraftArchitectureOne

### StorageAndBorrowing

*DesignQuestion · [Gyld source](../questions/StorageAndBorrowing.gyld.py)*

Choose arena/handle layouts and builder lifetimes that allow incremental production without escaping mutable borrows. Immutable publication may share stable storage but must not expose mutation.

**status:** candidate protocol specified in FrozenHandleProtocol; exact branding, arenas and Rust signatures remain open

**InProposal:** DraftArchitectureOne

### UseAndBindingInterface

*DesignQuestion · [Gyld source](../questions/UseAndBindingInterface.gyld.py)*

Specify canonical argument equality, per-use receipt associations, defaults/deductions and pending use edges. Do not put one caller receipt into a shared semantic result.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

### WireAndIdentity

*DesignQuestion · [Gyld source](../questions/WireAndIdentity.gyld.py)*

Choose exact portable record shapes, use IDs, nominal/structural identity inputs, binding validations and collision handling. No existing schema chosen merely because it exists.

**status:** open; this file is an explicit definition question, not an approved interface

**InProposal:** DraftArchitectureOne

## Captured requirements

**Owner clarification:** historical Python-oracle comparison methods are superseded; required behavior is tested against independent expectations, not the removed Python probe. See IndependentAcceptance above.

The following source-qualified records are reproduced from the current-state Gyld corpus.
They are not silently promoted to an accepted greenfield implementation plan.

**Row-level draft allocation: not yet adjudicated for this corpus.**

### TransportSection9Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/complete_api_declaration_coverage_ledger.gyld.py)*

## Complete API/declaration coverage ledger

Classification: **N** proposed new shape above; **E** existing wire/API route unwired or 
incorrect; **P** native producer/admission loss or missing retained facts; **L** confirmed old
 limitation/no authority to invent a feature; **U** explicitly unproven old-admission/behavior
 requiring an acceptance probe, not an unspecified wire choice. This is a coverage obligation,
 not a claim that every row is implemented. Producer work in flight is not acceptance.

| API/declaration family | Required observation and current gap | Classification / 
representation decision |
| --- | --- | --- |
| Graph roots/worlds/read/write | Same selected worlds/outcomes, stable ordering, one graph 
per imported/live artifact; production loaded-CST route without reread/reparse/fallback. | E; 
existing root/graph records. Explicit documents-v2 snapshot smoke exists; no production flip 
authorized by this design. |
| World.declarations/find | Exact per-world canonical inventory; root-relative initial/member 
lookup, all base routes, bound/private/recursive suffixes, contextual errors, complete known 
inputs. | N for status/projection/contextual references; otherwise existing component records.
 No lexical helper/projection/facade inventory inflation. |
| Generic Declaration metadata | `identity`, `kind`, `name`, `path`, `origin`, `arguments`, 
`bindings`, `alias_target`, `constant_value`, `template_requirements`, `target_scopes`. Scalar
 actuals currently exposed as bare Values in native views. | E/P; existing 
Declaration/Constant/binding sequences. No catchall generic success for unsupported kinds. |
| Source/View | Generic Declaration class with exact checked row/key/query/private forwarding 
metadata. | N relation arm + contextual pair; P actual successful query/member facts. |
| Governed Target, including rowless extern | Resource class; 
row_type/fields/identity_paths/constraints/target_name; contextual lookup of row and actual 
resource-owned fields. | N contextual pair/domain; E existing Resource/Attachment/Field 
payloads; P real implicit/member facts. Resource.fields may remain empty. |
| Surface and pending definitions | Distinct projection identity, canonical borrowed members, 
alias/formal source eligibility, private known outcomes, inspectable terminal and unresolved 
unknown tail. | N view/status/absent outcome. No fabricated selected specialization or pending
 edge. |
| Type/Intent/constrained nominal/Primitive/Enum | `base_type`, `requires`, `fields()`, 
`identity`, enum-variant lookup, optional/null purpose-specific types. | E existing 
Type/Field/expression records; P actual facts. Primitive authored base exposure is a contract-
based correction to the old adapter's ignored base (Type.base_type promises the declared 
underlying type), not a claim of exact old getter parity or an incidental operator approval. |
| Signature and required context Host | Real Type fields and external method parameters; 
actual context-slot signature proof; canonical method callee with distinct receiver slots. | 
E/P existing Type/Callable records. Do not add a callee role overlay based solely on report 
metadata; old public call callee was canonical. |
| Context/Trait/ValueType/Format | Existing public Type class; actual 
fields/carrier/constraints/member links. Earlier native producer probes were unsupported; 
producers are being extended. | E/P, not demonstrated N. Require exact source gates; no 
generic wrapper substitute. Format declared carrier follows actual API, no codec laws 
inferred. |
| Record conformance/refinements/rules; use/relationship fields | Preserve actually admitted 
field/type/reference observations and checked clauses. Current graph plain/header gates reject
 forms. | E/P until exact route tested. Do not invent missing old public rule APIs; 

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection9

### TransportSection9Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/complete_api_declaration_coverage_ledger_2.gyld.py)*

retain/report confirmed old limits separately. |
| Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question | 
`parameters`, `body`, `implementation_kind`; Expression `children`, `syntax`, `syntax_kind`, 
`result_type`, `callee`, `arguments`, `referenced_declaration`, visitor dispatch and no-value 
body. | E/P existing Callable/Expression/Field records. Signature/host functions have no 
invented GARNS body; external-kind correction is explicit. |
| Recipe/Profile/Workflow/Coordination/Task | Preserve only actually admitted old 
declarations/semantics and their actual public classes. | E/P or L per source probe; no new 
workflow/task execution or blanket native-admission bypass. Recipe needs real callable facts. 
|
| Concept/ConceptApplication | `condition`, `constant_value`, `concept`, `arguments`, 
canonical public `identity`, per-use nested `.arguments`/`.bindings`/`.origin`, and visitor 
dispatch. | N semantic_reference with existing payloads; E/P actual witness/provenance wiring.
 Settled occurrence contract above; source proof remains mandatory. |
| Template requirements | family/all then selected/local role, expression and clause origin in
 checking order; current native getter empty. | E/P; existing RequirementRecord and 
declaration sequence; actual RequirementFact producer available. |
| Creation target_scopes / Resource target_name | Exact actual module references, owner 
paths/origins, outer-to-inner scopes; creation attachment path currently rejected/getter 
empty. | E/P; existing TargetAttachmentRecord. No backend/placement interpretation. |
| Field defaults/policies and locals | `declared_type`, `default_expression`, 
`default_expressions`, `policy_expressions`, Name.referenced_declaration, local 
`identity`/`name`/`kind`; ordered roots, parameter default max one/no policies, no fake 
formal. | N for the two proposed nullable routine-sequence links above, E/P for their 
producers and existing local Field descriptors. Facades delegate, do not copy roots. |
| Query aliases/implicit fields/anonymous projected rows/joins | Expression `result_type`, 
`children`, `syntax`, Name.referenced_declaration, actual row `fields()`/Field.declared_type 
and binder identity. | E/P; existing Type/Field/expression records plus occurrence references 
as specified above. Query execution/report JSON is not a wire substitute. |
| Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations
 | Actual old generic Declaration class where applicable, complete real native checking, named
 namespace/member routes if actually supported. | E/P or L per kind. Only demonstrated 
RepresentationCatalogue terminal route exists; Source/View and ContextAlias are not generic 
fallback cases. |
| ContextAlias/identity-carrier/IdentityRole | Exact `identity`, selected 
`referenced_declaration`/lookup target, and forwarding/owner context; no descriptor chosen by 
name. | P/E; mandatory owner-aware semantic term/fact and serialization invariant above. No 
recovery by serializer guessing. |
| Literal and scalar values | Decimal/bool/text/null payloads, observed optional result refs, 
raw literal versus typed constant APIs, semantic value versus occurrence identity. | E/P; 
accepted value arms, nullable result link and declaration records. No decimal/null template 
constants or float conversion. |

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection9

### TransportSection2Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/confirmed_probes_and_requirements.gyld.py)*

## Confirmed probes and requirements

All fixtures are synthetic, parsed normally and inspected through the source-only reference 
adapter. They do not authorize changes to that adapter.

| Probe | Confirmed public observation | Required consequence |
| --- | --- | --- |
| `record Row{id:Integer}; source Items of Row{key(id)}` in a created world | Items is generic
 Declaration, kind source, without Resource properties. Items.id and Row.id share 
symbol/type/path/origin but have different identity; Items.id has role owner Items. | Relation
 transport cannot impersonate Resource or normalize contextual identity away. |
| `resource Rows of Row{identity(id) supplied unique(id)}` | Resource.fields returns canonical
 Row.id; World.find(Rows,id) returns a contextual Field with role Rows. | Keep public fields 
and namespace-selection identity separate. |
| `extern resource R{identity Text}` with **no declared row** | R.row_type is None and 
R.fields() is empty; World.find(R,key) is Field Text, path `(app,R,key)`, origin the identity 
clause, role owner R. | An empty Resource.fields sequence does **not** mean an empty resource 
namespace. The canonical key is an actual resource-owned field, not a row field. |
| Row contains Detail-valued detail | Items.detail is contextual; Items.detail.value is the 
ordinary canonical Detail.value. | Role context applies to the selected operation, not every 
later suffix. |
| Created `Data[Text]` owns Row; a different created App owns Items/Copy/Rows of `data.Row` | 
Contextual fields retain Data's exact field symbol, T=Text, data instance, 
arguments/path/origin/type. Only role owner is the App relation/resource. | Never rebind a 
selected field into the relation owner's environment. |
| Data versus Data.Surface | Distinct module facade identities; Surface.Row and Row share 
canonical identity. Surface.Surface is idempotent. | A projection is a distinct non-owning 
namespace view, not a new component or copied members. |
| Public alias A points to unmarked/private formal T | Surface.A can succeed and return T 
while direct Surface.T is excluded. | Partition raw source candidates by name before 
dereference; do not filter selected targets. |
| Named Base[Text] as base owns leaf | Both unqualified leaf and base.leaf resolve to the same
 component. | A named base contributes inherited names **and** its alias. |
| Two distinct Base[Text] providers expose the same formal T | T is ambiguous despite equal 
final actual Text. Repeated edges/diamond to the same provider deduplicate. | Candidate 
context includes selected owner/definition/full bindings, not just final actual type. |
| Unapplied `Left[component C]{public shared inherit C}` | Left and Left.Surface are 
inspectable declarations; C is known private under either; T and arbitrary Future report 
unresolved shared members. | Preserve terminal inspection, known negative results and a 
pending unknown-name remainder. |
| `concept C=evaluate(false) and evaluate(1)` | Both literals remain LiteralExpression with 
values False and Decimal('1'), but result_type is None, including evaluated false. Condition 
root is Boolean. | Payload availability is independent of observed type/evaluation. |
| Runtime `check(1)` and qualified `data.ok(1)` | Full path is CallExpression with actual 
return type. Raw name/member prefixes remain structural, with actual Callable/instance 
Declaration result references. | Preserve visitor class separately from reference/result 
category. |
| `world App[value N:Integer]{} create App[1] as app` | Old arguments and binding actuals are 
Declaration `<constant>`, kind value, with typed IntegerValue through constant_value. 
Installed native views returned bare IntegerValue instead. | Correct the actual-view boundary;

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection2

### TransportSection2Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/confirmed_probes_and_requirements_2.gyld.py)*

 keep root constant_value's typed Value API separate. |
| Two explicit C[1] uses and implicit C with default 1 | Constant argument and formed Concept 
public identities are equal across uses, but argument origins differ, including through 
`.concept.arguments`. Expression occurrences are distinct. | Separate semantic identity from 
occurrence observations; do not merge away origins. See the settled semantic-reference route 
below. |

The cross-owner fixture is:

```garns
module Data[type T] {public record Row {field:T}}
create Data[Text] as data
world App {
  source Items of data.Row {key(field)}
  view Copy of data.Row {key(field) select {from Items as item show field=item.field}}
  resource Rows of data.Row {identity(field) supplied unique(field)}
}
create App as app
build mainBuild {world app}
```

The rowless-key fixture is:

```garns
world App {extern resource R {identity Text}}
create App as app
build mainBuild {world app}
```

The native regressions 
`scheduler_composition::inherited_lexical_names_and_named_base_views_keep_owner_context` and 
`shared_formal_ambiguity_preserves_provider_identity_before_dereference` establish the named-
base/provider rules above. The latter checks equal-binding distinct providers, repeated same-
provider edges and a same-provider shared diamond without extra warm-run instance allocation. 
Tests of scaffolding alone do not replace the source-to-import proof requirements.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection2

### TransportSection7Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/expressions_constants_and_occurrence_observations.gyld.py)*

## Expressions, constants and occurrence observations

Expression.view and result_type are independent checked observations. Preserve 
structural/name/call/ConceptApplication/literal/input classes, ordered raw children, actual 
references, local binder identity and immutable syntax/tokens/spans. A structural raw callee 
or namespace prefix may carry the actual Callable/instance Declaration result reference. It 
does not become NameExpression or acquire the completed call's return type. Actual Name and 
Call results still require their checked type/reference relationship; this is not blanket 
permission for arbitrary wrong-category edges.

Literal payload is parsed from its immutable admitted token without evaluating its enclosing 
expression or a skipped branch. A known literal remains LiteralExpression even with 
result_type null. None must stay None, not inferred Integer/Boolean/Text/null. If Some is 
present, validate the actual intrinsic relationship and reject module/callable/wrong-node or 
wrong-intrinsic results. Runtime NUMBER's existing Integer semantic intrinsic is unchanged 
when observed; exact Decimal tuples preserve scale and exponent without float/rounding. Null 
value, structural no-value body and missing type observation remain distinct. Root 
alias/template scalar constant categories are not widened to decimal/null. Python 
literal.value remains Decimal/bool/str/None; alias.constant_value remains the typed Value API.
 Extreme Decimal accessor failure stays lazy.

Scalar actuals in Declaration.arguments/bindings must be actual declaration views, not a bare 
typed Value returned in place of a Declaration. Use existing Declaration/Constant records and 
preserve `<constant>` kind value, constant_value, actual origin and binding position. Runtime 
local parameters/binders remain kind local Field views, not template formal descriptors. 
Template formal validation continues requiring actual formal/base metadata.

For ViewConstant only, public Declaration.identity is canonical value-semantic identity; 
distinct occurrence declaration records/portable IDs retain their own origins. Equal payloads 
in redundant external Value records still share that public semantic identity. Other 
declaration identities are not changed by that correction. Expression/syntax occurrence IDs 
remain distinct and coordinate-independent. ValueView record identity is a separate API 
nuance; no unreviewed policy change is implied.

### Semantic references and occurrence declarations — settled shape

The simpler existing-record candidate kept one canonical Concept plus 
ConceptExpressionDetails.arguments and wrapped `.concept.arguments` with that per-use pack. A 
bounded probe demonstrates why that alone is insufficient:

```garns
module Box[value N:Integer] {}
world App {
  concept C[module M]=evaluate(true)
  predicate p()=C[Box[1]] and C[Box[1]]
}
create App as app
build mainBuild {world app}
```

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection7

### TransportSection7Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/expressions_constants_and_occurrence_observations_2.gyld.py)*

The two C applications have equal formed-Concept identity; their Box argument declarations 
also have equal identity. Nevertheless `.concept.arguments[0].arguments[0].origin` points to 
different explicit 1 tokens (columns 98 and 112 in the single-line probe). A canonical 
nonconstant Box link plus only the outer argument pack cannot encode both nested observations.
 Dropping origins, choosing the first use, returning bare Values or silently changing semantic
 identity would lose confirmed behavior. This establishes the need for an explicit semantic-
reference relationship rather than a speculative generic overlay.

Add nullable `DeclarationRecord.semantic_reference: NodeRef`. Null denotes a canonical 
declaration/reference; existing ViewConstant occurrence records instead use their Value 
payload as the semantic anchor and do not need semantic_reference. Some points **directly to a
 canonical DeclarationRecord of the same kind and view**, representing the same selected 
semantic declaration. It is neither source_definition, alias_target, the contextual field 
referent nor a new creation. Semantic-reference chains, self links and cycles are forbidden. 
ViewConstant uses its existing payload normalization rather than an additional 
semantic_reference; template formal descriptors also remain canonical. No new NodeTag is 
needed.

An occurrence declaration:

- Has owner=null and component_view=null, owns no declaration/body membership, and never 
enters ComponentView.members, canonical field lists, lexical declaration scopes, base/creation
 edges or World.declarations inventory. It denotes its canonical declaration through 
semantic_reference; it is not another physical declaration.
- Retains the canonical public class, name, path, selected definition and semantic facets. Its
 existing argument/binding/origin fields and reference-valued observations carry the **actual 
per-use** metadata. Origins are actual source facts, not invented application coordinates or 
an omitted canonical origin.
- Uses existing declaration/view payloads. Semantic facet structure stays equivalent to the 
canonical facet; per-use references may point to occurrence records recursively. If a public 
expression observation varies with the captured occurrence environment, its existing 
expression graph links preserve that observation while retaining the same source 
syntax/semantic reference structure. This is linked observation data, not a second checker or 
copied owning body.
- Has public Declaration.identity equal to its canonical semantic target, while its portable 
occurrence record ID remains distinct. Canonical ViewConstant references continue using exact 
value identity; redundant occurrence Value records do not change that identity. No arbitrary 
semantic-ID string is trusted; equality is delegated through an explicit typed canonical 
reference and validated relationships.

The source publisher interns canonical declarations by the **actual native semantic key**: 
selected source declaration/body, actual instance or definition context, full captured 
bindings and default-completed ordered arguments, using canonical semantic actual identities. 
It obtains these from the retained binder/selection, not a graph-side positional rebind, 
origin hash or reconstructed application. The canonical Concept link is shared by 
repeated/defaulted equivalent applications. Each observed occurrence then carries its actual 
argument and binding references recursively: outer C, inner Box and constant 1 may each have 
separate occurrence records as needed. The actual declaration origin of C/Box is preserved; 
nested constant origins remain their own real use/default origins.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection7

### TransportSection7Part3

*SourcePassage · [Gyld source](../../current/capture/contracts/expressions_constants_and_occurrence_observations_3.gyld.py)*

Import resolves semantic_reference once and checks the following finite structural contract 
with identity-pair guards:

1. The target is canonical, same kind/view, with compatible canonical name/path and selected 
declaration/facet structure. It is not an unrelated node, a source-only placeholder, an alias 
hop or a fabricated specialized class.
2. Argument lengths and order agree. Actuals are semantically equal only if they normalize to 
the same canonical declaration identity, or are exact equal **typed** constants (including 
list element-type identity and recursive payload). Boolean 1 and Integer 1 are different; 
decimals/null do not enter scalar constant admission. A display name, matching origin, payload
 hash or equal final schema type is not enough.
3. Binding formal descriptors are canonical actual template formals (semantic_reference is 
forbidden on a formal descriptor); full binding key sets agree, and each actual is deeply 
semantically equal. Own-formal versus captured associations are the actual binder-produced 
associations, preserved by explicit formal references. Import does not zip selected formals to
 family arguments or infer an association by equal value. Distinct slots with equal payloads 
retain distinct occurrence references when their observations differ; missing/ambiguous 
associations reject.
4. Public semantic links normalize consistently, including declared types, aliases, callable 
parameters/body, conditions/requires, field routines and attachments. Compare source syntax 
structure/tokens and normalized reference links where applicable, not by evaluating 
expressions. Actual optional observations remain subject to their own category rules; absence 
does not authorize inferred facts. Arbitrary changed bodies, targets, binding sets, argument 
order or facet kind reject.
5. Namespace-valued occurrences continue in the canonical target's namespace view. Lookup 
validation follows semantic_reference before checking continuation; the occurrence itself does
 not become a second facade or obtain lexical fallback. Raw candidate-domain and ownership 
checks use canonical references, while selected public targets may be occurrence records with 
equivalent identity.

ConceptExpressionDetails.concept may reference the actual occurrence Concept declaration; its 
arguments sequence must be the exact ordered **occurrence reference IDs** returned by that 
Concept's arguments. Those arguments semantically match the canonical Concept's arguments 
under the rules above, but need not be the same physical IDs. `.concept.arguments`, 
`.concept.bindings` and Expression.arguments therefore agree on per-use observations without 
losing the canonical semantic identity. Repeated, explicit, implicit-default, named and 
forwarded bindings require acceptance tests; nested argument/reference packs are traversed as 
links, not flattened or guessed.

For contextual fields, keep exactly one **canonical contextual facade** per `(canonical 
referent, canonical role owner)`. A further occurrence of that same contextual reference uses 
semantic_reference to that facade and leaves its own referent/role_owner pair null; do not 
duplicate the pair or physical owner. Its public getters retain the actual per-use 
observations while semantic identity delegates to the canonical contextual facade. A pair's 
ordinary canonical referent is never an occurrence record. Occurrence role-owner observations 
normalize to the same actual canonical relation/resource identity; different actual owners 
remain distinct.

Canonical semantic IDs exclude coordinates and occurrence origins. Occurrence IDs use the 
canonical semantic identity plus a stable observation owner, relative CST occurrence and 

**part:** 3

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection7

**Cites:** TransportContract, TransportAcceptance

### TransportSection7Part4

*SourcePassage · [Gyld source](../../current/capture/contracts/expressions_constants_and_occurrence_observations_3.gyld.py)*

argument/binding slot path, excluding source coordinates and global traversal order. Identical
 payloads in distinct positions remain distinct occurrence records where needed. Inserting 
unrelated declarations/blank lines preserves those IDs while updating origins. No reference 
cycle may be hidden by identity normalization; permitted type/field/query cycles use guarded 
walks.

The same normalization applies to nested actual declaration views, not only the outer Concept.
 Generic arguments and binding actuals may reference occurrence declarations; typed Value 
access remains available only through each value declaration's constant_value. The actual 
formed witness, selected environment, default-completed ordered arguments and source 
provenance remain required producer evidence. A missing actual frame/provenance hook blocks 
implementation acceptance, but is not a missing wire choice: existing declaration payloads 
plus semantic_reference carry it. No fake Unit/result type, caller-derived origin, or invented
 pack Declaration is permitted.

**part:** 4

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection7

### TransportSection10Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/import_integrity_identity_and_compatibility.gyld.py)*

## Import integrity, identity and compatibility

Validation covers unused records as well as roots. Require exact discriminators/payloads, 
categories, all-or-none pairs, canonical referents, real owners/view inverses, complete 
member/field/domain/index/partition/lookup closure, key path structure, query/local/result 
links and status propagation. Rows use actual supported declared type/record/intent 
references, not values or unselected placeholders. Key lists are nonempty/unique and paths 
traverse explicit field/type links with valid terminal categories; no key, constraint, 
assignability or visibility evaluation occurs.

For rowless resources, test deletion of key facade+lookup against retained canonical owned-
member evidence, wrong Record-only owner assumptions, wrong identity-clause origin/type and 
accidental insertion into Resource.fields. For projections, test deletion of partition+row 
against retained canonical known domain, wrong public source versus selected target, known 
absence/private outcome precedence and arbitrary unknown pending suffixes. For one-formal 
ambiguity, test distinct equal-actual providers and same-provider diamonds, forged 
context/binding evidence and removal of the required second context. Import proves structural 
consistency of the supplied checked contract, not source/compiler correctness or malicious 
deletion of all source facts.

Keep semantic identity keys separate from payload observations. 
Component/view/edge/contextual-field/projection keys exclude coordinates; legitimate repeated 
occurrences use stable semantic owner plus relative occurrence identity, not traversal order 
or entire payload hashes. Blank lines/comments/unrelated declarations update origins without 
changing existing wire identities. Sharing and permitted reference/field-type cycles remain 
explicit; owner, referent and pure alias/carrier cycles fail. Expression roots must be 
complete ordered syntax graphs; failed optional attempts cannot leave malformed reachable or 
serialized partial expressions.

**Single supported graph format (operator decision).** The current format is the one 
coordinated v2 described here. Public JSON read/write and generated Rust/Python records 
support that format only. Remove v1 reader/profile/writer branches, downgrade paths and the 
explicit legacy-format producer rather than retaining a compatibility route. Reject every 
other version before linking records with a clear unsupported-version error; do not guess a 
version from fields or relabel old records. Existing root/library/scalar and selected-world 
entry APIs retain their semantic outcomes and use this same current representation; no created
 world may be invented merely to serialize a scalar/library root. Semantic behavior and old 
known failure expectations remain acceptance evidence, even though their old byte 
representation is intentionally retired.

Migrate all 22 existing `*.resolved.garns.json` snapshots (20 template fixtures plus 
shared_type and application) to actual current-format production output, preserving source 
programs, root outcomes, sharing/identity assertions and stable ordering. Snapshot rewrites 
are explicit and followed by frozen comparisons; changing an expected semantic result requires
 separate contract evidence. Add focused snapshots for newly represented namespaces and 
occurrences. Do not maintain parallel v1 goldens, migration adapters, or permissive 
compatibility readers. Negative tests use minimal synthetic unsupported-version envelopes to 
verify rejection, not a second reader or a second fixture corpus.

Current generated Rust/Python JSON/CBOR roundtrips must preserve the same graph links and 

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection10

### TransportSection10Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/import_integrity_identity_and_compatibility.gyld.py)*

meaning. Historical raw generated-buffer compatibility is not a requirement; the 
GeneratedCBOR finding (captured reference: `Resolver-Application-GeneratedCBOR-FINDING.md`) remains historical 
evidence rather than a blocker or an invitation to add a compatibility stack. Explicit 
compiler/schema version rejection remains necessary, but supporting older versions does not. 
This operator decision supersedes all retained-v1, legacy-producer, downgrade and 
preserved-v1-golden obligations in the inherited ComponentTransport, LiteralTransport, graph-
text/schema and prior review documents. Their language semantics, exact-value, privacy, 
identity, ownership and malformed-input invariants remain in force.

At eventual approved cutover, keep Python resolve_application_sources's user-facing name and 
use the native v2 capability. from_documents consumes supplied validated CST snapshots; 
resolve_garns loads once. Missing capability fails explicitly. Nothing here authorizes the 
flip while implementation/coverage decisions remain open.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection10

### TransportSection5Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/namespace_domains_lookup_rows_and_pending_inspection.gyld.py)*

## Namespace domains, lookup rows and pending inspection

Keep initial and member modes distinct. Initial lookup combines the primary member domain with
 ordered captured lexical declaration scopes. Continuation always uses member mode; 
root_world/access context never changes. Lexical inputs are structural snapshots, not fallback
 caches or invented provider ownership.

The known member domain is the least fixed point of explicit members, canonical/contextual 
field inputs, actual binding/formal inputs and base edges. **Every inherited base, named or 
unnamed, contributes its inherited member domain; a named edge additionally contributes its 
alias.** An owned creation contributes its actual creation declaration/name. A supplied 
component contributes its formal/name through its explicit binding edge. These inputs do not 
themselves grant visibility or select a winner.

For each exposed `(root_world,context_view,mode)`, require exactly one authoritative 
LookupRecord per name in its known domain, and no extra names. Surface contexts additionally 
require intrinsic Surface. Outcomes are:

| Outcome | Payload and public result |
| --- | --- |
| found | selected_source and target required; no negative candidates/reason. Source is a raw 
immediate candidate; target follows explicit alias/binding/contextual-reference links. 
Namespace target requires its exact continuation_view. |
| absent | No target/source/candidates/continuation/reason. LookupError E_NAME in initial mode
 or E_MEMBER in member mode. This is a checked known-name absence, not pending. |
| inaccessible | No success destination; nonempty canonical name-specific candidate evidence. 
LookupError E_VISIBILITY. |
| ambiguous | No success destination; actual competing candidate evidence. LookupError 
E_AMBIGUOUS. |
| unavailable | No success/candidate payload; explicit pending or unsupported reason, mapping 
to NotImplementedError E_GRAPH_PENDING or E_GRAPH_UNSUPPORTED respectively. |

Negative facts are trusted checked outcomes. Import validates complete coverage, candidate 
categories/membership and structural links, not compiler visibility/selection correctness. In 
a projection, found selected_source must belong to that name's public_sources; no excluded 
source can authorize success. Negative evidence belongs to the complete canonical name-
specific domain; its actual discriminator comes from the same checked operation. This 
preserves known private errors without turning an excluded name into a public success. No 
arbitrary recovery target is returned.

Ordinary ambiguity requires distinct declaration candidates. A single canonical template 
formal may justify ambiguity only through at least two represented candidate contexts: direct 
formal membership with an actual binding, keyed by `(canonical nonprojection component-or-
definition facade, selected source definition, full binding map sorted by formal identity)`. 
Distinct providers with equal actuals count separately; repeated routes/Surface views of the 
same provider do not. The same component with different bindings remains distinct. Runtime 
locals, unrelated bindings or route count cannot supply this proof. Initial lexical snapshots 
can supply only alternatives actually represented; do not invent a lexical provider owner. 
These are structural consistency checks, not a reconstructed resolver.

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection5

### TransportSection5Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/namespace_domains_lookup_rows_and_pending_inspection_2.gyld.py)*

`member_lookup_status=complete` certifies a fully enumerated member universe. `pending` 
records an actual unresolved namespace remainder. It must come from a typed same-session 
namespace/composition fact containing the actual pending reason/obligation and dependency; it 
is not inferred from an unbound formal, empty members or an arbitrary diagnostic. The wire 
status defines query behavior; it does not serialize a resolver-state blob or claim to prove 
the compiler's pending judgment.

Lookup precedence is exact:

1. A known name always uses its required row, including absent, private and explicit 
unavailable outcomes. Pending cannot hide a missing row or replace a known result.
2. Outside the known domain of a complete universe, return the normal initial/member miss.
3. Outside the known domain of a pending universe, raise NotImplementedError 
E_GRAPH_UNSUPPORTED. The immutable graph cannot decide that arbitrary unknown query. This 
differs deliberately from a known unavailable(pending) row's E_GRAPH_PENDING.

A terminal Left lookup can therefore succeed while Left's deeper unknown names remain pending.
 Known private C retains its private row. Pending propagates through relevant named/unnamed 
base inputs and projection_of; no fake target edge or creation represents an unresolved 
dependency. A selected requested application must still pass complete-publication gates. A 
lexical scope merely containing inspectable Left is not itself pending; its declaration 
snapshot remains exact, and pending applies after continuation. Failure to capture a required 
lexical snapshot cannot be hidden by this enum.

Closure is finite over actual world/view/mode contexts and recorded type/field suffix links, 
with identity guards. Missing rows, wrong continuation, duplicate keys and contradictory 
status over represented pending inputs are E_GRAPH_FORMAT. Empty/nontext/dotted-string path 
misuse retains the accepted TypeError contract. No import resumes resolution, parses sources 
or infers a winner.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection5

**Cites:** TransportContract, TransportAcceptance

### TransportSection8Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/native_facts_are_prerequisites_not_serializer_repair.gyld.py)*

## Native facts are prerequisites, not serializer repairs

Checked Expression/Callable/Type/Resource/Relation/Field/Concept/Requirement facts must share 
the existing Session and retained expression arena. Graph construction and import do not run a
 second checker, re-evaluate constraints, reparse/reopen source, or extract semantics from 
report JSON. Existing report coverage and graph coverage are separate contracts.

The bridge must retain:

- Actual contextual member selection `{canonical referent, role_owner, selected environment}` 
for direct row fields **and resource-owned keys/fields**, with ordered complete canonical 
member evidence. Resource.fields alone is insufficient.
- Exact Source/View row, nonempty unique key paths, successful View query root, query 
aliases/locals/projections/joins and row/result types; no fabricated Source query or empty 
successful View fact.
- Actual namespace status with typed unresolved-dependency reason/obligation and known 
outcomes; actual Surface term/public eligibility; raw lookup source separately from target and
 continuation.
- Owner-aware IdentityRole semantics and selected member facts under the invariant below; no 
report-only reconstruction after native owner loss.
- Formed Concept witness plus actual argument/default/forwarded source provenance; real 
context-slot Signature proof, without a fake callable result or Unit.
- Ordered family/all then selected/local Requirement facts with actual primary/selected owner,
 captured environment, condition root and clause origin. Selection must not invent a 
positional family rebind.
- Actual creation target-scope attachments in outer-to-inner order, and target-name 
attachments, with real module references, owner paths and origins.

If native checking has already lost an owner, reference context, argument origin or query 
root, adding a JSON field alone cannot restore parity. The appropriate same-session producer 
hook must be demonstrated. Missing facts yield explicit unsupported/unavailable behavior, 
never a generic specialized-class substitute or guessed success. Structural type/expression 
references may legitimately reach lexical helpers/captured bindings beyond world inventory; 
import must not demand impossible membership-only proof of every checked link.

### IdentityRole owner retention and serialization invariant

The confirmed native owner-loss probe selected the same named field through distinct R1 and R2
 identity owners and obtained the same BoundField with role_owner absent, even though the 
reference consumer distinguishes those owners. This is an earlier semantic evidence loss, not 
just a missing JSON property. The field/result schema type alone cannot recover which owner 
was selected.

The source contract constructs `T.IdentityRole` as a role constraint retaining the exact T 
reference, including an actual resource, resource-kind input or dependent target formal. It 
does not mean an unowned nominal marker named IdentityRole. A successful native member 
operation must retain an owner-aware semantic term/fact, conceptually `IdentityRole(owner=T)`,
 whose key includes the actual canonical owner and selected context. Alias, optional, nominal 
identity-carrier and trait/interface forwarding cannot replace T with a generic resource kind 
or only the final row/type. Pending T remains a real dependent owner with its obligation; it 

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection8

### TransportSection8Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/native_facts_are_prerequisites_not_serializer_repair_2.gyld.py)*

is not a completed resource.

Checking a value against `T.IdentityRole` checks the actual field's **role owner** against T 
(or the existing resource-kind wildcard) and requires an identity-typed carrier, retaining the
 existing dependent-owner behavior. The carrier's target is a separate reference: a field 
selected through First can have type `identity[Other]`, satisfy First.IdentityRole, and yield 
Other from `IdentityRoleTarget`. That constructor extracts the actual type argument of the 
checked identity carrier, not the role owner. Optional identity carriers and nominal wrappers 
preserve both facts; neither can be guessed from a field name, path or resource-row shape. 
This distinction follows `garns/frontend/templates.py:97–111,471–487`, not a new language 
policy. Distinct role owners sharing one row are not interchangeable; aliases/diamonds 
reaching the same selected owner deduplicate.

A completed field selection then records a typed same-session fact `{receiver, raw_source, 
canonical_field, role_owner, result_type, selected_environment}`. The canonical_field is the 
actual selected row/resource-owned Field; role_owner is the actual resource/relation selected 
by the owner-aware operation, not its schema type or the caller. The fact is keyed by the 
actual member operation/context, so the serializer never independently enumerates a row and 
infers ownership. The native semantic key preserves owner before canonical result-type 
projection. Required facts must also cover implicit R.key and cross-owner generic rows.

Publication turns canonical_field into the ordinary Field reference, role_owner into its real 
declaration reference, and their pair into the canonical contextual facade. Per-use 
argument/binding observations use semantic_reference occurrence records, not a second 
contextual pair. Name/lookup targets select that reference; result_type remains the actual 
field type. Any exposed role-constraint declaration retains its actual kind/reference identity
 from the owner-aware producer; it is not relabeled as Type, Resource or a fabricated argument
 list. Import validates the resulting category, pair, canonical-domain and semantic-reference 
links; it does not rerun IdentityRole matching or prove native compiler correctness.

This is a specified producer prerequisite, not a claim that current native code already 
implements every owner-aware path. Acceptance must demonstrate two distinct owners with 
identical row/type, aliases to one owner, constrained generic target formals, optional/nominal
 carriers, IdentityRoleTarget extraction, and imported contextual lookup identity. If an 
earlier native operation drops owner, fix that operation and its shared fact/key **before** 
serialization; adding a field to report JSON is not an acceptable substitute. The prospective 
owner-aware term may be an internal tagged term or equivalent typed retained fact, but its 
observable owner invariant and serialization path above are mandatory and do not depend on 
that internal implementation choice.

### Anonymous query rows use existing type/field records

A checked anonymous/projected row is represented by an actual canonical synthetic Type/record 
declaration and its ordered canonical Field declarations using existing 
TypeDetails/FieldDetails and declared_type links. Its name/kind, field labels, result types, 
scope/binder identity and origins come from the native QueryFact/JoinFact/result-type 
producers; the graph does not invent a named source record, infer fields from display text or 
erase nominal declared rows. List/optional/carrier applications refer to that actual row 
declaration through existing arguments and carrier links. Query aliases and implicit-field 
locals use existing Local Field declarations with actual binder scope/name occurrence 

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection8

**Cites:** TransportContract, TransportAcceptance

### TransportSection8Part3

*SourcePassage · [Gyld source](../../current/capture/contracts/native_facts_are_prerequisites_not_serializer_repair_2.gyld.py)*

identity, not template formals or inventory members. If per-use observations vary, 
semantic_reference supplies occurrence views of the same semantic row/actuals.

This fixes the representation choice without claiming producer completeness. The native 
producer must supply a finite typed field/type graph and source provenance; graph import 
checks those categories, ordering, local-owner and normalized-reference links without 
evaluating projection/join expressions or reconstructing a query. Actual anonymous-row, 
renamed/duplicate-label, key-lineage, nested carrier, query-alias and shadowed-local tests are
 implementation gates. Missing such facts is P (producer/consumer wiring), not authority to 
introduce an opaque row payload or fake generic view.

**part:** 3

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection8

### TransportSection3Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/one_wire_proposal_and_unchanged_existing_routes.gyld.py)*

## One wire proposal and unchanged existing routes

Use one coordinated **unreleased v2** schema. Do not publish two incompatible formats called 
v2. Tags are allocated only after this shape is settled; existing numbers are not reused. If a
 v2 release intervenes, these deltas require the next supported version.

| Record | Proposed delta | Why existing fields are insufficient |
| --- | --- | --- |
| FieldDetails | Nullable `default_expressions` and `policy_expressions` sequence NodeRefs | 
Proposed unreleased additions: the pinned authored baseline has only declared_type. These 
links associate ordered expression roots with a field; absent means no routines. Parameter 
defaults have at most one root and no policy roots. |
| DeclarationRecord | New relation view arm with RelationDetails below | Source/View are 
generic public Declarations, but need explicit checked row/key/query/forwarding links. 
ResourceDetails would change their public class/contract. |
| DeclarationRecord | Nullable paired `referent`, `role_owner` | Owner, component_view, 
alias_target, source origin and bindings cannot distinguish canonical Row.id from Items.id 
without false ownership or substitution. |
| DeclarationRecord | Nullable `semantic_reference` to a canonical same-kind/view declaration 
| Nested argument occurrences can share semantic identity while exposing different 
argument/binding origins. Canonical-only links cannot carry those observations. |
| ComponentViewRecord | Role `surface_projection`; nullable `projection_of` and inline 
`projection_members` | Canonical membership cannot express a distinct non-owning public-
contract projection. |
| ComponentViewRecord | Required `member_lookup_status: complete | pending` | Finite name rows
 cannot distinguish a genuine miss from an unresolved arbitrary unknown name while keeping the
 terminal definition inspectable. |
| LookupRecord | Outcome `absent` | Known Surface exclusion can be ordinary absence or a 
private error. Root-keyed rows must record that distinction without assuming it is invariant 
across access contexts or overloading pending. |

**Unwired requirements, target attachments, literal observations, scalar actual declaration 
wrappers and the basic ConceptApplication arm do not themselves require new fields.** Existing
 RequirementRecord, TargetAttachmentRecord, Declaration argument/binding sequences, 
ConceptExpressionDetails and nullable Expression.result_type must be used first. The two 
FieldDetails routine links above are proposed unreleased additions relative to the pinned 
authored schema, not an already committed wire route; no further routine field is selected. 
The semantic_reference field is justified by the nested Box probe below and introduces no new 
NodeTag or untyped reference blob.

RelationDetails has:

| Field | Contract |
| --- | --- |
| declared_row | Required Declaration reference to the exact checked nominal/constrained row 
and captured context. |
| key_paths | Ordered **nonempty list** of unique NamePaths; each path has nonempty 
components. |
| query | Null for Source; actual checked shared-arena Expression root required for View. |
| forwarded_fields | Required sequence of contextual field references in checked canonical 

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection3

**Cites:** TransportContract, TransportAcceptance

### TransportSection3Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/one_wire_proposal_and_unchanged_existing_routes.gyld.py)*

row-field order. |

Source/View retain generic Python Declaration class and their real kind. They gain no public 
row_type, fields, identity_paths or Resource API through this private payload. Targets retain 
ResourceDetails and Resource class. No source declaration is relabeled to fit a convenient 
facet.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection3

### TransportSection4Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/ownership_canonical_members_and_contextual_reference.gyld.py)*

## Ownership, canonical members and contextual references

Retain the accepted distinctions between source-definition descriptor, canonical created 
component, selected body view and public declaration facade. A primary facade owns its exact 
created body; an owned-base facade belongs to that same canonical component and owns its 
selected base body. A member's owner is the **immediate enclosing declaration facade**, not 
blindly the primary creation. The separate component_view identifies the selected 
interpretation. Shared edges never reparent a provider. Real definition namespaces have no 
fabricated creation. Owned creations can be declared in an actual definition namespace; their 
checked primary facade still belongs to that exact declaring facade.

Every Source/View/Target namespace uses a definition-role ComponentView whose facade is that 
bound relation/resource declaration, with its actual enclosing declaration owner and separate 
context-independent source descriptor. `component=null` fabricates no new creation. Its 
ordinary physical members retain actual owners. Field namespace lookup uses the checked 
contextual references below, not a fast path that returns canonical fields.

For a role owner O, define its canonical selectable-field domain from **two explicit 
structural inputs**:

1. Fields of its exact declared row/carrier/data-namespace links, preserving that nominal 
row's identity and checked field order.
2. Actual canonical Field declarations physically owned by O and recorded as ordinary members 
of O's namespace. This includes the real identity-clause key of a rowless extern resource. 
Such a field may have O, rather than a record, as its owner.

Source/View use the applicable checked row-field domain. Targets include their applicable row 
fields and actual resource-owned fields. Native member-selection facts establish the precise 
domain and any precedence/collision outcome; import follows explicit links and never selects a
 winner. All real non-field namespace members, such as a supported resource catalogue, remain 
ordinary checked members, not field facades. Their admission is separately assessed in the 
coverage matrix.

**ResourceDetails.fields remains exactly the canonical sequence returned by Resource.fields.**
 It can be empty while the namespace has the implicit key. Do not insert that key into 
Resource.fields or invent a row to make domain derivation convenient. Conversely, a resource-
owned key must not disappear merely because no row links exist. The ordinary namespace members
 and owner/member inverse checks provide its structural evidence; the complete contextual 
index must cover it. Deleting a retained canonical member's membership is malformed. Deleting 
all canonical source inputs and every corresponding record is compiler-fact forgery, not a 
source-completeness claim import can prove independently.

For paired contextual records:

- kind is Field and view is Field. Referent is an ordinary noncontextual canonical Field, 
owned by its actual record/type namespace **or actual resource namespace**, as proven by the 
key case. Self/chained/contextual referents are forbidden.
- role_owner is the exact bound Source/View relation or Target resource selected by the real 
member operation. It may have different bindings/instance from the referent's owner. No 
relation payload is attached to a Target.

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection4

**Cites:** TransportContract, TransportAcceptance

### TransportSection4Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/ownership_canonical_members_and_contextual_reference_2.gyld.py)*

- The contextual record has no physical owner or component_view and owns no members. 
Alias/constant payloads are null. It owns no default_expressions or policy_expressions; 
absence or an explicitly permitted canonical empty sequence is allowed, never copied nonempty 
roots.
- Public name/path/origin/declared_type/bindings/arguments/requirements/attachments and 
routine observations delegate to the canonical referent. This is **public metadata equality**,
 not equality of the facade's empty owned-routine payload. A convenience default_expression 
getter follows referent before consulting routines.
- Its origin is the canonical field's actual origin: a row field for Row.id, the actual 
identity clause for implicit R.key. Query/use-site syntax retains its own span separately.
- Its semantic identity is `(contextual_field, referent semantic identity, role_owner semantic
 identity)`, excluding coordinates, path spelling, traversal indices and report JSON. Repeated
 routes share it; different selected owners do not.

Build a reverse index over **all** paired records, including unused ones. There is exactly one
 pair per field in O's complete canonical selectable-field domain and no extras. Source/View 
forwarded_fields equals the ordered index result for its declared row. Target namespace fields
 use the same index over its full selectable-field domain while Resource.fields remains 
independent. Missing key mapping plus missing key lookup still fails against the retained 
canonical resource-owned member. Facades never enter TypeDetails.fields, ordinary 
ComponentView.members or World.declarations. Canonical resource-owned members remain ordinary 
members; whether they enter World inventory follows the established inventory contract, not 
their availability through lookup.

A suffix after a contextual field follows its canonical declared_type/carrier links with the 
original root access. Context is not sticky: Items.detail.value returns ordinary Detail.value 
unless that later operation itself selects another contextual namespace. Owner/referent/alias-
carrier walks use identity guards; field/query/reference cycles remain links and finite 
supplied paths terminate without recursive copying. Native illegal dependency cycles remain 
native errors.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** TransportSection4

**Cites:** TransportContract, TransportAcceptance

### TransportSection11Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/supersession_and_required_review_package.gyld.py)*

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

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection11

### TransportSection11Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/supersession_and_required_review_package.gyld.py)*

**Wire design versus implementation:** semantic_reference, contextual domains, 
status/projection/absent behavior and owner-aware serialization are specified here. Complete 
bound-argument provenance, every native IdentityRole path, anonymous/query rows and per-kind 
admission remain implementation proof obligations under those shapes, not claims of current 
completeness. A producer failure cannot be hidden by claiming the format is sufficient. Both 
replacement reviews must return GO before implementation resumes; the user has authorized 
proceeding autonomously after that gate. Source review, full acceptance gates and production 
cutover remain required; no additional user confirmation is required merely to start the 
already-authorized post-GO implementation.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection11

### TransportSection6Part1

*SourcePassage · [Gyld source](../../current/capture/contracts/surface_projection_with_one_complete_rule_set.gyld.py)*

## Surface projection, with one complete rule set

Add surface_projection role with projection_of and projection_members. Projection_of points to
 an actual **nonprojection** eligible module namespace V. Component/definition/bindings 
reflect V's real selected context, including no component for an uncreated definition. Its 
distinct module facade P has its own component_view, no physical owner, and actual Surface 
metadata. No creation, application, owner reassignment or alias trick is introduced.

P has `members=[]`, `edges=[]`, `lexical_scopes=[]`. Its borrowed projection_members is an 
inline list `{name,public_sources}`. It has exactly one entry for **every known canonical 
member name** of V, excluding lexical names and intrinsic Surface, including 
private/unmarked/formal names with an empty public_sources list. Sources are raw canonical 
candidates before dereference. Public eligibility is captured by the native Surface operation;
 no import visibility inference or grouping by target identity is allowed.

Each known partition name requires a root-keyed lookup row, even when public_sources is empty.
 This redesign replaces the old inline excluded_outcome/excluded_sources proposal and the 
competing no-row/E_MEMBER rules with the explicit absent row above. Thus known private C can 
be inaccessible while another known exclusion is absent; root-sensitive outcomes stay on 
existing root-keyed records. Missing partition entries fail equality with V's structurally 
derived known domain; missing rows fail row closure. Joint deletion of a public entry and row 
cannot evade the retained canonical domain. Changing checked eligibility plus outcomes 
consistently is semantic fact forgery, not independent source correctness import claims to 
authenticate.

An eligible canonical module contributes intrinsic Surface with its actual found or 
unavailable outcome. Available P.Surface returns P with the same projection continuation; 
projection_of cannot point to a projection, so this is an observation cycle, not an ownership 
chain. Unsupported specialization-family Surface remains unavailable with real source 
E_FAMILY_SURFACE diagnostics; no selected body/common interface is fabricated. Unsupported 
kinds do not acquire this intrinsic.

Projection lookup uses member mode, no lexical fallback, the original root access and its 
checked public restriction. Found members retain canonical identity and continue in their 
canonical namespace; projection is not sticky on Row.id or a later module. A later explicit 
eligible Surface request establishes that later projection. Projecting a relation owner does 
not create a second contextual role owner.

| Surface case | Required result |
| --- | --- |
| Data and available Data.Surface | Distinct facade identities; same actual selected 
definition/environment/created anchor. |
| Data.Row and Data.Surface.Row; Row.id | Same canonical declarations, owners and field 
identities. |
| Empty complete namespace | Real projection, empty known partition, intrinsic self-Surface; 
unknown member is E_MEMBER. |
| Private/unmarked known names | Retained partition entries; required checked 
absent/inaccessible/other negative row, no success from excluded sources. |
| Public formal T | Its raw formal is eligible; target is actual bound or dependent 
descriptor, no invented substitution. |

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection6

### TransportSection6Part2

*SourcePassage · [Gyld source](../../current/capture/contracts/surface_projection_with_one_complete_rule_set_2.gyld.py)*

| Public alias A to excluded T | A's raw alias is eligible; target T follows real links. T's 
own direct outcome is independent. |
| Public/unmarked ordinary alias versus private alias to public Row | Preserve each raw name 
and actual eligibility; a public target does not publicize its alias. |
| Ordinary generic definition | Inspect only the actual declared contract; no default 
application or creation is invented. |
| Specialization family without implicit common Surface | Explicit unavailable inspection; 
source E_FAMILY_SURFACE retained. |
| Left and Left.Surface pending universe | Both terminals succeed; known C stays private; 
unknown T/Future both unsupported pending-tail queries. |

Projection identity is `(surface_projection, underlying semantic view identity)`. It excludes 
coordinates and observed payload contents. Borrowed candidates retain owners; projection 
links/members/lookups never expand World.declarations inventory. No projection membership edge
 is added. Existing canonical inventory order/deduplication is exact. In particular, old 
inventory recursion includes record/trait/context/value_type, not automatically Signature or 
Enum descendants; their fields/variants can remain available through fields/find without 
invented inventory entries.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** TransportContract, TransportAcceptance

**PartOf:** TransportSection6

### ApiCoverage10

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Governed Target, including rowless extern | Resource class; row_type/fields/identity_paths/constraints/target_name; contextual lookup of row and actual resource-owned fields. | N contextual pair/domain; E existing Resource/Attachment/Field payloads; P real implicit/member facts. Resource.fields may remain empty. |

**api family:** Governed Target, including rowless extern

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage11

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Surface and pending definitions | Distinct projection identity, canonical borrowed members, alias/formal source eligibility, private known outcomes, inspectable terminal and unresolved unknown tail. | N view/status/absent outcome. No fabricated selected specialization or pending edge. |

**api family:** Surface and pending definitions

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage12

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Type/Intent/constrained nominal/Primitive/Enum | `base_type`, `requires`, `fields()`, `identity`, enum-variant lookup, optional/null purpose-specific types. | E existing Type/Field/expression records; P actual facts. Primitive authored base exposure is a contract-based correction to the old adapter's ignored base (Type.base_type promises the declared underlying type), not a claim of exact old getter parity or an incidental operator approval. |

**api family:** Type/Intent/constrained nominal/Primitive/Enum

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage13

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Signature and required context Host | Real Type fields and external method parameters; actual context-slot signature proof; canonical method callee with distinct receiver slots. | E/P existing Type/Callable records. Do not add a callee role overlay based solely on report metadata; old public call callee was canonical. |

**api family:** Signature and required context Host

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage14

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Context/Trait/ValueType/Format | Existing public Type class; actual fields/carrier/constraints/member links. Earlier native producer probes were unsupported; producers are being extended. | E/P, not demonstrated N. Require exact source gates; no generic wrapper substitute. Format declared carrier follows actual API, no codec laws inferred. |

**api family:** Context/Trait/ValueType/Format

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage15

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Record conformance/refinements/rules; use/relationship fields | Preserve actually admitted field/type/reference observations and checked clauses. Current graph plain/header gates reject forms. | E/P until exact route tested. Do not invent missing old public rule APIs; retain/report confirmed old limits separately. |

**api family:** Record conformance/refinements/rules; use/relationship fields

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage6

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Graph roots/worlds/read/write | Same selected worlds/outcomes, stable ordering, one graph per imported/live artifact; production loaded-CST route without reread/reparse/fallback. | E; existing root/graph records. Explicit documents-v2 snapshot smoke exists; no production flip authorized by this design. |

**api family:** Graph roots/worlds/read/write

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage7

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| World.declarations/find | Exact per-world canonical inventory; root-relative initial/member lookup, all base routes, bound/private/recursive suffixes, contextual errors, complete known inputs. | N for status/projection/contextual references; otherwise existing component records. No lexical helper/projection/facade inventory inflation. |

**api family:** World.declarations/find

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage8

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Generic Declaration metadata | `identity`, `kind`, `name`, `path`, `origin`, `arguments`, `bindings`, `alias_target`, `constant_value`, `template_requirements`, `target_scopes`. Scalar actuals currently exposed as bare Values in native views. | E/P; existing Declaration/Constant/binding sequences. No catchall generic success for unsupported kinds. |

**api family:** Generic Declaration metadata

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage9

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage.gyld.py)*

| Source/View | Generic Declaration class with exact checked row/key/query/private forwarding metadata. | N relation arm + contextual pair; P actual successful query/member facts. |

**api family:** Source/View

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage16

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question | `parameters`, `body`, `implementation_kind`; Expression `children`, `syntax`, `syntax_kind`, `result_type`, `callee`, `arguments`, `referenced_declaration`, visitor dispatch and no-value body. | E/P existing Callable/Expression/Field records. Signature/host functions have no invented GARNS body; external-kind correction is explicit. |

**api family:** Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage17

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Recipe/Profile/Workflow/Coordination/Task | Preserve only actually admitted old declarations/semantics and their actual public classes. | E/P or L per source probe; no new workflow/task execution or blanket native-admission bypass. Recipe needs real callable facts. |

**api family:** Recipe/Profile/Workflow/Coordination/Task

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage18

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Concept/ConceptApplication | `condition`, `constant_value`, `concept`, `arguments`, canonical public `identity`, per-use nested `.arguments`/`.bindings`/`.origin`, and visitor dispatch. | N semantic_reference with existing payloads; E/P actual witness/provenance wiring. Settled occurrence contract above; source proof remains mandatory. |

**api family:** Concept/ConceptApplication

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage19

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Template requirements | family/all then selected/local role, expression and clause origin in checking order; current native getter empty. | E/P; existing RequirementRecord and declaration sequence; actual RequirementFact producer available. |

**api family:** Template requirements

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage20

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Creation target_scopes / Resource target_name | Exact actual module references, owner paths/origins, outer-to-inner scopes; creation attachment path currently rejected/getter empty. | E/P; existing TargetAttachmentRecord. No backend/placement interpretation. |

**api family:** Creation target_scopes / Resource target_name

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage21

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Field defaults/policies and locals | `declared_type`, `default_expression`, `default_expressions`, `policy_expressions`, Name.referenced_declaration, local `identity`/`name`/`kind`; ordered roots, parameter default max one/no policies, no fake formal. | N for the two proposed nullable routine-sequence links above, E/P for their producers and existing local Field descriptors. Facades delegate, do not copy roots. |

**api family:** Field defaults/policies and locals

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage22

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Query aliases/implicit fields/anonymous projected rows/joins | Expression `result_type`, `children`, `syntax`, Name.referenced_declaration, actual row `fields()`/Field.declared_type and binder identity. | E/P; existing Type/Field/expression records plus occurrence references as specified above. Query execution/report JSON is not a wire substitute. |

**api family:** Query aliases/implicit fields/anonymous projected rows/joins

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage23

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations | Actual old generic Declaration class where applicable, complete real native checking, named namespace/member routes if actually supported. | E/P or L per kind. Only demonstrated RepresentationCatalogue terminal route exists; Source/View and ContextAlias are not generic fallback cases. |

**api family:** Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage24

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| ContextAlias/identity-carrier/IdentityRole | Exact `identity`, selected `referenced_declaration`/lookup target, and forwarding/owner context; no descriptor chosen by name. | P/E; mandatory owner-aware semantic term/fact and serialization invariant above. No recovery by serializer guessing. |

**api family:** ContextAlias/identity-carrier/IdentityRole

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### ApiCoverage25

*Requirement · [Gyld source](../../current/capture/requirements/api_coverage_2.gyld.py)*

| Literal and scalar values | Decimal/bool/text/null payloads, observed optional result refs, raw literal versus typed constant APIs, semantic value versus occurrence identity. | E/P; accepted value arms, nullable result link and declaration records. No decimal/null template constants or float conversion. |

**api family:** Literal and scalar values

**status:** required observation and N/E/P/L/U coverage classification; work in flight is not acceptance

**Cites:** PublicGraphAbcs, TransportContract

### CompleteVsPassed

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

A successful partial check is not complete analysis. Pending obligations and coverage status remain separate, with existing CLI/report semantics and no fabricated empty success.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** ProductReadme, PhaseThree

**Supports:** NativeCompletion

### ExactValues

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

Preserve arbitrary-size integers exactly. Graph typed integer payloads remain decimal strings; report JSON numbers use the approved arbitrary_precision feature. Literal observations and semantic constant identity remain distinct.

**status:** source-backed requirement; satisfaction not asserted

**Supports:** NativeCompletion

**Cites:** ExactNumbers, TransportContract

### GoldenProduct

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

Migrate all 22 existing graph JSON snapshots to actual current-format production output, preserving source programs, root outcomes, identity/sharing and stable order. A changed semantic result needs contract evidence. No parallel v1 corpus.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** TransportContract, PhaseThree

**Supports:** NativeCompletion

### LoadedCst

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

from_documents consumes already loaded validated CST snapshots; resolve_garns loads once. Native failure does not trigger source reopen/reparse or a second semantic resolver.

**status:** source-backed requirement; satisfaction not asserted

**Supports:** NativeCompletion

**Cites:** CstContract, TransportContract, PhaseThree

### NativeConsumers

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

Production entry points shall obtain semantic resolution, diagnostics and graph facts from the Rust scheduler. No silent Python semantic fallback. The current source still routes to Python and therefore does not satisfy the target.

**status:** source-backed requirement; satisfaction not asserted

**Supports:** NativeCompletion

**Cites:** OperatorDecisions, PhaseThree

### NativeFacts

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

Retain actual owner, binding/use provenance, query roots, requirements and attachments in same-session checked facts before publication. Serializer/importer cannot reconstruct missing meaning from report text.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** TransportContract

**Supports:** NativeCompletion

### OneFormat

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

One current graph format only; reject other versions before linking; remove compatibility readers/producers/downgrades. Preserve root/library/scalar semantics and do not invent worlds to encode them.

**status:** source-backed requirement; satisfaction not asserted

**Supports:** NativeCompletion

**Cites:** TransportAuthority, TransportContract, TransportAcceptance

### OutputAndPending

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

D-32(a) requires existing public graph contracts plus explicit generic dependencies: pending applications, symbolic inputs/bindings, origins and dependent declarations. Narrowing to namespace-only pending needs an explicit scope decision, not a reviewer preference.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** OperatorDecisions, PhaseThree

**Supports:** NativeCompletion

### Privacy

*Requirement · [Gyld source](../../current/capture/requirements/application.gyld.py)*

Access and candidate selection retain proper scope and caller permissions. Shared alias success cannot grant private access; failed access cannot poison an authorised caller. Import validates structure, not source/compiler truth.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** SchedulerPhaseTwo, TransportContract

**Supports:** NativeCompletion

### Identity

*Requirement · [Gyld source](../../current/capture/requirements/application_2.gyld.py)*

Portable identity and ordering exclude incidental allocation/traversal history and source coordinates. Semantic identity differs from occurrence identity; owner, role owner, carrier target and provider context are not interchangeable.

**status:** source-backed requirement; satisfaction not asserted

**Cites:** TransportContract, GreenfieldProposal

**Supports:** NativeCompletion

### CausalTC01

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C01 | `uses.rs:676-695` | rejection-permission code set, 17 codes (Substitution::can_reject) | P3-013 |

**source row id:** T-C01

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC02

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C02 | `guard_uses.rs:111-130` | copy of the 17-code set (is_primary_guard_failure) | P3-013 |

**source row id:** T-C02

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC03

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C03 | `guard_uses.rs:103` | call-site E_TEMPLATE_REQUIREMENT counts as a primary guard failure | P3-013 |

**source row id:** T-C03

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC04

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C04 | `specializations.rs:791-800` | 5 admission codes reject a captured candidate; a default's failure stays hard | P3-013 |

**source row id:** T-C04

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC05

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C05 | `matching.rs:203` | E_FAMILY_SIGNATURE is a deduction non-match | P3-013 |

**source row id:** T-C05

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC06

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C06 | `capture_patterns.rs:93` | E_FAMILY_SIGNATURE is a capture-proof non-match (type facet) | P3-013 |

**source row id:** T-C06

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC07

*Requirement · [Gyld source](../../current/capture/requirements/causal_c.gyld.py)*

| T-C07 | `admission.rs:181` | E_MEMBER is a soft structural non-match | P3-013 |

**source row id:** T-C07

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC08

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C08 | `admission.rs:192` | E_CONSTRAINT is a soft structural non-match | P3-013 |

**source row id:** T-C08

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC09

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C09 | `reference_uses.rs:558-565` | 5 always-hard codes take closed evidence | P3-013 |

**source row id:** T-C09

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC10

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C10 | `source_binding.rs:251-257` | code selects kind, type or value evidence for a binding failure | P3-013 |

**source row id:** T-C10

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC11

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C11 | `source_binding.rs:532-541` | code selects kind, type or value evidence for an admission failure | P3-013 |

**source row id:** T-C11

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC12

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C12 | `index_uses.rs:107-118` | code selects index-type, receiver-type or shape evidence | P3-013 |

**source row id:** T-C12

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC13

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C13 | `pack_builtin_uses.rs:90-91` | E_ARITY selects shape evidence | P3-013 |

**source row id:** T-C13

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC14

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_2.gyld.py)*

| T-C14 | `source_binding.rs:418-423` | E_ARITY selects length evidence | P3-013 |

**source row id:** T-C14

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC15

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C15 | `source_binding.rs:278-279` | message match 'empty list requires expected element type' | P3-013 |

**source row id:** T-C15

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC16

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C16 | `failed_uses.rs:31-32` | message match 'empty list requires expected element type' | P3-013 |

**source row id:** T-C16

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC17

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C17 | `failed_uses.rs:143-145` | message match 'empty list requires expected element type' | P3-013 |

**source row id:** T-C17

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC18

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C18 | `failed_uses.rs:161-163` | message match 'empty list requires expected element type' | P3-013 |

**source row id:** T-C18

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC19

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C19 | `specializations.rs:313-314` | message match defers a dependent empty list | P3-013 |

**source row id:** T-C19

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC20

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C20 | `resolve.rs:523-524` | message match defers a dependent empty list | P3-013 |

**source row id:** T-C20

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC21

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_3.gyld.py)*

| T-C21 | `specializations.rs:323` | E_ARGUMENT_KIND is rewritten to E_SPECIALIZATION_KIND | P3-013 |

**source row id:** T-C21

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC22

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C22 | `source_binding.rs:278` | E_CONSTANT_INVALID_VALUE is rewritten to E_PACK_ELEMENT_UNTYPED (same site as the message match) | P3-013 |

**source row id:** T-C22

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC23

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C23 | `guard_proofs.rs:156` | a cached guard failure must match the diagnostic's code and source | to assign |

**source row id:** T-C23

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC24

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C24 | `conditions.rs:128` | evaluator Dependent makes a condition pending | to assign |

**source row id:** T-C24

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC25

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C25 | `constants.rs:102` | evaluator Dependent defers a constant | to assign |

**source row id:** T-C25

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC26

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C26 | `guard_uses.rs:228` | evaluator Dependent makes a guard pending | to assign |

**source row id:** T-C26

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC27

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C27 | `reference_uses.rs:96` | E_CONSTANT_UNSUPPORTED maps to evaluator Unsupported | to assign |

**source row id:** T-C27

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC28

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_4.gyld.py)*

| T-C28 | `reference_uses.rs:883` | evaluator Dependent keeps the failure's proof | to assign |

**source row id:** T-C28

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC29

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_5.gyld.py)*

| T-C29 | `reference_uses.rs:891` | evaluator Unsupported versus token-dependent failure | to assign |

**source row id:** T-C29

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC30

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_5.gyld.py)*

| T-C30 | `value_uses.rs:357-358` | Dependent, or a token-dependent non-Unsupported failure, triggers validity checking | to assign |

**source row id:** T-C30

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC31

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_5.gyld.py)*

| T-C31 | `value_uses.rs:371-372` | Unsupported or an independent failure stays the result | to assign |

**source row id:** T-C31

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC32

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_5.gyld.py)*

| T-C32 | `value_uses.rs:378` | same-code check merges the validity proof | to assign |

**source row id:** T-C32

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTC33

*Requirement · [Gyld source](../../current/capture/requirements/causal_c_5.gyld.py)*

| T-C33 | `value_uses.rs:408` | evaluator Dependent defers a value use | to assign |

**source row id:** T-C33

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL001

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L001 | P3-001 | 3 | F1: a provably inapplicable candidate must not soften an independent E_MEMBER |

**source row id:** T-L001

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL002

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L002 | P3-003 | 2 | F3: a fixed family-signature decision is type evidence, not value evidence |

**source row id:** T-L002

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL003

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L003 | P3-004 | 3 | No candidates, one rejection, several rejections, one viable, several viable with a unique winner, ambiguity, no implementation |

**source row id:** T-L003

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL004

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L004 | P3-005 | 3 | Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type or signature versus varying value |

**source row id:** T-L004

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL005

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L005 | P3-006 | 3 | Adding, removing or reordering an inapplicable candidate, or replacing an unused argument, changes no unrelated hard or soft classification |

**source row id:** T-L005

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL006

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L006 | P3-007 | 3 | Written scalar or default versus formed captured element; empty, one and many-element packs; shared tails; nested constructor captures |

**source row id:** T-L006

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL007

*Requirement · [Gyld source](../../current/capture/requirements/causal_l.gyld.py)*

| T-L007 | P3-008 | 3 | Non-deduced success, mismatch, pending and hard body failure; deferred applications, expansions, family completion and indexing rechecked when concrete |

**source row id:** T-L007

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL064

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L064 | P3-116 | 6 | H2 worked row: M[module G[type T]] with W[module G[type T, type U]] is E_FAMILY_SIGNATURE (nested, reversed). |

**source row id:** T-L064

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL065

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L065 | P3-117 | 6 | H2 worked row: M[module G[type T, type U]] with W[module G[type T]] is E_FAMILY_SIGNATURE (nested, reversed). |

**source row id:** T-L065

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL066

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L066 | P3-121 | 6 | Completion with pending M[Xs...] waits for the length, then completes and checks arity. |

**source row id:** T-L066

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL067

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L067 | P3-122 | 6 | Body M[Text, Text] against module M[type T] is E_ARITY even when the supplied family accepts it. |

**source row id:** T-L067

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL068

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L068 | P3-123 | 6 | H2 ordering: Box selects specialize[module N[type T]]; Tuple selects the more specific N[...Xs] candidate. |

**source row id:** T-L068

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL069

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L069 | P3-124 | 6 | H2 ordering: two equivalent family-pattern signatures tie with E_SPECIALIZATION_AMBIGUOUS. |

**source row id:** T-L069

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL070

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_10.gyld.py)*

| T-L070 | P3-125 | 3 | Family pattern variable whose signature the family does not satisfy is nonviable, with retained rejection evidence. |

**source row id:** T-L070

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL071

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L071 | P3-127 | 6 | structural surface checks with family-kinded requirements use the satisfies relation. |

**source row id:** T-L071

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL072

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L072 | P3-129 | 6 | D8 intent consumption: a non-satisfying pack element gives E_CONSTRAINT exactly as the scalar. |

**source row id:** T-L072

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL073

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L073 | P3-130 | 6 | D8 fail-closed: unsupported constraint on a consumed element is hard E_CONSTANT_UNSUPPORTED, never the base scalar type. |

**source row id:** T-L073

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL074

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L074 | P3-131 | 6 | Untyped empty list as a pack element is E_PACK_ELEMENT_UNTYPED. |

**source row id:** T-L074

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL075

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L075 | P3-139 | 6 | E_PACK_MULTIPLE: a second pack in a primary or family-formal header, with a note for the first |

**source row id:** T-L075

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL076

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L076 | P3-145 | 6 | E_PACK_EXPANSION_CONTEXT: expansion inside a bracket whose receiver is an indexable value |

**source row id:** T-L076

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL077

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_11.gyld.py)*

| T-L077 | P3-147 | 6 | E_PACK_LENGTH_MISMATCH: packs zipped in one pattern have different concrete lengths |

**source row id:** T-L077

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL078

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L078 | P3-148 | 6 | E_PACK_ELEMENT_RUNTIME: pack element needing runtime (call step, runtime list or catalogue, non-constant index) |

**source row id:** T-L078

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL079

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L079 | P3-150 | 6 | E_PACK_INDEX: non-Integer, negative or out-of-range index in ...[I] or pack_element |

**source row id:** T-L079

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL080

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L080 | P3-151 | 6 | E_INDEX_EMPTY: empty brackets on an indexable value |

**source row id:** T-L080

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL081

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L081 | P3-152 | 3 | E_NO_SPECIALIZATION is reused with retained rejection evidence |

**source row id:** T-L081

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL082

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L082 | P3-160 | 6 | Expansion inside an index bracket (xs[Args...]) gives E_PACK_EXPANSION_CONTEXT |

**source row id:** T-L082

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL083

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L083 | P3-162 | 6 | Compile-time scope: template arguments and pack elements never run runtime code |

**source row id:** T-L083

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL084

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_12.gyld.py)*

| T-L084 | P3-163 | 6 | No arbitrary intent-predicate evaluation: unsupported constraints on pack consumption fail closed like scalars |

**source row id:** T-L084

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL085

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L085 | P3-164 | 3 | Errors in explicitly written arguments stay hard, never candidate rejection |

**source row id:** T-L085

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL086

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L086 | P3-165 | 3 | Only argument-dependent failures in immediate substitution reject a candidate |

**source row id:** T-L086

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL087

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L087 | P3-166 | 3 | Selected-body errors are a hard barrier; no fallback to the primary or another candidate |

**source row id:** T-L087

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL088

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L088 | P3-167 | 3 | Ambiguity, cycles and budget exhaustion inside candidate substitution stay hard, never mismatches |

**source row id:** T-L088

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL089

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L089 | P3-168 | 3 | Seam: the selection record keeps guard rejections before ranking and ranks by pattern only |

**source row id:** T-L089

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL090

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L090 | P3-175 | 6 | Typed unpacking: type, Integer, Boolean, Text and module patterns each consume only their kind |

**source row id:** T-L090

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL091

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_13.gyld.py)*

| T-L091 | P3-178 | 6 | Dependent value elements stay pending, then become concrete values when bound |

**source row id:** T-L091

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL092

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L092 | P3-180 | 6 | Forwarding nonempty and empty packs through alias-mediated applications |

**source row id:** T-L092

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL093

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L093 | P3-182 | 6 | Pairs odd-length and wrong-kind inputs have no viable specialization |

**source row id:** T-L093

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL094

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L094 | P3-183 | 6 | Alternative accepting patterns take inputs another Pairs pattern rejects |

**source row id:** T-L094

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL095

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L095 | P3-184 | 6 | Selected-body failure controls: errors inside a selected Pairs body are hard |

**source row id:** T-L095

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL096

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L096 | P3-187 | 6 | Repeated pack captures must bind equal sequences |

**source row id:** T-L096

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL097

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L097 | P3-188 | 6 | Overlapping patterns order by sequence subsumption; equivalent viable patterns are ambiguous |

**source row id:** T-L097

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL098

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_14.gyld.py)*

| T-L098 | P3-191 | 3 | Seam: ordering ranks only guard-filtered candidates, by pattern subsumption alone |

**source row id:** T-L098

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL099

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L099 | P3-192 | 6 | Dependent mismatch before or after an independent invalid explicit element stays hard |

**source row id:** T-L099

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL100

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L100 | P3-193 | 3 | Dependent mismatch before or after an independent invalid default stays hard |

**source row id:** T-L100

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL101

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L101 | P3-194 | 3 | No leaked captures, applied definitions or references after candidate rejection |

**source row id:** T-L101

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL102

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L102 | P3-197 | 6 | Shared authored-AST immutability across instantiation, matching and rejection |

**source row id:** T-L102

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL103

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L103 | P3-199 | 6 | Positioned E_ARITY with packs: excess, missing fixed prefix, forwarded excess |

**source row id:** T-L103

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL104

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L104 | P3-203 | 6 | Near-scope value shadows outer type, no outer-type fallback; duplicate declarations and inherited/import ambiguities stay positioned errors |

**source row id:** T-L104

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL105

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_15.gyld.py)*

| T-L105 | P3-204 | 6 | Transparent aliases preserve type/value/module/family/component categories; Foo[X] yields its selected category, not AST shape |

**source row id:** T-L105

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL106

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L106 | P3-205 | 6 | Unapplied family and its explicit empty application captured together keep distinct bindings, identity, admissible consuming formals |

**source row id:** T-L106

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL107

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L107 | P3-206 | 3 | Failing concrete nested application in explicit pack is hard despite outer fallback; dependent one pends, rechecks; barriers, budgets preserved |

**source row id:** T-L107

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL108

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L108 | P3-207 | 6 | Untyped versus already-typed empty list: no later candidate retroactively assigns a different canonical element identity |

**source row id:** T-L108

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL109

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L109 | P3-208 | 6 | Defaults: all three FixedPrefix applications plus the wrong-kind second actual |

**source row id:** T-L109

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL110

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L110 | P3-210 | 3 | Same Text element: pattern rejection versus selected-body forwarding rejection outcomes; unsupported intent admission hard, never base scalar |

**source row id:** T-L110

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL111

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L111 | P3-211 | 6 | Audit the complete scalar-versus-captured admission matrix across every admission check. |

**source row id:** T-L111

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL112

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_16.gyld.py)*

| T-L112 | P3-212 | 6 | H1 kind-mismatch diagnostic names the actual family, suggests its empty application, notes the capture site. |

**source row id:** T-L112

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL113

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L113 | P3-213 | 6 | Binding errors certain from declared kinds or arity are reported at the declaration, without any use. |

**source row id:** T-L113

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL114

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L114 | P3-214 | 6 | Form union and optional type expressions as type entities in template-argument positions. |

**source row id:** T-L114

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL115

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L115 | P3-215 | 6 | Runtime call, runtime list and catalogue indexing in a pack element give defined positioned diagnostics. |

**source row id:** T-L115

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL116

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L116 | P3-216 | 6 | Filed per-templatable-kind matrix instead of assuming the category mapping proves H5. |

**source row id:** T-L116

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL117

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L117 | P3-217 | 6 | General pending-to-concrete rechecking of applications, expansions and indices. |

**source row id:** T-L117

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL118

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L118 | P3-218 | 6 | Partial binding and recovery when another expansion or prefix-dependent operand fails. |

**source row id:** T-L118

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL119

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_17.gyld.py)*

| T-L119 | P3-219 | 6 | Explicit coverage of every required pending receiver and default combination. |

**source row id:** T-L119

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL120

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L120 | P3-220 | 6 | Complete declaration-time P0-1 rules, including errors in programs with no create or use. |

**source row id:** T-L120

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL121

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L121 | P3-221 | 6 | Audit the seven D4 worked ordering rows, each as a test. |

**source row id:** T-L121

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL122

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L122 | P3-223 | 3 | Complete template-only speculative-state invariants for rejected candidates. |

**source row id:** T-L122

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL123

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L123 | P3-225 | 6 | H2 completion with a pending expansion waits for the length, then completes against the formal. |

**source row id:** T-L123

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL124

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L124 | P3-226 | 3 | Close the causal admission and result-contract seams needed by Phase 3 selection consumers. |

**source row id:** T-L124

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL125

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L125 | P3-228 | 6 | Complete the D5 cross-form result, diagnostic and pending matrix. |

**source row id:** T-L125

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL126

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_18.gyld.py)*

| T-L126 | P3-229 | 6 | All Phase 3 D5 pending rechecks and immediate-substitution cases. |

**source row id:** T-L126

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL127

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L127 | P3-230 | 3 | Pending use-pack recipes for causal expansions, family completion, indices and builtins (Phase 3 seam). |

**source row id:** T-L127

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL128

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L128 | P3-232 | 6 | Type and constraint admission coverage for consumed elements, including intent rules and E_CONSTRAINT. |

**source row id:** T-L128

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL129

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L129 | P3-234 | 6 | D8 fail-closed: an unsupported receiving constraint gives a positioned hard E_CONSTANT_UNSUPPORTED. |

**source row id:** T-L129

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL130

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L130 | P3-238 | 6 | Replay emits the reference's dependent identity for 23 open dependent member results. |

**source row id:** T-L130

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL131

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L131 | P3-239 | 6 | Query 6431: identity projection emits only the selected body's identity bindings. |

**source row id:** T-L131

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL132

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L132 | P3-240 | 6 | Triage the 35 separately retained setup-diagnostic programs against the reference. |

**source row id:** T-L132

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL133

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_19.gyld.py)*

| T-L133 | P3-242 | 3 | Selection record carries guard decisions for guarded candidates (Phase 3 seam). |

**source row id:** T-L133

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL008

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L008 | P3-009 | 3 | Same semantic instance through distinct callers, soft then hard and hard then soft, warm and cold, distinct capture sites, nested contexts |

**source row id:** T-L008

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL009

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L009 | P3-010 | 3 | Selected-body errors, ambiguity, cycles, budget exhaustion and unsupported services stay hard; failed work never becomes a cached success |

**source row id:** T-L009

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL010

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L010 | P3-011 | 2 | F1 containment: the two-candidate F1 variant and its permutation no longer resolve silently |

**source row id:** T-L010

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL011

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L011 | P3-013 | 2 | One definition owns the rejection-code lists, hard codes, code-to-facet selections and the untyped-empty-list condition |

**source row id:** T-L011

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL012

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L012 | P3-014 | 5 | Contextual replay of the record parts accepted at Checkpoint 1 matches the reference |

**source row id:** T-L012

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL013

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L013 | P3-020 | 6 | Ambiguity checking is pairwise among matching candidates only: documented exception bounded by their number |

**source row id:** T-L013

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL014

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_2.gyld.py)*

| T-L014 | P3-034 | 6 | Cycle detection uses instance identity: a request already in progress is a cycle |

**source row id:** T-L014

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL015

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L015 | P3-039 | 6 | A / Args... expands the union pattern A / Args once per element |

**source row id:** T-L015

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL016

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L016 | P3-041 | 6 | Direct expansion Args... with empty, one-element and many-element packs |

**source row id:** T-L016

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL017

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L017 | P3-042 | 6 | Elementwise expansion Box[Args]... with empty, one-element and many-element packs |

**source row id:** T-L017

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL018

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L018 | P3-043 | 6 | Zipped expansion Pair[Ks, Vs]... with empty, one-element and many-element packs |

**source row id:** T-L018

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL019

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L019 | P3-044 | 6 | Concatenation A..., Integer, B... of several expansions in one argument list |

**source row id:** T-L019

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL020

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L020 | P3-045 | 6 | A concrete pack length mismatch in a zip is a hard error |

**source row id:** T-L020

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL021

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_3.gyld.py)*

| T-L021 | P3-046 | 6 | A pending pack length keeps the expansion pending, then it is rechecked after binding |

**source row id:** T-L021

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL022

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L022 | P3-052 | 6 | Receiver dispatch: an indexable value xs[Args...] gives E_PACK_EXPANSION_CONTEXT |

**source row id:** T-L022

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL023

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L023 | P3-053 | 6 | Receiver dispatch: a pending receiver stays pending, then is rechecked after binding |

**source row id:** T-L023

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL024

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L024 | P3-058 | 6 | F[] with a pending receiver stays pending |

**source row id:** T-L024

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL025

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L025 | P3-060 | 6 | D4 row 1: [T, Rest...] vs [T, U] on [A, B] selects [T, U] |

**source row id:** T-L025

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL026

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L026 | P3-061 | 6 | D4 row 2: [T, Rest...] vs [Integer, Rest...] on [Integer, B] selects [Integer, Rest...] |

**source row id:** T-L026

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL027

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L027 | P3-062 | 6 | D4 row 3: [Integer, Rest...] vs [T, U] on [Integer, Text] is ambiguous |

**source row id:** T-L027

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL028

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_4.gyld.py)*

| T-L028 | P3-064 | 6 | D4 row 5: [T, Label, Rest...] vs [T, Rest...] on [A, "x"] selects the longer prefix |

**source row id:** T-L028

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL029

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L029 | P3-065 | 6 | D4 row 6: [Tuple[A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] selects the second |

**source row id:** T-L029

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL030

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L030 | P3-066 | 6 | D4 row 7: [Tuple[Integer, A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] is ambiguous |

**source row id:** T-L030

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL031

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L031 | P3-067 | 6 | Nested sequence patterns F[Box[H, T...]] |

**source row id:** T-L031

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL032

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L032 | P3-068 | 6 | Several specialization packs with independent empty, one and many bindings each |

**source row id:** T-L032

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL033

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L033 | P3-069 | 6 | Same pack variable in two sequences binds only equal sequences |

**source row id:** T-L033

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL034

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L034 | P3-072 | 6 | Repeated pack-variable equality: same length and pairwise-equal identity |

**source row id:** T-L034

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL035

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_5.gyld.py)*

| T-L035 | P3-074 | 6 | Seam for 734: pack_length is an exact IntegerValue usable in value positions |

**source row id:** T-L035

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL036

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L036 | P3-075 | 6 | Args...[I] and pack_element[I, Args...] return the same type, value, family and bound-module elements |

**source row id:** T-L036

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL037

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L037 | P3-076 | 6 | Cross-form tests compare result identity, diagnostics and pending state for every index case |

**source row id:** T-L037

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL038

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L038 | P3-077 | 6 | Box[Args]...[0] indexes the elementwise expansion |

**source row id:** T-L038

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL039

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L039 | P3-078 | 6 | Indexing a zipped multi-pack pattern |

**source row id:** T-L039

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL040

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L040 | P3-079 | 6 | Length mismatch is reported before indexing a zipped pattern |

**source row id:** T-L040

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL041

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L041 | P3-080 | 6 | pack_element[I, Integer, Rest...] over a concatenation |

**source row id:** T-L041

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL042

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_6.gyld.py)*

| T-L042 | P3-082 | 6 | Non-Integer and out-of-range index at an explicit site are hard E_PACK_INDEX |

**source row id:** T-L042

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL043

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L043 | P3-083 | 3 | Index failure inside an immediate substitution makes the candidate nonviable (Phase 3 seam) |

**source row id:** T-L043

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL044

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L044 | P3-086 | 6 | H6 value template argument: first, last and chained index, including pattern value positions |

**source row id:** T-L044

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL045

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L045 | P3-087 | 6 | H6 value template argument: index errors at an explicit site are hard |

**source row id:** T-L045

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL046

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L046 | P3-088 | 3 | H6 value template argument: dependent index error during immediate substitution is nonviable |

**source row id:** T-L046

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL047

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L047 | P3-089 | 6 | H6 value template argument: pending list and pending index stay pending, then resolve |

**source row id:** T-L047

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL048

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L048 | P3-091 | 6 | H6 value template argument: a string receiver is rejected |

**source row id:** T-L048

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL049

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_7.gyld.py)*

| T-L049 | P3-092 | 6 | H6 pack element: first, last and chained index, including pattern positions |

**source row id:** T-L049

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL050

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L050 | P3-093 | 6 | H6 pack element: index errors at an explicit site are hard |

**source row id:** T-L050

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL051

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L051 | P3-094 | 3 | H6 pack element: dependent index error during immediate substitution is nonviable |

**source row id:** T-L051

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL052

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L052 | P3-095 | 6 | H6 pack element: pending list and index stay pending, then resolve |

**source row id:** T-L052

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL053

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L053 | P3-097 | 6 | H6 pack element: runtime list or catalogue receiver gives E_PACK_ELEMENT_RUNTIME; string receiver rejected |

**source row id:** T-L053

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL054

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L054 | P3-099 | 6 | Pending pack never treated as empty: an unknown-length pack keeps every consumer pending. |

**source row id:** T-L054

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL055

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L055 | P3-100 | 6 | Unknown-length expansion arity: excess explicit fixed actuals are hard E_ARITY at declaration; otherwise pending. |

**source row id:** T-L055

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL056

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_8.gyld.py)*

| T-L056 | P3-101 | 6 | Identity: an empty pack ('pack', ()) differs from an omitted or unbound pack formal. |

**source row id:** T-L056

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL057

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L057 | P3-103 | 6 | Scalar Uses[Store] auto-applies; Store forwarded in a pack is hard E_ARGUMENT_KIND; Store[] forwards. |

**source row id:** T-L057

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL058

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L058 | P3-104 | 6 | Hard H1 mismatch message names the family, suggests Store[], and notes the element's capture site. |

**source row id:** T-L058

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL059

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L059 | P3-105 | 3 | Deduction: module M candidate nonviable for captured Store; family-formal candidate selected. |

**source row id:** T-L059

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL060

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L060 | P3-109 | 6 | H2 worked row: module M[type T] with Pair is E_FAMILY_SIGNATURE (extra parameter has no default). |

**source row id:** T-L060

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL061

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L061 | P3-112 | 6 | H2 worked row: module M[...Xs] with Head is E_FAMILY_SIGNATURE (Head rejects M[]). |

**source row id:** T-L061

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL062

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L062 | P3-114 | 6 | H2 worked row: module M[...Xs] with Box is E_FAMILY_SIGNATURE (no pack). |

**source row id:** T-L062

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTL063

*Requirement · [Gyld source](../../current/capture/requirements/causal_l_9.gyld.py)*

| T-L063 | P3-115 | 6 | H2 worked row: module M[target T] with Box is E_FAMILY_SIGNATURE (kind). |

**source row id:** T-L063

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalPrinciple

*Requirement · [Gyld source](../../current/capture/requirements/causal_principle.gyld.py)*

## 1. Principle

Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate (P0-1 rule 1, RustResolver-Phase0-Log.md 161-167; VariadicTemplates-ImplementationPlan-DRAFT.md 847-849). Independent errors, reached selected-body errors, ambiguity, cycles, resource failures and unsupported semantic services keep their hard behavior. Mandatory independent-sibling validation still applies after a dependent failure (VariadicTemplates-DRAFT.md 329-331). Definition-time impossibility from declared kinds, arity or deducibility is an error where written (P0-1 rules 1 and 4). A closed-false guard is an ordinary candidate filter (D-20, operator decision 1 November 2026); selected-body duplicate rule 3 remains selection-time (D-26).

The open question this contract answers is not the principle but the procedure: which operation, which property of an input and which nesting of probes decide hard versus soft, construct by construct (second review P1-1).

## 2. Vocabulary

| Term | Meaning |
|---|---|
| Immediate context | An interface opened for one candidate's substitution (`Substitution::interface`, `uses.rs:633-638`); its token marks causes that may reject that candidate |
| Body barrier | A selected definition body (`Substitution::body`, `uses.rs:639-643`); it hides the caller's token, so failures inside are hard unless a new probe opens its own context |
| Use evidence | The tokens an argument's property depends on, kept per use, never in semantic identity (`uses.rs:42-59`) |
| Facet | Which property of an input a decision read: value, kind, type, validity, shape or member. An implementation vocabulary, not a language axiom |
| Decisive failure | The one failure that justifies a candidate's rejection; earlier successful or unused operands are not part of it |
| Rejection stage | Pattern, admission, non-deduced replay, guard, or the primary requirement |

**status:** accepted principle; caller evidence is separate from semantic identity

**Cites:** CausalContract, ZipAcceptance

### CausalTS01

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S01 | `capture_uses.rs:36` | multiple selected candidates need selection-use recipes | to assign |

**source row id:** T-S01

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS02

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S02 | `capture_uses.rs:87` | selected admission decisions need complete use recipes | to assign |

**source row id:** T-S02

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS03

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S03 | `capture_uses.rs:172` | failed selected admission needs complete use recipes | to assign |

**source row id:** T-S03

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS04

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S04 | `capture_uses.rs:211` | selected structural constraints need admission-use recipes | to assign |

**source row id:** T-S04

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS05

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S05 | `capture_uses.rs:276` | selected successful support guards need exact interface proofs | to assign |

**source row id:** T-S05

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS06

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S06 | `capture_uses.rs:302` | pending selected conditions need symbolic use selection | to assign |

**source row id:** T-S06

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS07

*Requirement · [Gyld source](../../current/capture/requirements/causal_s.gyld.py)*

| T-S07 | `capture_uses.rs:316` | selected admission decisions need complete use recipes | to assign |

**source row id:** T-S07

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS08

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S08 | `capture_patterns.rs:136` | non-deduced selected checks need replay-use recipes | to assign |

**source row id:** T-S08

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS09

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S09 | `argument_uses.rs:181` | application requires a supported formed family | to assign |

**source row id:** T-S09

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS10

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S10 | `argument_uses.rs:241` | pending causal applications need captured argument uses | to assign |

**source row id:** T-S10

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS11

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S11 | `expansion_uses.rs:97` | pending causal expansions need symbolic use packs | to assign |

**source row id:** T-S11

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS12

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S12 | `family_uses.rs:80` | pending family completion needs symbolic use packs | to assign |

**source row id:** T-S12

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS13

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S13 | `pack_index_uses.rs:69` | pending pack indices need symbolic use selection | to assign |

**source row id:** T-S13

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS14

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_2.gyld.py)*

| T-S14 | `pack_builtin_uses.rs:150` | pending pack builtins need symbolic use selection | to assign |

**source row id:** T-S14

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS15

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S15 | `reference_uses.rs:303` | expression probes need causal operand uses | to assign |

**source row id:** T-S15

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS16

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S16 | `reference_uses.rs:341` | runtime calls require semantic expression resolution | to assign |

**source row id:** T-S16

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS17

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S17 | `admission.rs:141` | constraint requires semantic admission (D8 fail-closed) | to assign |

**source row id:** T-S17

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS18

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S18 | `admission.rs:241` | structural member contract requires semantic admission (D8 fail-closed) | to assign |

**source row id:** T-S18

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS19

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S19 | `admission.rs:256` | member requirement needs the condition evaluator | to assign |

**source row id:** T-S19

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS20

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S20 | `binding.rs:215` | constraint requires semantic admission (D8 fail-closed) | to assign |

**source row id:** T-S20

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### CausalTS21

*Requirement · [Gyld source](../../current/capture/requirements/causal_s_3.gyld.py)*

| T-S21 | `capture_uses.rs:34-39` (`capture_recipe`), reached from `argument_uses.rs` `complete_application_use` | primary fallback among several candidates whose receiver or supplied arguments carry evidence: the Stage 2 containment fails closed until slice 1 records the rejection decisions (added at Checkpoint 1 at the request of both Stages 2-4 reviewers, Code P3-1 and State P3-1; D-12 approved 1 November 2026 in G6AU; one added row outside the frozen 186) | P3-011, P3-001 |

**source row id:** T-S21

**status:** accepted ledger obligation; detailed cells and later amendments linked, not silently rewritten

**verification:** not asserted by row presence

**Cites:** CausalContract, CausalCells, SchedulerPhaseTwo, OperatorDecisions, ZipAcceptance

### LanguageD1

*Requirement · [Gyld source](../../current/capture/requirements/language_d1.gyld.py)*

Full source-qualified text is retained in the linked LanguageD1Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source id:** D1

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD1Part1

*SourcePassage · [Gyld source](../../current/capture/requirements/language_d1.gyld.py)*

### D1. Syntax (draft decision 1)

Grammar changes to `garns/grammar.lark` (one strict LALR grammar shared by Python Lark and
the native parser via `table.json`):

Baseline: the accepted square-bracket switch (lane merge `16d477f`). Headers and
applications use `[...]`. Indexing and application share the `bracket_arguments`
postfix, and receiver resolution decides which applies (TEMPLATES.md,
LALR-CST-Contract.md). Changes against that grammar:

```lark
ELLIPSIS: "..."
PACK_INDEX_OPEN: "...["
template_parameter: [KW_PUBLIC] parameter_kind name [":" type_expr] ["=" expr]
                  | [KW_PUBLIC] KW_MODULE name _module_parameter_tail
                  | [KW_PUBLIC] ELLIPSIS name                    -> pack_parameter
bracket_arguments: "[" [template_argument ("," template_argument)*] "]"
?template_argument: type_expr
                  | type_expr ELLIPSIS                           -> pack_expansion
postfix_part: "." name | bracket_arguments | PACK_INDEX_OPEN expr "]" -> pack_index
            | "(" [argument ("," argument)*] ")" | KW_WITHOUT "{" name_list "}"
```

- **Pack formal** `...Name`, last in a `[...]` header: `module Pairs[...Args];`.
- **Expansion** `Pattern...`, only as a complete element of `bracket_arguments`.
  Elsewhere `...` is a parse error: call arguments, list literals, record bodies,
  expressions. The pattern is the whole argument, so `A | Args...` expands the union
  pattern `A | Args`.
- **Pack indexing** `Pattern...[I]` is a postfix step, so it works both in argument
  lists and in expressions (`evaluate(Args...[0] == 1)`).
  - `...[` is one terminal. The lexer's longest match picks it over `...` whenever `[`
    follows immediately. Expansion (`...` followed by `,` or `]`) and indexing therefore
    never compete in the parser: no shift/reduce conflict and no lexical role trick.
  - Consequence: no whitespace inside `...[`. `Args... [0]` lexes as an expansion
    followed by `[` and is a positioned parse error. Canonical and only spelling:
    `Args...[0]`.
- **Spacing elsewhere.** Whitespace around `ELLIPSIS` is trivia (`... Args` and
  `Args ...`). The canonical spelling has no space.
- **Tokens.** Longest match also keeps `Args...` distinct from a member step `.`.
  `.*` (`WILDCARD_SUFFIX`) and `M.enabled` are unaffected. `[...Args]` lexes as `[`
  followed by `...`, never as `...[`.
- **Empty brackets** `X[]` (the grammar now allows an empty `bracket_arguments`)
  dispatch on the receiver, like every bracket suffix:
  - **Family:** empty application. Defaults fill fixed formals; a required fixed formal
    gives `E_ARITY`; a pack binds empty. Bare `F` remains the unapplied family; `F` and
    `F[]` are never equal.
  - **Indexable value:** `E_INDEX_EMPTY`. Indexing needs an index.
  - **Pending receiver:** pending, rechecked after binding.
  - The list literal `[]` is an atom, not a suffix, so `Typed[[]]` is still the
    application of `Typed` to an empty list.

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** LanguageD1

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD1Part2

*SourcePassage · [Gyld source](../../current/capture/requirements/language_d1.gyld.py)*

- **`public`** is parsed on pack formals only so the semantic pass can report
  `E_PACK_PUBLIC` with a position (section 7). Packs are not members.
- **Comparisons** need no grouping inside brackets (`C[N > 0]`), also inside an
  expansion pattern.
- **Phase 1 grammar checks:** the strict zero-conflict check confirms both the empty
  `bracket_arguments` state and the `pack_index` postfix against the existing
  `list_literal` and index states.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** LanguageD1

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD2

*Requirement · [Gyld source](../../current/capture/requirements/language_d2.gyld.py)*

### D2. One trailing pack per primary header, several per specialization, no pack default (draft decision 2)

Confirmed as the rule:

- A primary/family header has at most one pack formal, and it is last
  (`E_PACK_POSITION`, `E_PACK_MULTIPLE`). A pack formal has no default: the grammar rejects
  one as a parse error (amended 1 November 2026 by operator decision D-10, which dropped
  `E_PACK_DEFAULT`).
- A partial specialization's own header may declare **several** pack formals
  (operator decision). Each one may appear only as the trailing expansion of a
  sequence pattern, and each sequence has at most one such tail (D4). For example,
  `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]` is valid: each pack is
  deduced from its own sequence. A specialization pack may sit anywhere in the
  specialization's own header, because those formals are deduced, not bound by position.
- Binding (draft rule 2, kept): fixed formals bind first, positionally, with their
  defaults. Remaining actuals bind the pack. A pack is never "missing".
- A module-family formal header may declare a pack: `module M[...Xs]`. Signature
  matching rules are in H2.

**source id:** D2

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD3

*Requirement · [Gyld source](../../current/capture/requirements/language_d3.gyld.py)*

### D3. Expansion scope (draft decision 3)

All of the following are in scope:

1. **Direct forwarding** `Args...`.
2. **Elementwise expansion** `Box[Args]...`: the pattern is any template argument
   containing at least one unexpanded pack name. It produces one actual per element,
   in order, substituting the element's existing binding. It does not reparse a
   spelling.
3. **Multiple packs in one pattern** `Pair[Keys, Values]...`: positional zip. Every
   pack named in the pattern must have the same length. A concrete mismatch is
   `E_PACK_LENGTH_MISMATCH`. A mismatch already determined by known lengths is reported
   without waiting for other pending lengths; hard versus soft follows the decisive
   evidence and boundary. Otherwise an unknown required length keeps the expansion
   pending (operator decision D-17, 1 November 2026).
4. **Several expansions in one argument list** `F[A..., Integer, B...]`: in
   non-pattern (forwarding) positions they concatenate in order. No deduction is
   involved, so no ordering rule is needed.

Restrictions, each with a defined diagnostic:

- An expansion may appear only inside a *template* argument list. Outside
  `bracket_arguments`, `...` is a parse error (D1). Inside brackets the receiver
  decides:
  - a family receiver accepts the expansion;
  - an indexable-value receiver, as in `xs[Args...]`, gives `E_PACK_EXPANSION_CONTEXT`;
  - a pending receiver, as in `M.Items[Args...]` with `M` unbound, stays pending and is
    checked after binding.
- A pack name used without `...`, and not as the receiver of `...[I]`, gives
  `E_PACK_UNEXPANDED` (draft rule 6).
- `...` on a pattern with no pack name gives `E_EXPANSION_NOT_PACK`.
- A pack name already under an inner `...` cannot be expanded again by an outer one
  (`E_PACK_NESTED_EXPANSION`). This is the only nesting rule; it is listed in section 7.
- In a **specialization pattern** (a deduction context), the only expansion allowed is
  one bare trailing pack name per sequence (D4). Different sequences in the same
  pattern may each end in their own pack. An elementwise pattern there gives
  `E_PACK_PATTERN`, because `Box[T]...` cannot be deduced from a sequence by
  first-order matching.

**source id:** D3

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD4

*Requirement · [Gyld source](../../current/capture/requirements/language_d4.gyld.py)*

Full source-qualified text is retained in the linked LanguageD4Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source id:** D4

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD4Part1

*SourcePassage · [Gyld source](../../current/capture/requirements/language_d4.gyld.py)*

### D4. Deduction and ordering for pack patterns (draft decision 4)

Representation decision, which keeps every existing positional consumer correct:

- A pattern/term has **one child per primary formal**, as today. The pack formal's
  child is a **sequence term** `('sequence', fixed_children, tail)`, where `tail`
  is either `None` or one pack variable.
- `Ref.args` likewise keeps one entry per primary formal; the pack formal's entry is
  a pack binding (D6). The existing `zip(primary.formals, ref.args)` in
  `resolved_graph/adapter.py` and both routes' `zip(candidate.patterns, patterns)` stay valid.

Matching a sequence pattern `(p1..pk, tail)` against a concrete sequence `(a1..an)`:

- With no tail: `n == k` and each `pi` matches `ai` under existing first-order matching.
- With a tail: `n >= k`, each of the first `k` matches, and the tail binds `(ak+1..an)`,
  possibly empty.
- Kind domains (`kind_domain`/`accepts_kind`) apply per fixed position. A pack
  variable's domain is every category.
- If the same pack variable occurs twice in one candidate's pattern, both
  occurrences must bind equal sequences: the same length and pairwise-equal identity.
  This extends the existing repeated-capture equality.
- Sequence terms may appear at any nesting depth, e.g. `F[Box[Head, Tail...]]`.
  The rule is the same at every level.
- A candidate may contain several pack variables, each the tail of a different
  sequence term, e.g. `F[Tuple[A...], Tuple[B...]]`. Each sequence is matched on its
  own, so its pack's binding never depends on another sequence's length. Every
  pack formal in the specialization header must occur as such a tail. Otherwise it
  is unused and reuses the existing unused-capture error.
- Two tails in one sequence (`F[A..., B...]`) or a tail that is not last
  (`Tuple[A..., Integer]`) is `E_PACK_PATTERN`: the split point is not deducible.
- On a failed match, captures are discarded; existing rollback owns this.

Subsumption (G is at least as general as S), used by the existing `most_specific`:

- G has no tail: S must have no tail, the same length, and pairwise unify.
- G has a tail with prefix `k`: S's fixed prefix length is `>= k`, the first `k`
  unify, and G's tail binds S's remaining fixed children plus S's tail (if any).
- G has no tail and S has one: G does not subsume S.

Ordering is the existing rule over this relation: a unique undominated candidate
wins, otherwise `E_SPECIALIZATION_AMBIGUOUS`. There is no counting of fixed
parameters, no declaration-order preference and no condition-strength ranking.
Worked outcomes (each one becomes a test):

| Candidates | Actual | Result |
|---|---|---|
| `[T, Rest...]` vs `[T, U]` | `[A, B]` | `[T, U]` (strictly more specific) |
| `[T, Rest...]` vs `[Integer, Rest...]` | `[Integer, B]` | `[Integer, Rest...]` |
| `[Integer, Rest...]` vs `[T, U]` | `[Integer, Text]` | ambiguous (neither subsumes) |
| `[]` vs `[T, Rest...]` | `[]` | `[]` (the other does not match) |

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** LanguageD4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD4Part2

*SourcePassage · [Gyld source](../../current/capture/requirements/language_d4_2.gyld.py)*

| `[T, Label, Rest...]` vs `[T, Rest...]` | `[A, "x"]` | `[T, Label, Rest...]` |
| `[Tuple[A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | `[Tuple[Text], 
Tuple[Integer]]` | `[Tuple[A...], Tuple[Integer, B...]]` |
| `[Tuple[Integer, A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | 
`[Tuple[Integer], Tuple[Integer]]` | ambiguous (neither subsumes) |

In the last two rows, `F` is `module F[module X, module Y]` and `Tuple` is
`module Tuple[...Items]`. Subsumption applies sequence by sequence: G subsumes S only
if it does so in every sequence. The module-formal correction is operator decision
D-27, 1 November 2026; the type-formal domain is unchanged.

Non-deduced contexts: value-expression positions in patterns keep the existing
`deferred` replay. A value expression *inside* a sequence's fixed prefix is replayed
by the same mechanism, once per position. **Operator amendment D-15, 1 November
2026:** registration duplicates require alpha-identical patterns/signatures and
identical normalized guards. Equivalent but non-identical family signatures tie
at selection under H2 when both candidates are viable; mutual subsumption alone
does not make them registration duplicates. Different guards remain permitted.
Typed value formals retain their consuming type in the registration key.

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** LanguageD4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD5

*Requirement · [Gyld source](../../current/capture/requirements/language_d5.gyld.py)*

### D5. Pack length and indexed access (draft decision 5)

Operator decision (30 October 2026): **indexing syntax `Pattern...[I]`**, with the C++26
spelling (P2662 `Ts...[N]`), plus two builtins. All three share one implementation
in the shared core.

- **`Pattern...[I]`**: element `I` (zero-based) of the expansion of `Pattern`.
  - `Args...[0]` indexes a pack directly. `Box[Args]...[0]` indexes an elementwise
    expansion: it is `Box[` element 0 of `Args` `]`.
  - The result keeps its existing classification and identity: a type stays a type, a
    family stays a family.
  - It consumes the pack. `Args...[0]` is not an unexpanded use, and `Args...[0]...` is
    `E_EXPANSION_NOT_PACK`, because nothing is left to expand. `...[I]` on a pattern
    with no pack is also `E_EXPANSION_NOT_PACK`.
  - With several packs in the pattern, their lengths must match (D3 zip rule) before
    indexing.
- **`pack_element[I, ...]`** (builtin) indexes any argument sequence. That includes
  concatenations that no single pattern can express, such as
  `pack_element[I, Integer, Rest...]`. For a single pattern,
  `pack_element[I, X...]` and `X...[I]` are defined to be identical: the same result,
  diagnostics and pending behavior, checked by a cross-form test.
- **`pack_length[...]`** (builtin) is a compile-time IntegerValue, usable in
  `evaluate(...)` guards and value positions, e.g. `pack_length[Args...]`.
- **Index rules, all three forms:**
  - `I` must be a compile-time Integer. A non-Integer gives `E_PACK_INDEX`.
  - A concrete out-of-range index is `E_PACK_INDEX`: hard at an explicit site, nonviable
    only inside an immediate substitution context under the existing causal-failure
    rules.
  - A pending `I` or pending pack stays pending.
- **Shadowing.** The two builtins are ordinary names in the builtin scope, so a user
  declaration named `pack_length` hides the builtin in its scope (as `identity` can be
  hidden today); this is not an error. `...[` is syntax and cannot be shadowed.
- Fold expressions are excluded (section 7). Recursion, indexing and `pack_length`
  cover the needs stated in the draft and elaboration.

**source id:** D5

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD6

*Requirement · [Gyld source](../../current/capture/requirements/language_d6.gyld.py)*

### D6. Representation of known, dependent and unknown-length packs (draft decision 6)

Promoted (`Ref`) route:

- A concrete pack binding is an immutable `Ref` whose symbol kind is `'pack'` and whose
  `args` are the element Refs, in order. Each element keeps its own provenance,
  `substituted` set and identity. `substituted` of the pack is the union.
- A pack of known length with dependent elements is still a `'pack'` Ref; its
  elements are dependent Refs.
- A pack of **unknown length** (the formal of an unapplied template, or an expansion
  of one) is a `'dependent'` Ref flagged `'pack'`. Any application receiving it is
  deferred through the existing `_dependent_application` path. It is never
  treated as length zero.
- Arity with an unknown-length expansion: if the explicit fixed actuals alone already
  exceed a non-variadic receiver's formal count, the error does not depend on the
  pack, so it is a hard `E_ARITY` at declaration. Otherwise the application is pending.

Candidate (creation) route: add `PackValue(elements: tuple[Argument, ...])` and
`DependentPack(formal_id)` argument values. `argument_kind` returns `'pack'` /
`'dependent'`. Argument `key`s: `('pack', tuple(element keys))`.

Canonical identity in both routes: `('pack', (element identity, ...))`. An empty pack is
`('pack', ())`, which differs from an omitted/unbound formal. Per-use origin is not
part of identity (existing rule).

Graph API (`garns/resolved_graph`): pending packs never reach the graph, because the
graph exposes selected worlds and open templates have no bindings. Concrete packs are
exposed as:

- `Declaration.bindings`: the pack formal pairs with a `Pack` view.
- `Declaration.arguments`: still one entry per primary formal; the pack formal's entry
  is the `Pack` view.
- `Pack` view: `kind == "pack"`, `elements` (a tuple of declaration views, each with its
  own `constant_value`), and `length`. No repeated formals are invented, and nothing is
  truncated.
- This is an additive public API change and is documented in TEMPLATES.md and
  ResolvedGraphAPI.md. No wire format exists, so none is frozen.

**source id:** D6

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD7

*Requirement · [Gyld source](../../current/capture/requirements/language_d7.gyld.py)*

### D7. Qualifiers and type ascription (draft decision 7)

There is no qualifier or ascription syntax. The amendment's single-binding rules
leave no case that needs one. The one case that needs extra type information, an
untyped empty list, is an error (`E_PACK_ELEMENT_UNTYPED`). It already has a supported
spelling with existing features: bind the list through a typed public value formal and
pass the reference, e.g.
`module Typed[public value V:list[Integer]] {}` then `Typed[[]].V`. This is a
closing decision, not a deferral: if no qualifier exists, nothing can depend on one.

**source id:** D7

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageD8

*Requirement · [Gyld source](../../current/capture/requirements/language_d8.gyld.py)*

### D8. Intent-typed and constrained value consumption (draft decision 8)

Pack consumption runs **exactly the scalar admission checks** for the receiving
formal, applied to the already-formed element: kind (`matches_kind`/`check_kind`),
constraint compatibility (`compatible`, including nominal intent rules and
`E_CONSTRAINT`), family signature (`match_family`), selected-component check and module
projection. The fail-closed rule is adopted: where the receiving constraint cannot be
checked by the supported constant-type service, the result is a positioned
`E_CONSTANT_UNSUPPORTED`, never silent acceptance as the base scalar type.

**Operator amendment D-22, 1 November 2026:** nominal intent compatibility is a
supported admission check, not arbitrary predicate evaluation. A formed Integer
constant that does not satisfy the nominal intent gives `E_CONSTRAINT`, equally
for scalar and captured arguments; a constrained candidate may be nonviable. An
enclosing probe may soften a failure only when its decisive cause genuinely
depends on that probe's substituted input (D-9). Reserve hard
`E_CONSTANT_UNSUPPORTED` for checks the supported service cannot perform. No
arbitrary intent-predicate evaluator is authorized by this amendment.

**source id:** D8

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH1

*Requirement · [Gyld source](../../current/capture/requirements/language_h1.gyld.py)*

### H1. Consumption never re-forms (found in `templates.formal_argument`)

The scalar route forms an actual from syntax for its formal. For a `module` formal it
**implicitly applies** an unapplied family whose formals all have defaults. Pack
elements are already formed (amendment), so consumption must not call
`formal_argument`. That gives one intentional divergence from scalar binding, stated
in TEMPLATES.md:

- An unapplied family captured in a pack, consumed by a `module M` formal, is a kind
  mismatch: nonviable in deduction, hard at a concrete forwarding use or behind
  a reached non-alias body barrier. A selected body's member alias is transparent
  to evidence and can reject an enclosing probe when the mismatch is genuinely
  dependent; the selected inner family is never retried (D-25, 1 November 2026). The spelling that works is `F[]`. A scalar `module M` actual written
  as bare `F` keeps its existing auto-apply behavior.

Operator decision (31 October 2026): **keep this divergence.**
- Scalar auto-apply is unchanged, so existing sources need no migration.
- Packs never auto-apply. Removing auto-apply everywhere, and applying it at capture,
  were both considered and rejected.
- Diagnostic: when the mismatch is hard, the `E_ARGUMENT_KIND` message names the
  family and suggests `F[]`, with a note at the element's capture site. D-23
  (1 November 2026) gives scalar and captured arguments the same final
  first-provenance anchor and forwarding/formal/declaration notes; Phase 6 owns
  complete presentation, and temporary Phase 3 bracket positions remain explicit
  limitations rather than permanent pack-specific anchors.
- Required tests (section 5.6):
  - the same family passed directly (`Uses[Store]`, auto-applied) and through a
    forwarding pack (error suggesting `Store[]`);
  - `Store[]` passed through the pack, which succeeds;
  - a deduction candidate consuming `Store` with `module M` (nonviable) next to one
    consuming it with a family formal (selected).

**source id:** H1

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH2

*Requirement · [Gyld source](../../current/capture/requirements/language_h2.gyld.py)*

Full source-qualified text is retained in the linked LanguageH2Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source id:** H2

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH2Part1

*SourcePassage · [Gyld source](../../current/capture/requirements/language_h2.gyld.py)*

### H2. Family formals and variadic families (found in `specialization.match_family`)

`match_family` compares parameter counts, so it has no answer once one side has a pack.
Probing the current compiler also found four existing holes that this rule closes:

- nested family formals (`module M[module G[type T]]`) are never compared;
- a specialization pattern variable's family signature is never checked;
- the candidate route compares kinds only, ignores defaults, and cannot apply a
  family parameter at all ("not yet supported");
- when a family formal declares a default, the *supplied* family's default value is
  used, and the formal's value is ignored.

Operator decision (31 October 2026): **relaxed family matching**, in the spirit of C++
P0522. It is defined by one relation, used everywhere a family is checked against a
family signature.

**The relation.** Family A *satisfies* signature S when every argument list a body can
write against S, completed with S's defaults, is an argument list A accepts. With
S = `s1..sn [, ...P]` and A = `a1..am [, ...Q]`, A satisfies S exactly when all of
these hold:

1. **Length.**
   - If S has a pack, A has a pack, and A's pack starts at or before S's (`m <= n`).
   - If S has no pack, A has a pack or `m >= n`.
   - A's fixed parameters past position `n` all have defaults.
2. **Kinds.** For each `i <= n`, A's slot at `i` (`ai`, or `Q` once `i > m`) accepts
   `si`'s kind under `accepts_kind`. A pack slot accepts every kind. S's pack
   elements map only to A's pack.
3. **Constraints.** A's slot is unconstrained or token-identical to `si`'s
   constraint. This is today's conservative proof, kept unchanged. Pack slots are
   unconstrained (D7).
4. **Nested families.** When `si` and A's slot are both family formals, the check
   recurses with the direction reversed: S's nested signature (as the supplied side)
   must satisfy A's nested signature (as the formal). Recursion follows the syntax
   depth of the headers, so it terminates.

A failure of any rule is `E_FAMILY_SIGNATURE`, naming the rule and the position. The
family-versus-instance check (`E_FAMILY_ARGUMENT_KIND`) is unchanged.

**Completion.** A body's application `M[...]` of a family formal is first completed
against **the formal's** signature: missing trailing arguments take S's defaults, and
the length is checked against S (`E_ARITY`). The completed list is then passed to the
supplied family. So `M[Boolean]` means the same thing whichever family is passed. When
the list contains an expansion whose length is pending, completion and the length
check run once the length is concrete; until then the application stays pending (D3).

*Changed existing behavior.* Today the supplied family's default wins. For example,
with `module C[module M[type T, type U=Text]]` and `Pair[type T, type U=Integer]`,
`M[Boolean]` currently gives `Pair[Boolean, Integer]`. Under this rule it gives
`Pair[Boolean, Text]`. Phase 0 scans the corpus and tests for family formals with

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

**PartOf:** LanguageH2

### LanguageH2Part2

*SourcePassage · [Gyld source](../../current/capture/requirements/language_h2_2.gyld.py)*

defaults and records every program whose meaning changes.

**Where the relation is used.**
- `match_family` at binding, in both routes. The candidate route gains family-parameter
  application and default handling; these are no longer "not yet supported".
- Structural surface checks (`structural`) that compare family-kinded requirements.
- Specialization pattern variables of family kind: a family matches a pattern
  variable `N[sig]` only if it satisfies `sig`.
- **Ordering.** When one family matches several family-pattern candidates, a candidate
  whose signature S1 satisfies another candidate's signature S2 is at least as
  specific. A family whose own signature is a candidate's signature therefore always
  selects that candidate, so programs that select today keep their selection.
  Equivalent signatures tie, and the tie is `E_SPECIALIZATION_AMBIGUOUS`.

**Result contracts.** `module M[sig]: Surface[...]` contracts (`expected_surface`) bind
the formal's own parameters from the completed list. That includes a pack formal of S,
bound as a pack (D6).

**Not provable at binding, unchanged.** The supplied family's own `requires` clauses
are still checked when the body's application is selected (`E_NO_SPECIALIZATION` /
`E_TEMPLATE_REQUIREMENT`), exactly as today (section 8).

Worked outcomes, each one a test (`Box[type T]`, `Pair[type T, type U]`,
`Opt[type T, type U=Text]`, `Tuple[...Items]`, `Head[type T, ...Rest]`):

| Formal | Supplied | Result |
|---|---|---|
| `module M[type T]` | `Box` | satisfies |
| `module M[type T]` | `Tuple` | satisfies (`M[X]` → `Tuple[X]`) |
| `module M[type T]` | `Opt` | satisfies (A's extra parameter is defaulted) |
| `module M[type T]` | `Pair` | `E_FAMILY_SIGNATURE` (A's extra parameter has no default) |
| `module M[type T, type U=Text]` | `Tuple` | satisfies (`M[X]` → `Tuple[X, Text]`) |
| `module M[...Xs]` | `Tuple` | satisfies |
| `module M[...Xs]` | `Head` | `E_FAMILY_SIGNATURE` (`M[]` is not accepted by `Head`) |
| `module M[type T, ...Xs]` | `Head` | satisfies |
| `module M[...Xs]` | `Box` | `E_FAMILY_SIGNATURE` (no pack) |
| `module M[target T]` | `Box` | `E_FAMILY_SIGNATURE` (kind) |
| `module M[module G[type T]]` | `W[module G[type T, type U]]` | `E_FAMILY_SIGNATURE` (nested,
 reversed: `G[type T]` does not satisfy `G[type T, type U]`) |
| `module M[module G[type T, type U]]` | `W[module G[type T]]` | `E_FAMILY_SIGNATURE` (nested,
 reversed: `G[type T, type U]` does not satisfy `G[type T]`) |
| `module M[module G[...Xs]]` | `W[module G[type T]]` | satisfies (`G[...Xs]` satisfies 
`G[type T]`) |

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**PartOf:** LanguageH2

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH3

*Requirement · [Gyld source](../../current/capture/requirements/language_h3.gyld.py)*

### H3. Classification algorithm by syntax shape (makes the amendment executable)

The amendment says each element is classified by evaluation or resolution. The
concrete dispatch, used identically by both routes:

| Element syntax | Formation | Result |
|---|---|---|
| Union `A \| B`, `optional T`, `optional[T]` | `resolve_type(..., 'argument')` | type entity |
| Reference spine with member and bracket steps only | `resolve_reference(..., 'argument')`, dereference aliases; each bracket step dispatched on its receiver (below) | category of the resolved entity: type, constant value, module, bound module, family, component, concept application value, etc. |
| Reference spine containing a call step `(...)` | none | `E_PACK_ELEMENT_RUNTIME` (no runtime execution) |
| `Pattern...[I]` | indexing (D5) | the selected element, with its existing classification |
| Any other expression (literals, list literals, operators, `supports`/`evaluate`) | `resolve_constant(..., expected=None)` | constant value with its own type |
| A nested `Pattern...` | expansion (D3) | spliced elements, each already classified |

Bracket steps. Since the square-bracket switch, application and indexing share one
syntax, so the shape alone no longer separates them. Each bracket step is resolved
through its receiver, left to right, exactly as the accepted switch does elsewhere:

- **Template family:** an application, classified by its selected result.
- **Compile-time constant list:** constant indexing (H6). The element is the selected
  list element, a constant value. If the index is not a compile-time constant, the
  element gives `E_PACK_ELEMENT_RUNTIME`.
- **Any other indexable value** (a runtime list, a catalogue): runtime indexing, so
  the element gives `E_PACK_ELEMENT_RUNTIME`.
- **Pending receiver:** the element stays pending with its syntax and environment. It is
  classified once the receiver is bound and is never guessed in the meantime.

The `'argument'` purpose is chosen because it already suppresses the implicit
default application performed for `'instantiate'`/`'inherit'`/`'type'` (in
`resolve_reference.omitted`). An unapplied family therefore stays a family.

**source id:** H3

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH4

*Requirement · [Gyld source](../../current/capture/requirements/language_h4.gyld.py)*

### H4. Recursion depth (RustResolver-ImplementationPlan-DRAFT.md, R4)

Variadic templates loop by recursion, so instantiation depth equals pack length.
Probing the Python resolver showed depth limits (12 and 32), crashes, quadratic cost
and two correctness errors (findings in ResolverDepthAndPerformance-Plan-DRAFT.md
section 1). Operator decision (31 October 2026): the resolver is redeveloped in Rust,
with variadic from the first commit. Depth is governed by that plan's R4:
- one `--max-template-depth N` setting (default 2\*\*16 = 65,536, operator decision of
  30 October 2026) replacing every existing limit;
- resolution on a thread sized from the limit, with a depth counter that reports the
  budget diagnostic before the stack can run out;
- cycle detection by instance identity.

Cost is governed by its R1 (no quadratic algorithms) and R2 (complexity tests).

Variadic-specific requirements within that design:
- **Budget sharing.** One depth budget is shared across capture, alias expansion and
  nested applications, and is never reset per element (amendment).
- **Flat packs.** Capture is iterative over elements. A flat pack of 65,536 elements is
  captured and forwarded without recursing per element.
- **Pack-driven depth tests.** Peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40,
  1,000 and 65,536 levels, meeting R2's linearity check.

**source id:** H4

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH5

*Requirement · [Gyld source](../../current/capture/requirements/language_h5.gyld.py)*

### H5. Every templatable kind and both routes

Pack services apply to modules, worlds, builds, deployments, types, intents,
records, traits, values, recipes, profiles, general aliases, concepts and
module-family formal headers, through the shared owners. An unsupported route is an
acceptance failure, not a skip. Expansion sites include every template `bracket_arguments`
position: references, `create`, `inherits` base specs, alias targets, field types,
guards and specialization patterns.

**source id:** H5

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### LanguageH6

*Requirement · [Gyld source](../../current/capture/requirements/language_h6.gyld.py)*

### H6. Compile-time constant list indexing (found in `values/evaluator`)

Operator decision (31 October 2026): **add list indexing to the constant-evaluation
whitelist.** This closes the item the square-bracket switch left outside the
whitelist (SquareBracketTemplates-Verdict.md; TEMPLATES.md). Without it, H3 would reject
`Limits[0]` as runtime even when `Limits` is a known constant.

The rule is language-wide, not pack-only. There is one constant evaluator, shared by
both routes, and it serves value template arguments, `requires` clauses and guards,
concept clauses and pack elements. `xs[i]` is a compile-time constant in all of them
or in none. A pack-only rule would accept `Tuple[Limits[0]]` but reject
`F[Limits[0]]` for `module F[value N: Integer]`.

**Evaluation.** In a constant context, a bracket step is decided by its receiver,
left to right, as in H3:

- template family: application, as today;
- a receiver that evaluates to a constant list: indexing;
- a known string receiver: `E_CONSTANT_OPERAND_TYPE` (D-18, 1 November 2026);
- other receivers: the appropriate existing outcome, with pending only where
  unknown information is needed to determine it (D-17).

**Rules.**
1. **Lists only.** The receiver must be a `list` constant. Strings are not indexable
   (there is no character type); they report `E_CONSTANT_OPERAND_TYPE` (D-18).
   Catalogues have no compile-time constant form.
2. **Index type.** The index must be a compile-time Integer constant. Any other type is
   `E_INDEX_TYPE`, the code runtime list indexing already uses.
3. **Range.** 0-based. A negative or out-of-range index is `E_CONSTANT_INVALID_VALUE`,
   with no counting from the end. This matches `Args...[I]` (D5).
4. **Exactly one index.** `xs[]` is `E_INDEX_EMPTY` (D1) and `xs[0, 1]` is `E_ARITY`,
   in constant and runtime contexts. Empty indexing is new syntax; the old
   runtime arity check is not an existing-program compatibility exception (D-18).
5. **Result.** The selected element, with the list's element type, checked against
   any expected type as usual. Chained indexing (`m[0][1]`) works.
6. **Dependence.** Report a failure already determined by known operands now,
   classifying hard versus soft by its decisive evidence and boundary. Otherwise,
   when an unknown list or index is needed, retain a pending result and recheck
   after binding (D-17, 1 November 2026). Dependence comes only from the operand
   properties that decide the result; `expression_dependence` visits bracket arguments.
7. **Failure boundary.** The existing rule applies: an index failure caused by a
   substituted argument during immediate substitution rejects that candidate
   (`can_reject`). Otherwise it is a hard error.
8. **Identity.** The result is an ordinary constant, so `F[Limits[0]]` and `F[10]` are
   the same instance. There is no new identity kind.
9. **Runtime agreement.** Compile-time and runtime list indexing must agree on 0-based
   positions and on rejecting negative indexes. Phase 0 confirms the runtime rule in
   the backends. Any disagreement is a blocking finding before Gate A, not something
   to work around.

*Changed existing behavior.* Programs that index a constant list in a constant context
currently fail with `E_CONSTANT_UNSUPPORTED` ("nested application needs binder
resolution") or `E_CONSTANT_RUNTIME`. Under H6 they are accepted. No accepted program
changes meaning. TEMPLATES.md's whitelist paragraph is updated (Phase 8).

**source id:** H6

**authority note:** language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4

**Cites:** ResolverPlan, VariadicRules, OperatorDecisions

### PackDiagnostics

*Requirement · [Gyld source](../../current/capture/requirements/packdiagnostics.gyld.py)*

## 3. Pack-specific diagnostics

New codes, each positioned at the offending token or element, with notes for the formal
and the element's origin: `E_PACK_POSITION`, `E_PACK_MULTIPLE`,
`E_PACK_PUBLIC`, `E_PACK_UNEXPANDED`, `E_EXPANSION_NOT_PACK`, `E_PACK_NESTED_EXPANSION`,
`E_PACK_EXPANSION_CONTEXT`, `E_PACK_PATTERN`, `E_PACK_LENGTH_MISMATCH`,
`E_PACK_ELEMENT_RUNTIME`, `E_PACK_ELEMENT_UNTYPED`, `E_PACK_INDEX`, and
`E_INDEX_EMPTY` (empty brackets on an indexable value, D1). Misplaced `...` and a spaced
`... [` are parse errors with the existing positioned syntax diagnostics.

Reused unchanged: `E_ARITY`, `E_ARGUMENT_KIND`, `E_CONSTRAINT`, `E_CONSTANT_*`
(including `E_CONSTANT_INVALID_VALUE` for an out-of-range constant index, H6),
`E_INDEX_TYPE` (non-Integer constant index, H6),
`E_FAMILY_SIGNATURE`, `E_NO_SPECIALIZATION` (with retained rejection evidence),
`E_SPECIALIZATION_AMBIGUOUS`, `E_TEMPLATE_REQUIREMENT`, the alias/concept cycle and
budget diagnostics. For existing programs, the Rust resolver produces the same codes and positions as
the Python reference (Rust plan R3).

**status:** controlling language/acceptance source passage; no execution inferred

**Cites:** VariadicRules

### QualityR1

*Requirement · [Gyld source](../../current/capture/requirements/quality_r1.gyld.py)*

**R1. No quadratic algorithms.**
- No algorithm worse than O(n log n) in program size or instantiation depth, unless it
  is a **documented exception** (reason, bound, and a test of its expected growth).
- Every search uses hash sets or hash maps. No linear scan of a growing collection:
  no membership test on a list, no walk of the active-instance stack, no scanning a
  log for duplicates.
- **Interned identities.** Symbols, scopes, instances, argument terms (including packs
  and sequence terms), types and constant values get small integer IDs from interners
  (hash-consing). Equal structure gets the same ID, so equality and hashing are one
  integer comparison. Structural comparison happens once, at interning.
- Cost may grow with the work the program itself demands (for example, two packs of 10
  expanded into 100 distinct types). The implementation may not add its own factor on
  top: no re-scanning, re-resolving or comparing everything with everything where a
  lookup would do.
- Known pairwise checks are handled explicitly:
  - duplicate-specialization detection hashes each normalized pattern, so it is linear;
  - ambiguity checking among the candidates that match one application is pairwise by
    nature: a documented exception, bounded by the number of matching candidates.

**source id:** R1

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR2

*Requirement · [Gyld source](../../current/capture/requirements/quality_r2.gyld.py)*

**R2. Complexity tests.** Each dimension is scaled on its own, the others kept small:

| Dimension | Test sizes |
|---|---|
| Instantiation depth (each recursion path) | up to 65,536 |
| Pack length / number of arguments | 256 and 1,024 |
| Packs zipped or expanded together (output-driven) | output sizes 100 and 400 |
| Declarations in a program | 1,024 and 4,096 |
| Instances and creations in a program | 1,024 and 4,096 |
| Specializations per family | 64 and 256 |
| Nested argument terms (`Box[Box[…]]`) | 256 and 1,024 |
| Files in an import chain | 64 and 256 |
| Matching specializations for one application | documented exception; expected growth tested |

- **Work counters** are the primary check. In test builds, the resolver counts basic
  operations (lookups, pattern comparisons, interned terms, instances, frames entered).
  For a linear dimension, growing the size 4× may grow the count at most 4.5×.
- **Wall clock** is a coarse backstop: at most 6× for 4× the size.
- A documented exception is tested against its expected growth, so a worse regression
  still fails.
- These tests run in the normal suite.

**source id:** R2

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR3

*Requirement · [Gyld source](../../current/capture/requirements/quality_r3.gyld.py)*

Full source-qualified text is retained in the linked QualityR3Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source id:** R3

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR3Part1

*SourcePassage · [Gyld source](../../current/capture/requirements/quality_r3.gyld.py)*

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

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** ResolverPlan

**PartOf:** QualityR3

### QualityR3Part2

*SourcePassage · [Gyld source](../../current/capture/requirements/quality_r3_2.gyld.py)*

 concrete winner or ambiguity. | The executed nested-family one-guard/opposite-guard cases, 
true/false rebinding, repeated queries and both query orders; enumerate affected reference 
records. |
| D-21 | A structural family mismatch reports its one E_FAMILY_SIGNATURE diagnostic, without 
the redundant E_CONSTRAINT recorded by Python for the same fault. | Direct single-diagnostic 
test, independent-sibling controls and affected-record count; D-14 still determines dependent 
rejection. |

D-16's receiver-dependent arity, D-19's exhausted-specializations code and D-22's
nominal intent admission repair reference parity rather than adding exceptions.
D-18 clarifies new indexing syntax. D-23 gives scalar and captured actuals the same
final provenance rule; complete diagnostics remain Phase 6 L-022. D-24 normalizes
internal event categories without requiring a second matching traversal; it cannot
hide independent validation. D-25 retains alias transparency. D-26 moves only named
subcases to their later owners, retaining their record IDs and counts. D-27 corrects
an example's module formals. D-12's containment is temporary incomplete behavior,
not a final accepted difference; D-13 interprets the incremental handoff numerator
without granting a Gate 0 verdict.

Variadic is additive: no existing test or corpus program uses `...`, `F[]`, family-
formal defaults or constant indexing (checked 31 October 2026). One test must stay as it
is: `module C[module Maker[]] {}` remains a parse error (empty formal header).

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** ResolverPlan

**PartOf:** QualityR3

### QualityR4

*Requirement · [Gyld source](../../current/capture/requirements/quality_r4.gyld.py)*

**R4. Depth.**
- One setting, `--max-template-depth N` (default 2\*\*16 = 65,536), on
  `python -m garns parse`, `check` and `analyze`, and a `max_template_depth` keyword on
  the Python entry points. It replaces the alias and concept limits (32) and the owned-
  creation limit (12). Each path keeps its diagnostic code, positioned at the recursion
  site, naming the limit and the option. Inheritance, which has no limit code today,
  gets `E_INHERITANCE_LIMIT` (lane amendment, `46c327e`, 31 October 2026; ratified by
  the operator 1 November 2026 (D-8 (1)); evidence: runaway inheritance growth hangs the
  Python reference, RustResolver-Phase0-Log.md sections 2 and 8). Zero, negative or
  non-integer values are usage errors before input is read.
- Resolution runs on a dedicated thread whose stack is sized from the limit and the
  measured stack cost per level, with margin. A depth counter raises the budget
  diagnostic before the stack can run out.
- **Sizing rule** (amended 1 November 2026, D-7 (a), G0-6): the reservation is at least
  the limit times the worst-case stack per counted level, plus margin. The worst case
  includes the deepest source-shaped nesting between two counted entries (bounded by the
  parser's `MAX_CST_DEPTH`, 128), and it is measured in debug and in release builds.
  The Gate 0 document (RustResolver-Gate0-Checkpoint.md, decision 3) records the
  measurement and the resulting reservation.
- **Spawn failure** (amended 1 November 2026, D-7 (a), Gate 0 Safety P3-5): if the sized
  thread cannot start, resolution returns `E_INTERNAL` with a message naming the
  reservation in bytes, the limit and `--max-template-depth`, with no panic and no
  abort. Platform assumption: a 64-bit address space with lazily committed thread
  stacks; an address-space limit below the reservation, strict overcommit or a 32-bit
  target gives that diagnostic. The option keeps no upper bound. The Cargo manifests
  declare `rust-version = "1.96"`, and a test pins the behavior on the toolchain that
  runs it.
- A stack overflow aborts the process in Rust, so it must be impossible by
  construction. A test drives every recursion path to the limit.
- Cycle detection uses instance identity: a request already in progress is a cycle.

**source id:** R4

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR5

*Requirement · [Gyld source](../../current/capture/requirements/quality_r5.gyld.py)*

**R5. Determinism.** Identical input gives identical output, run to run and machine to
machine. Anything that reaches output (diagnostics, selection trace, graph, reports)
uses insertion-ordered collections or explicit sorting. Unordered hash maps are used
only for lookups whose iteration order never escapes. No randomness anywhere.

**source id:** R5

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR6

*Requirement · [Gyld source](../../current/capture/requirements/quality_r6.gyld.py)*

**R6. External contracts.**
- The resolved-graph API classes in `resolved_graph/api.py` (`ResolvedGraph`, `World`,
  `Declaration` and subclasses, `Expression`, `Requirement`, `TargetAttachment`),
  implemented by an adapter over the Rust results.
- `resolve_garns`, `from_documents`, the validator, the analyzer, and the report
  schema `garns.frontend.v1`.
- The Python entry points keep their names and call shapes, including a
  `Resolver(documents).run()` facade, so the harness records the Rust resolver without
  changes.
- The expression syntax the backends walk (the PostgreSQL probe uses `boolean_chain`,
  `reference_spine` and `ExpressionVisitor`).
- Diagnostic codes, messages, positions and order.

**source id:** R6

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR7

*Requirement · [Gyld source](../../current/capture/requirements/quality_r7.gyld.py)*

**R7. Full variadic from the first commit.** No flag. Every rule in D1–D8, H1–H3 and H6
is implemented as the corresponding area is built, with its acceptance tests.

**source id:** R7

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### QualityR8

*Requirement · [Gyld source](../../current/capture/requirements/quality_r8.gyld.py)*

**R8. Correctness fixes**, each with tests and listed expected differences:
- recursion through member references resolves correctly at every depth (today it is
  wrong from depth 2);
- inheritance cycles are detected by instance identity, so terminating recursive
  inheritance is accepted and a true repeat is still `E_INHERITANCE_CYCLE`;
- no crash: a panic never escapes to Python. It becomes the existing `E_INTERNAL`
  diagnostic (already emitted by `validator.py` and `analyzer.py` for unexpected
  failures), and stack overflow is prevented by R4.

**source id:** R8

**status:** operator-approved requirement, subject to named amendments

**acceptance status:** not inferred from capture

**Cites:** ResolverPlan

### UnchangedVariadic

*Requirement · [Gyld source](../../current/capture/requirements/unchanged_variadic.gyld.py)*

## 8. Unchanged existing behavior that packs inherit

- Compile-time evaluation scope: no runtime execution, and no arbitrary intent-predicate
  evaluation (D8).
- Failure boundaries: hard explicit-argument errors; causal-context rejection only in
  immediate substitution; selected-body hard barrier; ambiguity, cycles and budgets
  are never mismatches.
- Requirements: candidate-local `requires`, primary-only `requires all`, filtering before
  ordering, no condition-strength ranking.
- Specialization ownership by the family's source package; aliases do not transfer it.
- A supplied family's own `requires` clauses are checked at selection, not when the
  family is bound to a family formal (H2).
- Separate creations stay separate instances; authored ASTs are shared and immutable.

**status:** preserve existing behaviour except explicit amendments

**Cites:** VariadicRules

### VariadicAcceptance

*Requirement · [Gyld source](../../current/capture/requirements/variadicacceptance.gyld.py)*

Full source-qualified text is retained in the linked VariadicAcceptancePart records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**status:** controlling language/acceptance source passage; no execution inferred

**Cites:** VariadicRules

### VariadicAcceptancePart1

*SourcePassage · [Gyld source](../../current/capture/requirements/variadicacceptance.gyld.py)*

## 5. Acceptance evidence

Every case in the draft's "Minimum acceptance examples" and "Amendment-specific
closure cases" lists is required. The cases below are added by this plan's closing
rules. Each must run in **both routes** wherever the route supports the construct,
with matching diagnostics.

### 5.1 Grammar

- Accepted forms:
  - `F[]`;
  - `[...Args]` headers;
  - `Args...`, `... Args`, `Args ...`, `Args...]`;
  - `Args...[0]` in an argument list and in an `evaluate(...)` expression;
  - `Box[Args]...[0]`;
  - `C[N > 0]` inside an expansion pattern, and `A | Args...`.
- Unaffected forms: `M.enabled` next to `Args...`, and `.*` imports.
- `Typed[[]]` and nested list literals `[[1, 2]]` still parse as before.
- Parse errors: `Args... [0]` (spaced), and `...` in a call, list literal or record
  body.
- Parse-time and semantic outcomes: a pack not last and two packs fail exactly as
  D1–D3 state.
- Strict conflict-free grammar; byte-identical Python/native CST.

### 5.2 Expansion

- Direct, elementwise and zipped expansion with empty, one-element and many-element
  packs.
- Concatenation `A..., Integer, B...`.
- Length mismatch: concrete → hard; pending → pending, then rechecked.
- Every error from D3's restriction list.
- Receiver dispatch of a bracket containing `...`:
  - family receiver → accepted;
  - indexable value (`xs[Args...]`) → `E_PACK_EXPANSION_CONTEXT`;
  - pending receiver → pending, then rechecked after binding.
- `F[]`: on a family, a defaulted, a required (`E_ARITY`) and a variadic family; on an
  indexable value, `E_INDEX_EMPTY`; with a pending receiver, pending.
- `F` and `F[]` keep distinct identities.

### 5.3 Ordering

- The seven D4 table rows.
- Nested sequence patterns `F[Box[H, T...]]`.
- Several specialization packs: `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]`
  with empty, one-element and many-element bindings for each, independently. Also
  the same pack variable in two sequences (equality), a declared pack that occurs in
  no sequence (unused-capture error), and `F[A..., B...]` / `Tuple[A..., Integer]` in a
  pattern (`E_PACK_PATTERN`).
- Repeated pack-variable equality.
- Duplicate-pattern registration via sequence subsumption.

**part:** 1

**status:** source-qualified passage continuation, not independent adoption

**Cites:** VariadicRules

**PartOf:** VariadicAcceptance

### VariadicAcceptancePart2

*SourcePassage · [Gyld source](../../current/capture/requirements/variadicacceptance_2.gyld.py)*

### 5.4 Indexing and builtins

- `pack_length` in a family guard and a local guard.
- `Args...[I]` and `pack_element[I, Args...]` return the same type, value, family and
  bound-module elements. Cross-form tests compare result identity, diagnostics and
  pending state for every index case.
- `Box[Args]...[0]`, indexing a zipped multi-pack pattern, and length mismatch before
  indexing.
- `pack_element[I, Integer, Rest...]` over a concatenation.
- `Args...[0]...` and `...[0]` on a pattern with no pack: both `E_EXPANSION_NOT_PACK`.
- Non-Integer index and out-of-range index: explicit (hard) and inside an immediate
  substitution (nonviable).
- `Args...[0]` is not an unexpanded use.
- Builtins shadowed by a user declaration, while `...[` keeps working.
- H6 constant list indexing, in both routes and in every constant context: value
  template argument, `requires` clause, guard, concept clause and pack element.
  Each context covers:
  - first, last and chained (`m[0][1]`) index;
  - negative and out-of-range (`E_CONSTANT_INVALID_VALUE`), Text index (`E_INDEX_TYPE`),
    `xs[]` (`E_INDEX_EMPTY`) and `xs[0, 1]` (`E_ARITY`);
  - each error explicit (hard) and inside immediate substitution (nonviable);
  - pending list and pending index stay pending, then resolve;
  - the element type checked against an expected type (`E_CONSTANT_OPERAND_TYPE` on
    mismatch);
  - a runtime list or catalogue receiver in a pack element stays
    `E_PACK_ELEMENT_RUNTIME`; a string receiver is rejected.
- `F[Limits[0]]` and `F[10]` are the same instance.

### 5.5 Representation and graph

- Pending pack never treated as empty; arity hard-versus-pending per D6.
- Identity: empty versus unbound; repeated elements.
- `Pack` views from `bindings`/`arguments`; `template_requirements` on variadic
  specializations.

### 5.6 Consumption

- The H1 family-in-pack-to-module mismatch next to the unchanged scalar auto-apply.
- Every H2 worked row, in both routes.
- H2 completion: `M[Boolean]` through `module M[type T, type U=Text]` gives
  `Pair[Boolean, Text]` for `Pair[type T, type U=Integer]`, and gives `Tuple[Boolean, Text]`
  for `Tuple`; also with a pending expansion `M[Xs...]`, where completion waits for the
  length.
- A body writing beyond the formal's signature (`M[Text, Text]` against
  `module M[type T]`) is `E_ARITY` even when the supplied family would accept it.
- H2 ordering: `specialize[module N[type T]] X[N]` with `specialize[module N[...Xs]] X[N]`.
  `Box` selects the first, `Tuple` selects the second (more specific), and two
  equivalent signatures are `E_SPECIALIZATION_AMBIGUOUS`.
- A family-kind pattern variable whose signature the family does not satisfy is not

**part:** 2

**status:** source-qualified passage continuation, not independent adoption

**Cites:** VariadicRules

**PartOf:** VariadicAcceptance

### VariadicAcceptancePart3

*SourcePassage · [Gyld source](../../current/capture/requirements/variadicacceptance_2.gyld.py)*

  viable (retained rejection evidence).
- A supplied family's failing `requires` clause is still reported at selection.
- `structural` surface checks with family-kinded requirements use `satisfies`.
- D8 intent consumption: success, `E_CONSTRAINT` and an unsupported constraint giving a
  hard `E_CONSTANT_UNSUPPORTED`.
- The D7 `Typed[[]].V` route next to the untyped-empty-list error.

### 5.7 Limits

The depth setting and its general tests belong to the Rust plan (R4). Variadic adds:
- pack-peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40, 1,000 and 65,536 levels,
  meeting the Rust plan's R2 linearity check; 65,537 gives the positioned budget
  diagnostic;
- one budget shared across capture, alias expansion and nested applications, never
  reset per element;
- a 65,536-element flat pack captured and forwarded without per-element recursion.

### 5.8 Elaboration seam

A fixture equivalent to Elaboration-DRAFT.md's `FieldsFrom`, using only variadic
features, without `include` or computed names. A `module First` formal consumes
`Field["id", Integer]` bound-module elements, `First.Name` and `First.Item` resolve,
and recursion ends at `[]`. This shows that variadics supplies everything elaboration
consumes from it.

### 5.9 Regression

The full database-free suite, plus the template acceptance suite named in TEMPLATES.md,
are unchanged except for intentionally updated expectations, each listed with its reason.

**part:** 3

**status:** source-qualified passage continuation, not independent adoption

**Cites:** VariadicRules

**PartOf:** VariadicAcceptance

### VariadicExclusions

*Requirement · [Gyld source](../../current/capture/requirements/variadicexclusions.gyld.py)*

## 7. Excluded by design (defined diagnostics, not deferred)

| Form | Outcome | Reason |
|---|---|---|
| More than one pack in a primary or family-formal header | `E_PACK_MULTIPLE` | Positional binding would be ambiguous. (Specialization headers may declare several; D2.) |
| Two pack tails in one pattern sequence, or a tail that is not last | `E_PACK_PATTERN` | The split point is not deducible. |
| Pack default | Parse error: the grammar has no default for a pack formal (amended 1 November 2026, D-10; `E_PACK_DEFAULT` dropped) | An empty pack is already the "nothing supplied" case. |
| `public ...Args` | `E_PACK_PUBLIC` | Packs are not members; index with `Args...[I]`. |
| Re-expanding a pack inside an already expanded pattern | `E_PACK_NESTED_EXPANSION` | The meaning (Cartesian or nested) is not first-order. |
| Elementwise pattern in a specialization pattern | `E_PACK_PATTERN` | Not deducible by first-order matching. |
| Expansion outside bracket arguments (calls, list literals, bodies, expressions) | Parse error | Packs are compile-time argument sequences only. |
| Expansion inside an index bracket (`xs[Args...]`) | `E_PACK_EXPANSION_CONTEXT` | Only template applications take argument sequences. |
| Whitespace inside `...[` | Parse error | Keeps expansion and indexing conflict-free (D1). |
| Fold expressions | No syntax exists (ordinary parse error) | Covered by recursion and `pack_length`. |
| Runtime variadic functions/predicates; packs in function parameters | No syntax exists | Draft boundary: functions do not gain template headers. |
| Named template arguments, skip markers | No syntax exists | Draft defaults rule. |
| Qualifier / type-ascription syntax | No syntax exists | D7. |
| Proving constraint implication beyond token identity (family signatures) | `E_FAMILY_SIGNATURE` | H2 rule 3: today's conservative proof is kept. |

**status:** controlling language/acceptance source passage; no execution inferred

**Cites:** VariadicRules

## Requirement context and qualifications

These records carry contracts, invariants, boundaries, decisions and retrospective qualifications needed to interpret requirements.

### CaptureBoundary

*Boundary · [Gyld source](../../current/capture/purpose/boundaries.gyld.py)*

Author a source-qualified account of current GARNS under the agreed categories, using small linked files. Preserve prior capture and all existing source/reviews. No fixes, production switch, release, dependency change, MCP server or new review agents are authorised by capture.

**file max lines:** 150

**scope basis:** owner instructions in this conversation

### ProductionBoundary

*Boundary · [Gyld source](../../current/capture/purpose/boundaries.gyld.py)*

Phase-three implementation boundary covers GARNS native semantic producers, reports, graph/schema/import/views, PyO3, consumer adapters and synthetic tests. Grammar/parser semantics, upstream Taut and downstream private schemas remain reference-only. Separate manifest exceptions are the released compiler selection and existing arbitrary_precision feature.

**Cites:** ExactNumbers, TautReleaseSwitch, PhaseThree

### CoverageDeclaration

*Claim · [Gyld source](../../current/capture/purpose/boundaries.gyld.py)*

This captures the current resolver/application transition across all agreed categories, retaining full R1-R8 and D/H rule passages, causal ledger identifiers, graph coverage/probes, review findings, decisions and evidence qualifications. Source files remain authoritative for unexpanded language details. It is not a fresh whole-language correctness audit or a claim that every historic requirement has been independently re-adjudicated.

**coverage:** explicit principal-source extraction plus linked controlling references

**completion:** capture completeness is bounded by this declared corpus; unknowns remain explicit

**Cites:** CausalContract, ResolverPlan, VariadicRules, ArchitectureReview, TransportContract

### TransportSection1

*Contract · [Gyld source](../../current/capture/contracts/scope_provenance_and_acceptance_boundary.gyld.py)*

## Scope, provenance and acceptance boundary

The deliverable is one coherent GARNS graph contract covering existing public declaration/expression APIs, component namespaces, contextual field references, Surface projection and honest pending inspection. It incorporates the accepted ComponentTransport design (`f07930e9976830749d69a5a48155618d95c34eea`), the accepted LiteralTransport design (`96d92c68ced70a2b617ab158cef192633c0db994`), and the confirmed completeness findings below. Their unchanged requirements remain in force; the explicit supersession table here identifies changes. This document replaces the earlier append-only normative sections of this NamespaceReference draft.

Potential implementation is limited to GARNS-owned schema/generated records, same-session native fact bridges, publisher/importer/immutable views, and existing Python graph bindings. **The installed released `taut-proto==0.11.1` compiler/runtime and grammar remain reference-only. Sibling Taut source checkouts are not build or review inputs.** The independently authorized release switch is pinned at root `60262712dcedc0fc27edfe37845932d5f9621ac5`, GARNS `0dbd82a2f165c2e7d1d4cd4f9452c3866fe85ebf`. Existing supported enum/message/nullable-reference/sequence generation routes suffice for the proposed wire deltas; no dependency change is demonstrated necessary. There is no query execution, provider backend, new workflow semantics, Python checker fallback, second resolver run or generic dynamic-message payload.

Both review axes must return GO on the replacement contract before the user-authorized implementation proceeds autonomously. A design GO is not source acceptance. Full acceptance requires the API coverage matrix, actual-source/live/imported tests, corruption checks, migrated current-format JSON goldens and source review. The wire choices below are normative design decisions. Their producer and source-to-import tests are implementation acceptance obligations, not claims that the unfinished producers already exist. An unwired existing field does not justify a new field by itself.

**source heading:** Scope, provenance and acceptance boundary

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### TransportSection2

*Contract · [Gyld source](../../current/capture/contracts/confirmed_probes_and_requirements.gyld.py)*

Full source-qualified text is retained in the linked TransportSection2Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Confirmed probes and requirements

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Cites:** TransportContract, TransportAcceptance

**Constrains:** NativeCompletion

### TransportSection3

*Contract · [Gyld source](../../current/capture/contracts/one_wire_proposal_and_unchanged_existing_routes.gyld.py)*

Full source-qualified text is retained in the linked TransportSection3Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** One wire proposal and unchanged existing routes

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### TransportSection4

*Contract · [Gyld source](../../current/capture/contracts/ownership_canonical_members_and_contextual_reference.gyld.py)*

Full source-qualified text is retained in the linked TransportSection4Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Ownership, canonical members and contextual references

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Cites:** TransportContract, TransportAcceptance

**Constrains:** NativeCompletion

### TransportSection5

*Contract · [Gyld source](../../current/capture/contracts/namespace_domains_lookup_rows_and_pending_inspection.gyld.py)*

Full source-qualified text is retained in the linked TransportSection5Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Namespace domains, lookup rows and pending inspection

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### TransportSection6

*Contract · [Gyld source](../../current/capture/contracts/surface_projection_with_one_complete_rule_set.gyld.py)*

Full source-qualified text is retained in the linked TransportSection6Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Surface projection, with one complete rule set

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Cites:** TransportContract, TransportAcceptance

**Constrains:** NativeCompletion

### TransportSection7

*Contract · [Gyld source](../../current/capture/contracts/expressions_constants_and_occurrence_observations.gyld.py)*

Full source-qualified text is retained in the linked TransportSection7Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Expressions, constants and occurrence observations

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### TransportSection8

*Contract · [Gyld source](../../current/capture/contracts/native_facts_are_prerequisites_not_serializer_repair.gyld.py)*

Full source-qualified text is retained in the linked TransportSection8Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Native facts are prerequisites, not serializer repairs

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Cites:** TransportContract, TransportAcceptance

**Constrains:** NativeCompletion

### TransportSection9

*Contract · [Gyld source](../../current/capture/contracts/complete_api_declaration_coverage_ledger.gyld.py)*

Full source-qualified text is retained in the linked TransportSection9Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Complete API/declaration coverage ledger

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Cites:** TransportContract, TransportAcceptance

**Constrains:** NativeCompletion

### TransportSection10

*Contract · [Gyld source](../../current/capture/contracts/import_integrity_identity_and_compatibility.gyld.py)*

Full source-qualified text is retained in the linked TransportSection10Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Import integrity, identity and compatibility

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### TransportSection11

*Contract · [Gyld source](../../current/capture/contracts/supersession_and_required_review_package.gyld.py)*

Full source-qualified text is retained in the linked TransportSection11Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.

**source heading:** Supersession and required review package

**status:** saved contract passage; accepted tuple is distinct from later dirty clarifications

**implementation status:** specified, not proof of producer completeness

**Constrains:** NativeCompletion

**Cites:** TransportContract, TransportAcceptance

### DeclarationAndUse

*Invariant · [Gyld source](../../current/capture/meaning/distinctions.gyld.py)*

Canonical declaration/application identity may be shared while each use retains nested argument origins and formal associations. Occurrence encoding remains an explicit open design question after the reviewer comparison.

**Cites:** ArchitectureComparison, TransportContract, GreenfieldProposal

### OwnerKinds

*Invariant · [Gyld source](../../current/capture/meaning/distinctions.gyld.py)*

Physical declaration owner, instance parent, namespace provider, resource role owner and identity-carrier target are distinct. First.direct may satisfy First.IdentityRole while its identity[Other] carrier yields Other.

**Cites:** TransportContract, GreenfieldProposal

### NamespaceOutcomes

*Invariant · [Gyld source](../../current/capture/meaning/distinctions.gyld.py)*

Known absence, inaccessible, ambiguous, pending and unsupported outcomes are distinct; known-name rows take precedence over pending remainder, and import cannot choose a semantic winner.

**Cites:** TransportContract

### LiteralObservation

*Invariant · [Gyld source](../../current/capture/meaning/distinctions.gyld.py)*

Runtime literal payload/type observations are independent. False and zero remain present; missing type, null literal, no-value body and unsupported computation are distinct.

**Cites:** TransportContract

### SnapshotTrust

*Invariant · [Gyld source](../../current/capture/meaning/distinctions.gyld.py)*

Live and imported views read immutable published data. Structural import consistency is not proof that compiler facts match original source; a supplied snapshot must state that trust boundary.

**Cites:** TransportContract, GreenfieldProposal

### SyntaxAndLinking

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

Canonical grammar and immutable positioned CST feed declaration collection, lexical scopes and import/export linking. Capture does not alter parser behaviour.

**Cites:** CstContract, FrontEndStructure

### SchedulerAuthority

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

Shared scheduler owns dependency execution, memoisation, cycle/limit handling and source semantic operations. Keys include meaning-changing bindings; caller evidence/diagnostic permissions stay outside shared producer identity.

**Cites:** CausalContract, SchedulerPhaseTwo

### CheckerAuthority

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

Native checking drives the same Session and retains typed facts for expressions, fields, types, resources, queries, requirements and target attachments. Selection-context preconditions matter.

**Cites:** ArchitectureComparison, ArchitectureReview

### PublisherAuthority

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

Publication consumes native facts and retained observers into owned arenas and metadata. It must not infer semantics, rebind arguments or run a parallel checker. Required closure/demand policy must be explicit.

**Cites:** ArchitectureComparison, TransportContract

### ImporterAuthority

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

Importer checks discriminators, categories, links, ownership, namespace closure, cycles and coverage claims across unused as well as reachable records, without resolution or evaluation.

**Cites:** ArchitectureReview, TransportContract

### ConsumerAuthority

*Contract · [Gyld source](../../current/capture/architecture/responsibilities.gyld.py)*

PyO3 and Python graph/report interfaces project the Rust product and preserve existing public call shapes. Production switch requires rebuilt-extension acceptance, not prepared adapters alone.

**Cites:** ArchitectureReview, PhaseThree

### SingleSchedulerDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Adopt one Rust production resolver driven by the shared scheduler; legacy routes are migration debt, Python semantics only an oracle/orchestration after final cutover.

**status:** accepted operator D-31

**Cites:** SchedulerPhaseTwo, OperatorDecisions

### GraphContractDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Rust owns the graph while preserving existing public graph contracts and explicit generic dependencies; port remaining semantics by area after the scheduler foundation.

**status:** accepted operator D-32(a), D-33(a)

**Cites:** OperatorDecisions

### SingleGraphFormatDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Support one current format and migrate the 22 goldens. No dual-reader or migration adapter is required.

**status:** accepted later operator amendment

**Cites:** TransportAuthority, TransportAcceptance

### ReleasedTautDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Use installed taut-proto 0.11.1 for development generation; source checkout detached, ordinary builds consume generated files.

**status:** operator-directed switch, recorded verified

**Cites:** TautReleaseSwitch

### ExactJsonFeatureDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Enable only the existing serde_json arbitrary_precision feature; no crate/version change and no expanded graph scalar category.

**status:** explicit operator exception

**Cites:** ExactNumbers

### PhaseTwoClosedDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Accept scheduler migration after separately authorised zip repair at 23c5bc19; scope and incremental verification remain bounded.

**status:** accepted historical checkpoint, not current whole-tree acceptance

**Cites:** SchedulerPhaseTwo, ZipAcceptance

### TransportDesignClosedDecision

*Decision · [Gyld source](../../current/capture/decisions/adopted.gyld.py)*

Accept consolidated transport design at GARNS e6415e8 and root 4aa776bf; release implementation authority after GO without claiming source acceptance.

**status:** accepted design only

**Cites:** TransportAuthority, TransportAcceptance

### Supersession

*Ruling · [Gyld source](../../current/capture/decisions/supersession.gyld.py)*

D-31/scheduler acceptance supersede old recursive-driver and permanent fallback descriptions. The single-format ruling supersedes v1 readers/producers/downgrades and parallel goldens in historical component/literal/implementation notes. Current snapshot observations supersede old progress counts only for the inspected properties. A document title or modification timestamp alone does not establish authority.

**Cites:** TransportAuthority, SchedulerPhaseTwo, OperatorDecisions, TransportAcceptance

### PythonAcceptanceUnverified

*Evidence · [Gyld source](../../current/capture/evidence/acceptance_limits.gyld.py)*

The independent review ran no Python tests because its .venv had no extension. Other historical wheel results concern intermediate snapshots. No current-source production-schema acceptance pass is asserted.

**result:** unverified for captured combined tree

**Cites:** ArchitectureReview, SchemaAcceptance, PhaseThree

**Assesses:** SchemaAcceptanceCheck

### AcceptanceContract

*Contract · [Gyld source](../../current/capture/delivery/acceptance.gyld.py)*

Cutover acceptance includes a rebuilt ABI3 wheel; source/live/imported probe matrix; the required Rust suites and negative imports; all 22 frozen current-format goldens preserving semantic assertions; publication growth; production check/analyze/graph routes with Python semantic imports blocked. Required generic/pending coverage remains under D-32. Some gates depend on open choices; no current completion verdict is derived.

**Constrains:** NativeAcceptance, GoldenMigration, ConsumerSwitch

**Cites:** ArchitectureReview, OperatorDecisions, PhaseThree

### DependencyCoverage

*Claim · [Gyld source](../../current/capture/delivery/dependency_limits.gyld.py)*

Links record concrete necessary dependencies identified in this capture, not a proof that the task graph is exhaustive. In particular graph ownership and pending interpretation differ from schema field availability; a missing edge is not proof of independence.

**coverage:** partial dependency analysis, explicit unknown

**Cites:** ArchitectureComparison, ArchitectureReview

### GoldenDefinitionLesson

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/lessons.gyld.py)*

The earlier golden format existed but the required semantic product and assertions were insufficiently established. The owner identified this as enough to pause and define the deliverable, without predicting every later defect. This is a retrospective discovery, not a claim it was explicit from the start.

**status:** source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority

**Cites:** ArchitectureReview, CapturePractice

### IntegrationLesson

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/lessons.gyld.py)*

Consumer graph production was treated as final wiring although large semantic/provenance/publication obligations remained. Capture missing work packages and definition readiness rather than infer completion from phase names.

**status:** source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority

**Cites:** ArchitectureReview, GreenfieldProposal, PhaseThree

### EvidenceScopeLesson

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/lessons.gyld.py)*

Scheduler component and growth passes do not prove graph component or publisher growth gates. Preserve suite name, snapshot and scope; a test count alone is not readiness.

**status:** source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority

**Cites:** ArchitectureReview

### ParallelismLesson

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/lessons.gyld.py)*

The owner requested preserving completed work and consolidating later implementation review. Shared unsettled representation decisions must not be independently invented by parallel workers. File boundaries should minimise concentrated edits and keep new authored files at most 150 lines.

**status:** source-attributed retrospective lesson; do not backdate discovery or infer new implementation authority

**Cites:** CapturePractice, PhaseThree

### CaptureLimits

*Finding · [Gyld source](../../current/capture/risks/limits.gyld.py)*

This capture preserves the principal requirements and disputed claims but does not independently re-prove every language rule, inspect all implementation paths or execute fresh runtime tests. Source-pinned historical test claims remain historical. Derived completeness and task ordering remain conditional on recorded scope. No repair is authorised merely by being captured.

**classification:** coverage and evidence limits

**Cites:** ArchitectureReview, CapturePractice

### ReclassifyMajorWork

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/cost_controls.gyld.py)*

The owner identifies failure to recognise a major work package as the primary planning failure, not merely a missing individual test.

**consequence:** expose newly discovered architecture/product work before describing it as final integration

**status:** owner-endorsed discussion principle; no new source changes authorised

**Cites:** CaptureReviewDirection, GreenfieldProposal

### BoundChurnAndParallelism

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/cost_controls.gyld.py)*

Preserve architectural knowledge and stable contracts; avoid repeated whole-codebase digestion and independent redesign by parallel workers.

**consequence:** reassess parallelism after in-flight work; justify substantial replacement and measure capability gained

**status:** owner-endorsed discussion principle; no model reassignment or new agent dispatch by capture

**Cites:** CaptureReviewDirection, PhaseThree

### ModelDisclosure

*RetrospectiveRequirement · [Gyld source](../../current/capture/retrospective/cost_controls.gyld.py)*

Report model assignments before future dispatch and consolidate implementation review rather than review every completed piece.

**status:** recorded owner direction; no reviewers launched here

**Cites:** PhaseThree

## Capture-practice requirements

### AuthoritativeCapture

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

Gyld SHALL hold the adopted authored account of this capture practice, including decision-relevant rationale. Generated documents SHALL be views, not independently edited competing authorities. Existing source proposals/reviews remain preserved evidence.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** ReasoningDocument

### PreserveNarrative

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

The capture SHALL retain why, alternatives, assumptions and consequences alongside explicit typed links. Facts needed by a mechanical check SHALL not exist only in free narrative.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** ReasoningDocument

### ExplicitPrerequisites

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

A deliverable SHALL identify consumer, purpose, required semantic content, representation/interface and acceptance meaning, plus material unanswered definition questions. Definition, implementation and completion prerequisites SHALL remain distinct.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** FinalProposal

### QualifiedEvidence

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

Requirements, target assertions, observations and derived conclusions SHALL be distinct. Evidence SHALL state claim, scope, source identity, context and limitations. Unknown SHALL not become pass, false or zero.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** FinalProposal

### Provenance

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

Adopted additions SHALL retain their reviewer or owner source. A reviewer recommendation SHALL not itself be recorded as an owner ruling.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** OwnerDirection

### PreserveReviews

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

Reviewed content SHALL remain identifiable and unchanged. Later changes SHALL use a new revision or superseding ruling rather than redirect an old review to changed material.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** ReasoningDocument

### ScopeBoundary

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

This phase SHALL capture only the use-of-Gyld practice and its requirements, rationale, vocabulary and adoption. Actual GARNS situation, full requirements and retrospective capture are a subsequent phase requiring continuation.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** OwnerDirection

### NoSidePilot

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

The ongoing GARNS development SHALL be the trial. No separate miniature pilot or prior proof-of-utility project is required. Observe usefulness and limitations during the real work.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** OwnerDirection

### HonestMechanics

*Requirement · [Gyld source](../../capture/garns.gyld.py)*

Structural capture validation SHALL not be represented as requirement satisfaction, semantic completeness or executable early-warning support. Missing required tool capability SHALL remain explicit.

**normative force:** shall

**adoption:** owner-authorised capture practice; conformance requires evidence

**Cites:** ReasoningDocument
