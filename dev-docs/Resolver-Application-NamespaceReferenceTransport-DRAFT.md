# Namespace projections and contextual references — combined design draft

Status: one combined pending protocol amendment, design only, 2026-11-03. This document authorizes no schema, generated, runtime, checker, parser or dependency implementation. It amends the accepted component transport and coordinates with the accepted literal transport as one pending namespace/reference protocol revision. The Surface section below identifies the exact component clauses superseded; all other existing requirements remain in force. Relation, governed-resource reference context, and Surface projection are reviewed together, not as independent review gates.

## Boundary and demonstrated requirement

Deliverable: a GARNS-owned representation for the declared row/key/query of Source/View relations, contextual field identities returned through Source/View and governed Target namespaces, and the existing public Surface namespace projection. Governed targets reuse their existing ResourceDetails and Resource API. This task changes only this document. Potential implementation components, after review, are the GARNS schema/generated records, same-session checked-fact publication, immutable graph/import validation, and existing native Python wrappers. Upstream Taut/compiler/runtime, dependencies and grammar are reference-only. No provider backend, query execution, placement or new public relation ABC is proposed.

The existing API behavior was rechecked with the source-only adapter and this synthetic source, parsed with the normal parser and logical path `/tmp/synthetic-relation-namespace.garns`:

```garns
world App {record Row {id:Integer} source Items of Row {key(id)}}
create App as app
build mainBuild {world app}
```

| Lookup | Existing result |
| --- | --- |
| `find(("Items",))` | `_Declaration`, kind `source`; it has no `row_type` property and is not a Resource. |
| `find(("Row","id"))` | `_Field`, type Integer, no role owner. |
| `find(("Items","id"))` | `_Field`, type Integer; same original field symbol, environment, instance, logical path and origin as Row.id, but role owner is Items and public identity differs. |

The governed-resource route was also rechecked with this valid fixture (the allocation mode is required by the grammar):

```garns
world App {record Row {id:Integer}
  resource Rows of Row {identity(id) supplied unique(id)}}
create App as app
build mainBuild {world app}
```

`find(("Rows",))` is `_Resource`, kind `target`. `Rows.fields()[0]` equals canonical `find(("Row","id"))`. `find(("Rows","id"))` is a Field with the same symbol/type/origin but role owner Rows and a different identity. The same result was observed with `extern resource`. Resource.fields must keep canonical field identity; public field lookup must retain the contextual identity instead of replacing one route with the other.

Both field paths are `("app","Row","id")`; source coordinates and display paths cannot distinguish these references. `frontend/model.py::Ref.identity` includes `role_owner.identity()`. `frontend/resolver.py::member` attaches the actual governed Target/Source/View receiver when it selects a field through that namespace. This is an observable identity distinction, unlike a context-method callee that normalizes to its canonical callable identity.

A second synthetic probe used `record Detail {value:Integer}` and `record Row {id:Integer;detail:Detail}`. `Items.detail` has role owner Items; `Items.detail.value` has no role owner and equals the canonical nested field reference reached through `Row.detail.value`. The context belongs to the direct relation field selection; it must not become a sticky annotation on every later field in a path.

A cross-owner/generic-row probe checked the delegation invariant independently of the same-world example:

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

For Items.field, Copy.field and Rows.field, comparison against `find(("data","Row","field"))` confirmed the same original symbol, `T=Text` bindings/environment, empty arguments, **data** instance, `("data","Row","field")` path, original field origin and declared type Text. Each role owner was the exact corresponding App declaration, with **app** instance and empty bindings, and each contextual field identity differed from the canonical field. Resource.fields remained canonical. Thus delegation is to the exact selected row-field reference, never to a field rebound into the Source/View/Target owner's environment or instance. This is required evidence for the shape, not an assumption inferred from matching names.

The installed native graph wheel used for the probe explicitly rejected the first program with `E_GRAPH_UNSUPPORTED: selected component member is not yet published`. Current source scaffolding that classifies Source/View as `CheckedResource` would also change the public wrapper class if exposed. Neither is parity. The existing grammar already admits governed resource identity/allocation, source/key and view/select forms; no grammar extension is necessary.

## Minimal coherent representation

Use the single coordinated, unreleased v2 GARNS schema. Do not create a second incompatible format called v2. Field/enum tag numbers are deferred to routine allocation after this shape is reviewed, without reusing existing numbers.

Add one declaration-view arm, `relation`, with a `RelationDetails` payload:

| Field | Typed meaning |
| --- | --- |
| `declared_row` | Required declaration NodeRef for the exact checked declared row, retaining nominal/constrained identity and captured bindings. |
| `key_paths` | Ordered list of existing NamePath messages, each with nonempty authored name components. It is the checked declared collection key, not a resource identity/allocation clause. |
| `query` | Nullable ExpressionRecord NodeRef. Null for Source, required for View; the actual checked query root in the shared expression arena. |
| `forwarded_fields` | Required sequence reference of the contextual field-reference facades described below, in checked row-field order. It contains graph links rather than cloned row declarations. |

Only actual Source/View declarations select `view=relation`. Governed resources retain their existing ResourceDetails and Resource wrapper. Source/View remain ordinary Python `Declaration` instances with their actual `.kind`, name, path, bindings and origin. They do not acquire Resource's `row_type`, `fields`, `identity_paths`, constraints or target-name public API merely because their private transport payload records a row. Rust may use private relation accessors for serialization/lookup; adding a public relation class or properties would be a separate API proposal.

The existing ComponentViewRecord `definition` role exposes each Source/View relation namespace and governed Target field namespace. Its facade is the bound Source/View or governed Target declaration; `component=null` does not fabricate a new creation. The namespace facade's immediate declaration owner is its actual containing selected component/body facade, and its source-definition reference is the separate context-independent declaration descriptor. The contextual references defined below contribute its immediate forwarded-field candidates without becoming directly authored members. Every governed Target uses this recorded namespace route for public field lookup; the field-only fast path must not bypass it and return a canonical field. A target with an empty forwarded-field domain has a valid empty namespace, not a fabricated field. The terminal Target lookup remains the same Resource declaration and Resource.fields remains canonical.

## Contextual field-reference facade

Add two nullable fields to DeclarationRecord: `referent` and `role_owner`. They form a pair: either both are absent, or both are present. These are exact reference relationships, not alternative uses of alias_target, template bindings, component ownership or source spans.

For the paired case:

- The record has logical `kind=field` and existing `view=field`. `referent` selects one ordinary, noncontextual Field declaration; that referent has both pair fields absent and retains its real owning record and interpretation view.
- `role_owner` selects the exact bound Source/View declaration with RelationDetails, or governed Target declaration with its existing ResourceDetails. It can have different captured bindings or a different created instance from another relation with the same spelling. The role owner is a declaration, not a new component or an invented template actual. No relation payload is attached to a governed Target.
- The facade's `owner` and `component_view` are null. It is a contextual reference, not another physical field owned by the record or relation. The canonical field's real ownership is reached through referent. Its alias_target and constant_value are null. It owns no default_expressions or policy_expressions routine sequence; those sequences remain on the canonical field.
- The facade's required name/path/origin, field declared_type and generic declaration metadata match its referent. Public getters delegate to the referent; link-valued metadata retains those same referenced identities. Its authored origin is the canonical row-field origin, not the Source clause or query occurrence. Query/expression syntax separately preserves the use-site span.
- The facade is exposed through the existing Python Field wrapper. Its declared_type, name, path, bindings, arguments, template requirements, target attachments and origin agree with the canonical Field; only its reference identity additionally includes the actual role owner. No second mutable field object model or Python resolver is introduced.

### Complete contextual-reference domain and reverse index

Routine metadata uses the existing field routine sequences `default_expressions` and `policy_expressions`; this amendment requires no singular `FieldDetails.default_expression` wire field. A contextual facade does not acquire ownership of either routine sequence. If the existing public `default_expression` convenience property is retained, it delegates to its canonical referent's metadata, as do the corresponding public routine observations. An absent owned sequence and an explicitly allowed canonical empty sequence are distinct valid encodings under the existing payload contract, not evidence that the canonical public property is absent. In particular, a facade's empty owned sequence must never mask a nonempty canonical default/policy observation. No copied expression roots, new routine schema, or unrelated policy implementation is proposed.

For each eligible role owner O, derive its ordered **canonical forwarded-field domain** from typed metadata: Source/View use their exact declared row and the recorded row/carrier/data-namespace field links; governed Target uses its existing canonical ResourceDetails.fields and row/carrier links. Preserve the declared nominal row identity. Derivation follows recorded links and field order only; it does not evaluate a refinement or redo name resolution. ResourceDetails.fields remains the canonical sequence used by Resource.fields, even when its declared row is a constrained nominal whose own field list is empty.

Build a reverse index from **all** paired declarations, including otherwise unused records, keyed by `(role_owner identity, referent identity)`. For every canonical field F in O's domain there must be exactly one contextual facade C with C.role_owner=O and C.referent=F. No extra pair, duplicate pair under another node ID, missing field mapping, or owner outside the supported Target/Source/View categories is accepted. Thus an absent facade is malformed evidence, not a public name miss. The ordered contextual domain is obtained by mapping the canonical domain through this complete index.

Source/View `RelationDetails.forwarded_fields` must equal that ordered contextual domain exactly, with no omissions, extras, duplicates or permutations. Governed Target requires no new ResourceDetails payload field: its contextual domain is derived through the same checked reverse index while its existing fields sequence stays canonical. This is a shared mechanism, not two classes of field identity. A Source forwarding a governed resource's row does not chain contextual facades: its referent is always the original canonical field, with its own Source role owner.

A pair `(canonical referent identity, actual role-owner identity)` is interned once per graph. Two aliases or two borrowing worlds reaching the same selected Source/View/Target reuse the same contextual facade. Distinct role owners forwarding the same record field produce distinct contextual identities while sharing the canonical field/type. An alias to a contextual field preserves that facade as its selected target; it must not normalize it to the canonical field merely because their visible metadata agrees.

The facades do not appear in TypeDetails.fields, do not become direct ComponentView.members, and are not inserted into World.declarations. The physical Row.id remains the record's unique owned field and ordinary inventory member. Source/View and governed Target themselves remain ordinary component inventory declarations, in the accepted authored ordering. A contextual facade appearing in an owning field list or direct-member list is malformed rather than a second ownership route.

## Checked-fact route and actual missing hooks

The existing supported native route has been inspected before proposing additional schema. `CheckedFacts.relations` already carries RelationFact with `relation`, exact `row`, `row_environment`, ordered `key`, direct/closure dependencies and report evidence. RuntimeChecker.relation_query already emits ExpressionFacts and stores a typed QueryFact keyed by its actual root; query facts retain selected input, joins, filters, projections and key lineage. The payload types needed for an expression link are already available.

Two missing publication hooks are concrete:

1. RelationFact currently has no typed query-root or forwarded-field/reference-context field. `finish_relation` computes a query root, but its View report path currently records unsupported portable query serialization and returns before caching a successful View RelationFact. A graph publisher cannot recover an accepted View fact by inspecting the report's dynamic JSON, scanning the query CST, independently checking it, or resolving it again.
2. PublicationLookup currently returns selected source and canonical target terms; Source::MemberOrigin's row fallback recursively returns the canonical row field. ExpressionFact similarly records a canonical reference term without a relation role-owner reference. Those shapes cannot distinguish Row.id from Items.id even though the original receiver and checked member operation determine the distinction.

The minimum native addition is typed same-session evidence: a successful Source/View relation fact supplies its actual `query_root: Option<usize>`, and successful Target/Source/View checking/publication supplies ordered contextual member facts such as `{referent: TermId, role_owner: TermId}`. These can be shared checked member-selection facts keyed by the actual role owner; Source/View RelationFact and governed ResourceFact consume the same evidence rather than inventing incompatible context representations. Public lookup and expression-name occurrences that select such a member carry that exact contextual selection, separately from the canonical result type. The scheduler/checker must record it from the actual successful governed-resource/relation member operation and captured row environment, including any checked identity/carrier forwarding that led to that operation. Publication consumes these facts; it must not infer role ownership from a receiver's display kind/name, a field-path prefix, or an independently enumerated row type.

This is an additive checked-fact contract, not necessarily a new Term variant. The source checker owners must establish whether retained member-operation/occurrence evidence suffices for every admitted use; if a semantic operation itself requires contextual field identity, that requirement must be retained in its real checked representation rather than patched only in the serializer. No graph implementation may silently substitute canonical identity merely because the present Term cache omits context.

The query root is the actual ExpressionFact arena index, with existing ordered children, exact references, runtime local binders/result types and syntax/token/source preservation. Source has no authored query and must not receive a fabricated empty query. View requires a successfully checked root. Report-only JSON evidence is not a new wire payload, and query report coverage must not be claimed complete merely because RelationDetails can link the checked expression. Typed projection/join/report-proof serialization remains assessed against its own report contract; this design does not authorize arbitrary dynamic-message transport or provider execution.

Until the missing typed fact/coverage hooks exist, publication fails explicitly for affected relations. A successful check or an unrelated report payload does not authorize manufacturing the missing facts. The limitation blocks complete Source/View graph parity, but does not invalidate the accepted component or literal designs.

## Immutable lookup, identities and cycles

For each root-world access context, the member domain of a Source/View/Target namespace includes the contextual facades from its complete derived forwarded-field domain, including names whose checked outcome is inaccessible or ambiguous. For these forwarded-field names this explicitly replaces the component draft's canonical resource-forwarded candidate with the corresponding contextual facade; the canonical field remains a structural row/Resource.fields link, not a second competing public candidate in that namespace. Ordinary record namespaces still use their canonical fields. Direct non-field/synthetic namespace members retain their separately checked metadata and outcomes; this mapping must not guess a new field from an arbitrary name. Existing contextual LookupRecords remain authoritative; fixed root_world, initial/member modes, complete immediate domains and exposed-context closure are unchanged. A found direct Target/Source/View field has selected_source/target equal to its contextual field facade (or follows an existing explicit alias/binding relation to it), and no namespace continuation of its own. Import checks its recorded relation/row relationships rather than rerunning visibility or type selection.

Resource.fields continues returning canonical fields directly; it never consults the contextual reverse index to replace their identities. A subsequent World.find field component follows the contextual facade's canonical referent declared_type and the existing type/carrier/namespace links, with the original public access context. It does not automatically carry the old relation role owner into the next canonical field; the nested probe above is the required behavior. If that next type is itself a relation, a later checked member selection may establish that new relation's own field context. Recursive record fields consume supplied path components and terminate by path length; owner, referent and pure alias/carrier validation use identity-set walks.

Contextual field identity uses a tagged semantic key `(contextual_field, referent identity, role_owner identity)`. Relation declaration identity continues to include its actual selected owner/view/bindings. Relation payload contents do not replace that declaration identity. Facade identity does not include source coordinates, lookup-path spelling, traversal indices, report JSON or a manufactured binding map. Inserting comments/blank lines updates origin/syntax only. Two identical field names at different canonical declarations or relation identities remain distinct.

Referent chains are prohibited: referent must be canonical and noncontextual, never another facade. Owner chains remain acyclic. Contextual references cannot own their referent or relation. Permitted record/query/reference sharing and field-type cycles remain links; no relation body or row is recursively copied to construct identity. A checked cyclic Source/View dependency still fails under the existing native rule, independently of representable graph-reference cycles.

## Validation and compatibility

Layered import/publication validation must cover unused records too:

1. Generated discriminator validation requires the relation arm and exact payload. Source/View cannot carry ResourceDetails or an unrelated declaration-view payload. Source query is null; View query targets an actual ExpressionRecord. Rows target the existing supported type/record/intent category, not a value, expression, component view or raw unselected metadata placeholder.
2. Pair fields are all-or-none and allowed only on field-view Field declarations. Role owner must be a bound Source/View relation facade or governed Target resource facade. Referent must be an ordinary canonical field with no contextual pair; dangling, wrong-category, self and chained referents are rejected. Public metadata/type/links must agree with referent; owned default_expressions/policy_expressions routines, alias/constant payloads and physical owner/component_view are forbidden on contextual facades. A routine-sequence field may be absent or reference the canonical empty sequence as permitted by the existing field payload contract; it may not contain copied/nonempty owned routines.
3. For every Source/View/Target, the complete reverse index has exactly one context facade per canonical forwarded field and no others, with actual role_owner equal to that selected declaration. Source/View forwarded_fields additionally equals the ordered derived index result; Target.fields remains the canonical row sequence, not the facades. Names/referents agree with the checked row-field domain/order through explicit row/carrier/data-namespace links. A constrained nominal declared row is retained; validators may follow its recorded carrier but never evaluate its constraint. The native checked row-field facts establish the published domain; import checks those structural links, not compiler correctness. Wrong-row referents, canonical fields substituted for facades, wrong relation roles, duplicates, missing/extra/permuted forwarded fields, or reciprocal omissions between owner domains and facade pairs fail import. A Target missing a required mapping fails even if its canonical ResourceDetails.fields remains intact; deleting both its contextual lookup row and facade is still rejected against that canonical domain.
4. Key paths are nonempty component paths through those canonical row-field/type links and preserve their checked order. No key evaluation or resource allocation interpretation occurs. A Source/View relation with no valid key/query evidence cannot masquerade as an empty complete namespace.
5. Metadata ownership/inventory validation distinguishes contextual references from owned fields: only canonical fields satisfy record ownership; only actual direct ordinary Source/View/Target declarations enter component inventories. Required contextual lookup rows and any typed suffix contexts remain complete; missing or mismatched evidence is E_GRAPH_FORMAT before exposing World.find. The accepted TypeError/LookupError/unavailable behavior and privacy boundaries do not change.
6. Query and expression links preserve category and checked owner/local context. A contextual NameExpression references the facade, while its result_type stays the actual canonical field type. Type/callee/lexical helper references do not acquire a relation role owner merely because they occur inside a query. None of these checks redoes semantic assignability, query projection, visibility winners or source resolution.

V1 JSON, its exact-field checks, typed constants and old owned-only behavior remain unchanged. The new relation arm and pair fields are v2-only; a document labeled v1 containing them is invalid. Old readers reject v2 explicitly. This is one coordinated unreleased v2 schema, not a sidecar or version relabeling. If v2 were released before this addition, it would require the next version. V2-to-v1 export must reject any relation/contextual-field result whose identity, payload or namespace behavior would be lost; it cannot drop the role owner or present Source/View as Resource. Existing generated messages, enums, nullable NodeRefs and sequences suffice; no upstream Taut or dependency change is demonstrated necessary.

## Acceptance matrix and related limits

Required synthetic tests, in both live and imported native graphs:

- The exact Source probe above: generic Declaration class/no row_type, real Source kind; canonical Row.id and contextual Items.id have matching observable metadata/type but different identity; repeated Items.id reuses identity.
- The governed Target probe: Resource.fields equals canonical Row.fields by identity, while World.find(Target.id) selects a distinct contextual Field; Target keeps Resource class/row/identity/constraint APIs. Source/View keep generic Declaration classes. Missing/extra/duplicate Target reverse mappings and deletion of both required facade+lookup rows fail against the unchanged canonical resource domain.
- Two Sources/Views/Targets forwarding one record produce distinct contextual references sharing one canonical referent; two aliases/two worlds reaching the same selected relation reuse it. Distinct same-path instances/bindings remain distinct.
- A checked View preserves its declared output row/key and actual query root, projection/filter/join children and binder references, with no source reparse, Python semantics or second checker run. An unsupported/missing query fact fails explicitly.
- A nested/recursive row distinguishes direct contextual selection from later canonical field traversal; no sticky role propagation, infinite expansion, ownership copies or extra inventory fields.
- Corrupt each category/owner/pair/referent/row/query/key/lookup relationship above, including unused facades and referent chains; preserve legitimate private-body references and deny public inaccessible lookup under the original root access context.
- Blank-line/comment/unrelated-declaration insertion preserves relation/reference IDs while origins update; JSON/generated Rust/Python/CBOR retain links and sharing; v1 fixtures remain unchanged and lossy downgrade fails explicitly.

Governed Target field-context parity is part of this proposal, using the same checked pair and complete reverse-index mechanism. It is not deferred as a future limitation. No broader public contextual-method identity change is proposed.

## Surface projection: the second namespace distinction in this combined amendment

The earlier accepted component shape distinguishes definitions, creations and owned bases, but it cannot represent a Surface facade while borrowing its canonical members without falsely claiming ownership. This is a confirmed part of the same pending protocol revision, not a separately accepted implementation or review shortcut.

### Actual public and native route evidence

A source-only probe used `module Data {public record Row {id:Integer} private record Secret {id:Integer}} world App {} create App as app build mainBuild {world app}`. `find(("Data",))` and `find(("Data","Surface"))` returned generic module Declaration views with the same name/path but different identity: their actual Ref.surface values were false and true. `Data.Surface.Row` returned the same canonical Row identity as Data.Row; `Data.Surface.Row.id` returned its canonical field. Data.Surface.Secret failed; the private member did not become public through projection. `Data.Surface.Surface` returned the same projected facade, rather than a new nested projection.

An empty Data module still had a real distinct Surface facade and idempotent Surface.Surface. An uncreated `Data[type T]` with a single ordinary body admitted Surface and its canonical generic Row without choosing T. An uncreated family with specializations and no selected common interface rejected Surface with the existing native-language diagnostic `E_FAMILY_SURFACE`; no selected instance/body may be invented to fill that gap. These cases distinguish a real empty contract, an inspectable generic definition, and an unavailable projection.

Formal/alias probes additionally used `module Data[type T] {public alias A=T}`, its `public type T` variant, and public/private/unmarked aliases of a public Row. Direct Data.Surface.T failed for unmarked T and succeeded for public T. Data.Surface.A succeeded in both cases and returned T: the visible source was public alias A, even when its dereferenced T target was not directly public. Public and unmarked ordinary aliases of Row succeeded; a private alias failed despite its public Row target. These observations require source-candidate partitioning rather than filtering or grouping by the final target's visibility/identity.

The native route already has a genuine `Term::Surface`; `source_task::surface_member` constructs it for eligible module references, and `member_context` returns the actual surface boolean alongside the selected body/environment. `member_identity_access` applies the surface public-contract boundary. The graph currently lacks a portable projection view/facade, and its public metadata bridge must retain that actual flag/term. Repeated Surface must be normalized to the already checked projection as in the old API; an absent current bridge is an explicit implementation gap, not permission to produce a second canonical component or assume the modifier is false.

### Exact additional shape and checked public-contract inputs

Add `surface_projection` to ComponentViewRole. Add nullable `projection_of` (a namespace ComponentView NodeRef) and a nullable inline `projection_members` list of ordinary messages `{name, public_sources}`. Name is one nonempty text component; public_sources is a sequence of raw canonical **source-candidate** declaration references, before alias or formal-binding dereference, and may be empty. Both fields are required/present only for surface_projection; every other view role leaves them null. The list is a complete canonical member-name partition, not a public-only subset. This adds no new NodeTag or physical membership-edge role.

The projection's `projection_of=V` names the exact **nonprojection** module namespace whose actual source term is projected. V can be a created, selected-base or uncreated-definition namespace, with its real captured environment. The projection records `definition=V.definition`, `component=V.component` (including null for an uncreated definition), and matching captured bindings. Its unique public module facade P is distinct from V.facade, has `component_view` equal to this projection view, and has no physical declaration owner. P's name/path/origin/bindings/arguments reflect the actual Surface reference to that same module; its identity adds projection status. There is no new component creation, template application, fabricated actual, owner reassignment or alias_target trick. Other published facets must come from that actual checked Surface reference rather than being silently recomputed or dropped.

A projection has no directly owned members, no component edges and no captured lexical fallback: `members=[]`, `edges=[]`, `lexical_scopes=[]`. Its projection_members are **borrowed namespace inputs**, not declarations it owns. They retain the exact canonical field/type/callable/module/relation identities, bindings and physical owners already published for V. In particular, projecting a module containing a relation does not add projection status to the relation's contextual field pair; selecting that same canonical relation and its member reuses the same role-owner pair identity.

The explicit name/source-candidate partition is necessary. Existing DeclarationRecord does not encode direct-member visibility, and an alias name need not equal its selected facade's name. An ID-only borrowed-member list would lose names or force import to infer visibility and resolution. The native publisher captures the surface-aware public eligibility of raw candidates; it cannot publish only successful names, only nonempty/public names, or names derived from selected target.name.

Let `D(V)` be the full **canonical member-mode name domain** derivable from projection_of V using the accepted member/alias/actual-edge/field inputs, explicitly excluding enclosing lexical fallback and intrinsic Surface. `projection_members` must have exactly one entry for every name in `D(V)`, and no extra names or duplicates. Source template formals belong to D(V), including unmarked/nonpublic formals. Each entry's public_sources is the checked subset of the canonical immediate **source candidates for that name** eligible in the public contract. A private or otherwise nonprojected name remains as an entry with an empty list; it must not disappear. Named-base aliases remain keyed by their actual alias names, with the canonical edge/facade candidate relationship preserved.

Import recomputes D(V) structurally and requires exact partition-name equality. It checks distinct typed source candidates and their name-specific membership/reachability in V, but does not redo compiler visibility, shadowing or winner rules. The projected lookup domain is precisely the names whose public_sources lists are nonempty, plus intrinsic Surface. Every such name requires its contextual lookup row; a partition entry with an empty list requires no public success/negative lookup row and cannot carry one. Private exclusion is therefore represented explicitly in the complete partition while public lookup still yields E_MEMBER. Unknown names outside D(V) also yield ordinary member misses, but missing partition entries are malformed transport.

This closes joint omission: deleting a public partition entry and its lookup row fails exact equality against D(V), even though neither public artifact remains. Deleting a private/unmarked-formal entry also fails, despite its legitimately empty public_sources. An empty partition is valid only when D(V) is empty. Deleting only the required lookup for a nonempty entry fails lookup completeness; emptying a complete canonical namespace's public-only subset is not an accepted way to manufacture an empty contract.

Raw source candidates and dereferenced results are separate facts. A public alias A to a private/unmarked formal T has partition A=[the alias declaration] and may have a found lookup with selected_source=A and target=T through its explicit alias/binding links. The T entry can simultaneously be empty. The target's visibility does not retrospectively make A private, and publishing T as A's raw source would be malformed. Likewise, public aliases with different names that select the same canonical target remain distinct partition entries; deduplicating by target identity must not erase a name. A found selected_source and ambiguous candidate evidence must come from that entry's public_sources; final target/continuation follow the already checked dereference relationships.

The partition's candidate eligibility and each lookup's winner/access outcome remain checked semantic facts. A forged change of an existing public_sources list to empty plus removal of the lookup is semantic-result forgery, not a mere omission the format claims to authenticate. Import proves complete coverage of all structurally declared canonical names and consistency of recorded links/outcomes, not source/compiler correctness. This distinction does not weaken the exact name-domain equality or required-row checks.

### Immediate domain, continuation and failures

For any eligible module namespace, `Surface` is an intrinsic member name contributed by this protocol, not an authored member or an owned/shared edge. Its actual checked outcome is either the corresponding projection facade or an explicit existing unavailable(pending/unsupported) result when the projection cannot be inspected without unresolved selection. This does not make a failed authored Surface use valid: check/analyze retain their real diagnostics, including E_FAMILY_SURFACE. The graph observation's unavailable query follows the accepted NotImplementedError/E_GRAPH_PENDING or E_GRAPH_UNSUPPORTED contract; it must not manufacture a selected namespace. Namespace kinds for which Surface is not supported do not gain that intrinsic name from this amendment.

A projection's public member-mode lookup domain is the nonempty-public_sources names in its complete canonical member-name partition plus intrinsic `Surface`. The partition itself still contains every name in D(V), including empty/private entries. The intrinsic is idempotent: P.Surface targets P and continues in the same projection view. Projection partition entries must not contain or redefine that reserved intrinsic name; it is excluded from D(V) and contributed separately. `projection_of` always points to a nonprojection namespace, so Surface.Surface is an observation cycle, not a chain of owning projections. Missing or mismatched available projection destinations fail import; no separate fabricated Surface declaration is used for an unavailable outcome.

Every public traversal into P uses member mode, even when an alias to P is found by the world's initial lexical lookup. The original root_world access context remains fixed. Each lookup **in the projection** additionally obeys the checked public-contract restriction: a name whose partition entry has empty public_sources (or a name outside D(V)) is E_MEMBER; a captured public candidate still inaccessible from the original root has the accepted inaccessible/E_VISIBILITY outcome. Public ambiguity remains E_AMBIGUOUS. No arbitrary candidate is returned as recovery.

A found projected member returns its canonical declaration/reference identity. If it is namespace-valued, continuation is its canonical namespace view, not a new projected copy. The Surface restriction therefore is not a sticky flag on arbitrary later fields: Data.Surface.Row.id follows Row's ordinary recorded field/namespace links with the unchanged original access context. Explicitly requesting a later eligible module's Surface establishes that module's own projection. No projected context restarts lexical fallback or obtains the provider body's private access privileges.

| Inspection | Required v2 observation |
| --- | --- |
| Data versus Data.Surface for an available ordinary/bound module | Distinct module facade identities; actual same selected definition/environment/created anchor. |
| Data.Row versus Data.Surface.Row, and qualified Row.id | Same canonical member/field identities and physical owners; no copies. |
| Data.Surface.Secret excluded by the public contract | LookupError/E_MEMBER; private source existence does not make it a public candidate. |
| A captured projected public name inaccessible to the original root | Recorded inaccessible result, LookupError/E_VISIBILITY; no access-context replacement. |
| Empty canonical module namespace | Real projection facade with an empty complete partition; Surface.Surface remains idempotent. |
| Canonical namespace containing only private names | Complete partition retains every name with empty public_sources; no projected user lookup rows, and Surface.Surface remains idempotent. |
| Public template formal T | T entry contains its raw formal descriptor; found target is its checked actual or dependent descriptor, without fabricated substitution. |
| Unmarked/nonpublic template formal T | T entry is retained with empty public_sources; direct projected T is E_MEMBER. |
| Public alias A to unmarked/private T | A entry contains raw alias A; found selected_source=A and target=T through explicit alias/binding links. T's own entry can remain empty. |
| Public or ordinarily public unmarked alias selecting Row | Separate alias-name entry with raw alias source; target is canonical Row, not a copied projected Row. |
| Private alias selecting public Row | Alias name retained with empty public_sources; public target does not make the private alias projectable. |
| Ordinary uncreated generic definition with an inspectable contract | Real projection, no created component or default substitution; preserve actual dependent definition references. Any deeper unsupported selection is explicitly unavailable. |
| Uncreated specialization family with no implicit common surface | No fabricated projection/body selection; graph query unavailable under the existing pending/unsupported API, while source checking preserves E_FAMILY_SURFACE. |
| P.Surface.Surface | Same P identity and member continuation, finite path consumption. |
| Missing required projected lookup row, wrong canonical member, wrong continuation, forged owner or projection chain | E_GRAPH_FORMAT during import, before any public view. |

### Projection identities, ownership, inventory and cycles

The semantic projection-view key is `(surface_projection, projection_of semantic view identity)`. Its facade key is tagged separately from the canonical facade and depends on that projection identity. Coordinates, report JSON, full member payload contents and traversal ordinals are excluded. The canonical namespace identity is defined independently; adding the Surface observation does not change it. Comments/blank lines update origins while preserving keys. A different selected definition, instance or captured actuals produces a different underlying view and projection. Repeated requests for the same projection share the same facade/view.

The projection_of link is non-owning and may never be self-referential or point to another projection. Its component/definition/bindings and public facade metadata must agree with the underlying actual module reference. Borrowed candidates retain their original owners; projection members cannot appear in owning member/field lists as clones. No projection edge is inserted into owned-base, owned-creation, shared-base or supplied-component sequences. Thus declaration-owner and creation/inheritance DAG invariants remain unchanged. Lookup continuation/reference cycles such as P.Surface=P remain legal and terminate by finite supplied path plus exposed-context identity sets.

Projection views do not add component inventory reachability. World.declarations continues to derive exactly the canonical component/data closure from the accepted component rules, never following projection_of, projection_members or lookup targets. The projection facade itself is a lookup helper rather than an ordinary authored body member and is excluded. An actual ordinary record/resource/relation/callable reached through canonical component membership retains its existing inventory position; merely observing it through Surface does not insert it again. Neither uncreated definition bodies nor public lexical helpers are promoted into world inventory by projection.

### Exact accepted-component clauses superseded by this amendment

These are explicit changes to the accepted ComponentTransport-DRAFT shape and validators, not exceptions left to an implementer:

1. **Proposed minimal extension, ComponentViewRecord role/fields:** add surface_projection plus the paired projection_of/public-contract input fields above. The created_primary/owned_base/definition meanings otherwise remain unchanged.
2. **Facade ownership and view authorization:** the rule that ordinary direct members belong to a view's facade does not apply to projection_members, which are borrowed namespace inputs. P has no physical owner, but its own denoted namespace inverse still satisfies `P.component_view=projection view` and `view.facade=P`. No canonical member owner changes.
3. **Derivable domain and exposed-context closure:** projection contexts require an exact partition of the full canonical member-name domain (excluding lexical fallback and intrinsic Surface), with checked public_sources lists possibly empty. Their public lookup domain uses its nonempty entries plus intrinsic Surface; eligible canonical module contexts contribute that intrinsic too. They never use initial-mode lexical scopes. Found member continuation returns canonical contexts, while the intrinsic self-continuation returns P. Required-row completeness and fixed root_world remain mandatory.
4. **Exact component inventory closure:** projection_of, projection_members and projection facades introduce no inventory traversal or emitted declaration. Existing canonical component/data authored order and per-world deduplication remain exact.
5. **Identity, ordering and validation:** add the explicit projection semantic key and borrowed-reference/category checks; permit idempotent lookup/reference cycles while forbidding ownership changes and projection_of chains. Import checks structural evidence and recorded outcomes, not semantic visibility winners or source correctness.
6. **Existing resource-forwarded domain rule:** as stated in the contextual-reference portion of this combined amendment, direct Source/View/Target field lookup uses contextual facades from the complete reverse index; Resource.fields and physical record fields stay canonical. Surface borrowing reuses those actual selected relation/resource identities and does not allocate another role-owner context.

7. **Named inherited bases and captured-binding ambiguity:** the named-base-only-alias/unqualified-exclusion statement in accepted ComponentTransport clause 76 is superseded by the Named-base amendment below. Every inherited base contributes its inherited member domain, whether named or unnamed; its alias is an additional qualified route. Canonical candidate identity does not erase distinct provider/definition/full-binding contexts, even when final actuals are equal.

The literal transport design's exact values, null semantics and constant/runtime-category boundary are preserved; its unconditional result-type requirement is explicitly amended by the Expression observability section below. V1 JSON remains unchanged and rejects these v2 additions. This is one coordinated unreleased v2 schema allocation with the relation facet/reference pair and Surface additions, not a sidecar, second v2 or permission to reinterpret old v1 ownership. V2-to-v1 export rejects any required projection/context identity or behavior that cannot be represented losslessly.

### Combined acceptance and implementation gate

The two review axes must assess this entire combined namespace/reference amendment, including its explicitly superseded component clauses, before production schema implementation. A design revision is not source acceptance. No field/tag allocation, generated source, runtime or scheduler modification is implemented by this document task.

Acceptance adds public/private, alias-qualified and bound/uncreated/empty Surface fixtures to the relation/Target matrices above. It verifies distinct facade identity, canonical borrowed member identity, real generic/dependent behavior, E_FAMILY_SURFACE provenance, unavailable inspection without fake selection, idempotence, complete projected lookup rows, unchanged root access, no lexical fallback, source-position-stable IDs, and no new inventory declarations. Corrupt projection targets, raw source candidates versus dereferenced targets, duplicated/missing canonical names (including empty/private/unmarked-formal entries), jointly deleted public partition-entry plus lookup, required-row deletion, empty partitions for nonempty canonical domains, copied owners, component anchors, bindings, facade inverses, continuations and projection chains, including unused projection records. Existing Taut enums/messages/nullable references/lists suffice; no upstream compiler, dependency or grammar change has been shown necessary.

## Expression observability amendment in this same pending revision

This section is part of the same combined two-axis namespace/reference review. It explicitly amends the accepted literal draft's stronger result-type clauses and clarifies structural namespace/callable result references. It adds no wire fields, value variants, source type rules or evaluation capability. Production implementation remains gated on review of the exact combined document.

### Confirmed old consumer observations

The source-only adapter was probed independently and coordinated with the native callable owner. The exact synthetic short-circuit fixture was:

```garns
world App {concept C = evaluate(false) and evaluate(1)}
create App as app
build mainBuild {world app}
```

C's existing constant_value was BooleanValue(false). Its condition root was a structural boolean_sequence with Boolean result_type. Walking the **full ordered raw syntax children** still visited two LiteralExpression instances: false returned raw Python bool False and number 1 returned Decimal('1'). Both literal result_type values were **None**, including the first, evaluated false literal and the skipped numeric literal. Their evaluate/group wrappers also had None. Independent `evaluate(false)`, `evaluate(true)` and `evaluate(true) or evaluate(1)` probes confirmed that literal value availability does not imply an observed result-type reference in condition traversal. Missing types are not restricted to unvisited branches.

A second exact fixture was `world App {predicate check(x:Integer)=x>0 predicate test()=check(1)} create App as app build mainBuild {world app}`. The complete call path was CallExpression with Boolean Type result; its raw callee `name` child remained a **structural Expression**, whose result_type was the actual predicate check Callable declaration. That child was not a NameExpression and did not dispatch visit_name. The number argument's LiteralExpression had Integer Type result in this runtime-expression route.

A qualified-call probe used `module Data {public predicate ok(x:Integer)=x==1} world App {public create Data as data operation run(){returns {data.ok(1)}}} create App as app build mainBuild {world app}`. The raw data prefix was structural with result_type equal to the actual instance:data generic Declaration; the member prefix was structural with predicate:ok Callable result. Neither prefix became a NameExpression merely because it carried a declaration reference. The full path remained CallExpression with Boolean result. These are public result-reference and visitor-class observations, not authorization to change runtime signature checking.

### Literal payload and optional semantic observation are independent

A syntactic literal remains a LiteralExpression with its real value edge even when the semantic observation is absent. Publication parses its immutable token payload through the admitted literal-payload route, independently of branch evaluation, reference lookup, constant evaluation or a second type-checker. Numeric tuple construction, string decoding and Boolean/null payload construction preserve the existing exact literal rules; they do not execute the enclosing evaluate expression or visit a skipped branch for semantic facts.

If the old observable result_type is None, publication emits `ExpressionRecord.result_type=null` and the native getter returns None. It must not insert Integer/Boolean/Text/null merely because the token makes a type seem obvious, copy a neighboring wrapper's type, or evaluate an unvisited condition to obtain one. Conversely, an actual observed semantic result reference is retained exactly; the amendment does not erase known runtime literal types.

Import always validates the literal discriminator/value category, canonical payload and its syntax association. **Only when result_type is Some** does it validate the actual literal intrinsic relationship: NUMBER uses the existing Integer semantic intrinsic, Boolean/string the actual corresponding intrinsic, and null the genuine synthetic null descriptor. Some(Module), Some(Callable), a wrong intrinsic or a wrong node category on a literal is malformed. None is valid missing observation and must not trigger a type lookup, inference or eager enrichment. Exact runtime NUMBER typing remains unchanged when a type observation exists; no ExactNumber type or widened template-constant admission is introduced.

A present null literal payload is still distinct from no value or no observed type. A null LiteralExpression has its actual value edge even if its result_type is None; a structural no-value operation body has no literal value edge. An ordinary numeric literal with a missing result_type remains a numeric literal, never a generic structural node, text value, null value or empty body. The existing Decimal scale/identity, null value, source spelling, lazy Decimal accessor limits and separate typed alias-constant contracts are unchanged.

### Declaration result references and expression classes

ExpressionRecord.result_type remains an optional **DeclarationRecord reference**. For structural/name/callee observations it is not globally restricted to Type-view nodes: the exact frontend-observed namespace, instance, callable or other declaration reference may be the public result, as demonstrated above. Wrong graph-node categories (value, sequence, syntax, component view or edge records) remain invalid. Live and imported getters use the target declaration's real view/class: a predicate result reference is Callable, an instance/module observation is generic Declaration, and a genuine schema type is Type. Do not wrap them all as Type or replace a callee-prefix reference with the completed call's return type.

The expression node's visitor class is a separate checked observation. A structural prefix with a known namespace/callable result remains structural; a real NameExpression retains its selected referenced_declaration, and a real CallExpression retains its callee/argument links. A known reference term or non-null result_type alone is not permission to synthesize a NameExpression. Likewise, absence of result_type is not permission to hide a LiteralExpression behind a structural wrapper. ExpressionRecord.view already represents these distinctions; no new discriminator or wire field is necessary.

The native checked-fact bridge must retain frontend-equivalent graph observations independently of any internal value-type/result-contract facts used for semantic checking. The runtime checker may need a callable's return schema to validate a call, while the raw callee-prefix graph observation points at the callable itself. One must not overwrite the other to satisfy an importer category guard. This is a same-session observation requirement, not permission for graph publication to invoke the Python adapter or rerun semantic checking. Unsupported/missing native observation coverage remains explicit; reference probes define parity, not a production fallback.

### Explicit superseded literal/component clauses and acceptance

This amendment supersedes the accepted LiteralTransport-DRAFT's unconditional statements that runtime NUMBER/null literal nodes must carry their intrinsic result type, that a null literal must always have the null result type, and that missing result_type describes only no-value structural bodies. Its validation step requiring every numeric/null literal to have the intrinsic reference becomes the conditional Some-only check above. Literal payload/category requirements remain unconditional and unchanged.

It also supersedes any component/runtime importer assumption that **every** non-null ExpressionRecord.result_type must target a Type view. It does not loosen literal-specific Some checks or ordinary declaration/reference category validation. No source type checking, branch admission, constant semantics or public expression-class enrichment follows from this transport correction.

Acceptance in this combined revision must compare exact per-CST-child paths for the fixtures above, live and imported: raw ordered structure and visitor classes; Boolean root and call results; structural callee/instance/member declaration-result classes; both known-value literals with result_type None in the short-circuit condition; the typed runtime numeric literal; and exact raw Python values. A skipped `evaluate(Missing)` child must remain unexecuted/unresolved, with no manufactured reference, extra diagnostic or type observation. Value/declared-result/class corruption tests reject wrong intrinsic Some values, wrong node categories, missing literal payloads, structural hiding of a literal, and forged Name payloads on structural prefixes. Existing alias constants, literal identity/source preservation, numeric/null cross-version rules and no-Python-semantic-fallback tests remain required. Approval must assess this explicit literal-observability amendment together with the structural namespace/reference changes; it is not a separate review or remediation-cap bypass.


## Named-base member-domain and captured-binding amendment

This is an explicit correction within the same pending combined revision, with no new wire fields or source-language rule. Accepted ComponentTransport clause 76's statement that a named base contributes only its alias and never unqualified inherited members is incorrect and is superseded. Any domain, projection-partition, captured-binding or ambiguity rule depending on that exclusion is superseded too.

### Existing native source evidence

`native/resolver/tests/scheduler_composition.rs`, test `inherited_lexical_names_and_named_base_views_keep_owner_context`, already checks this supported native route:

```garns
module Base[public type T] {
  public alias Item=T
  public create Leaf[T] as leaf
}
module Leaf[public type Item] {}
module Child inherits Base[Text] as base {public alias Result=Item}
create Child as child
```

Its assertions establish `child.Result == Text`, `child.base.Item == Text`, and **`child.leaf == child.base.leaf`**, with only two created instances. The qualified base route does not create or copy another leaf. In `native/resolver/src/templates/retained_selection/source_composition/lookup.rs`, the alias match returns the base argument only when the requested name equals the alias; otherwise lookup traverses that same base argument. Naming the edge therefore adds a route rather than excluding inherited names. This is demonstrated existing behavior, not a proposed scheduler change.

### Correct structural domain and binding provenance

For every inherited owned-base or shared-base edge, member-domain derivation includes the target view's inherited member domain regardless of whether alias is present. A named edge additionally contributes its alias candidate, selecting the exact target facade/view. Initial lookup still uses the accepted ordered local and captured lexical scopes; member continuation still excludes lexical fallback and keeps the original root access context. Visibility, ambiguity, shadowing and winners remain authoritative checked outcomes, not importer reevaluation. The Surface canonical-name partition uses this corrected full member domain, so named-base members cannot disappear jointly from its partition and lookup rows.

Captured-binding dereference/provenance walks follow **all** relevant named and unnamed base edges, with cycle guards over actual view/context identity. They do not discard a route merely because its declaration symbol was already seen in a different bound view. Binding targets retain the exact selected environment/instance; neither the derived facade nor the alias changes those actuals. Inventory already follows the inherited component closure; the correction adds no physical member copies, ownership edges, creations or inventory entries.

Canonical declaration candidates and contextual resolution alternatives are distinct. Two provider views can expose the **same canonical template formal T** while representing distinct candidate contexts. Different actual targets are sufficient in the applicable captured contexts, but are not necessary: two distinct `Base[Text]` providers remain ambiguous even though both bind T to Text. An ambiguous checked lookup may therefore have one distinct candidate declaration, rather than two. Any blanket requirement that every ambiguous lookup contain at least two distinct declaration candidates is superseded by this bounded case.

The native regression `scheduler_composition::shared_formal_ambiguity_preserves_provider_identity_before_dereference` passes and demonstrates this distinction: two distinct `Base[Text]` providers produce E_AMBIGUOUS for T before dereference, while repeated shared edges and a diamond reaching the **same provider** deduplicate and resolve Text. This RULE-INH002 proof refines the captured-binding evidence requirement; equality of final types does not establish equality of candidates.

A one-candidate ambiguous result is structurally admissible only when that candidate is an actual template formal (`Kind::Parameter` with the base/formal declaration view) and at least two derived candidate contexts for that exact formal exist in the lookup's initial/member base closure. For a provider view, a context is derived only from a formal directly in that view's members with its actual binding, and its semantic key is `(canonical nonprojection component-or-definition facade, selected source definition, full captured bindings sorted by formal identity)`. All bindings participate, not merely the requested formal's final type. Distinct providers with equal bindings count separately; repeated routes to the same owner/definition/bindings deduplicate; the same component with different captured bindings remains distinct. Projection facades cannot manufacture another provider context. Runtime Local fields, ordinary declarations, unrelated formal bindings and route multiplicity cannot justify this exception. Ordinary ambiguity still requires distinct declaration candidates.

Initial-mode evidence includes captured lexical scopes. Their existing structural binding snapshots may establish distinct captured-actual alternatives, but do not carry or authorize an invented lexical provider owner. The importer must not assign a component facade to a lexical snapshot merely to create a second context. Explicit provider-view contexts use the key above; lexical-only evidence is limited to the distinct alternatives actually represented by those snapshots. These checks preserve the existing transport trust boundary rather than reconstructing missing resolver history.

Import checks explicit formal descriptors, direct view membership, provider facade/definition relationships, complete binding maps and context closure underlying the exception; it does not infer a winner or prove compiler correctness. Removing the required second provider/context, forging a facade or definition, dropping or changing a required captured binding, replacing the formal with a runtime local, borrowing another context's binding, or presenting duplicated routes to one identical context as two must reject an unsupported one-candidate ambiguous row. Replacing two distinct providers' equal actuals with one provider is not justified by type equality. This preserves canonical sharing and actual provider identity without synthetic candidate clones or new wire fields.

### Required named-base matrix

| Source shape | Required observation |
| --- | --- |
| One named `Base[Text] as base` | Unqualified inherited Item resolves to Text; qualified base.Item resolves to Text. |
| One named base owns leaf | Unqualified leaf and base.leaf have the exact same component identity, bindings and owner context; no extra creation. |
| Two named bases bind T to Text and Integer | Unqualified T is ambiguous even though its canonical candidate set may contain only one formal T; left.T and right.T resolve to their respective actuals. |
| Two distinct shared Base[Text] providers expose canonical T | Unqualified T is E_AMBIGUOUS despite equal final actuals; provider facade/definition/full-binding context identity is retained before dereference. |
| Repeated shared edges and a diamond reach the same Base[Text] provider | Exact owner/definition/full-binding context deduplicates and T resolves Text; route count does not create ambiguity. |
| One component is exposed with different captured bindings | Contexts remain distinct; comparing only the component anchor or requested formal actual is insufficient. |
| Two named bases expose ordinary declarations that remain distinct | Unqualified collision is recorded ambiguous with distinct candidates; qualified routes select their exact base contexts. |
| Repeated paths reach the same formal/provider/full bindings | Route duplication alone does not supply distinct candidate contexts for the one-candidate ambiguity exception; preserve the checked deduplication outcome. |
| Private/protected inherited member through a named edge | Preserve the checked access outcome for the fixed original root; alias presence does not suppress the structural member name or grant access. |
| Joint removal of named-base member-domain inputs and required lookup rows | Import rejects incomplete structural closure, including Surface partition omissions. |

Live/imported tests must exercise the single named-base identity assertion, two distinct captured bindings, equal-binding distinct providers, and same-provider repeated-edge/diamond deduplication, plus malformed missing/wrong-category/provider/context/binding evidence. This correction and the expression-observability amendment above are included in the same two-axis review of this exact pending document. No production source or schema change is authorized by writing this amendment.

## Pending generic member-universe amendment

This bounded shape change is part of this same pending combined revision and requires its review before schema implementation. It corrects the accepted component assumption that every inspectable definition has a completely enumerable member-name universe. A terminal definition can be available while an unapplied inherited dependency prevents deciding whether an arbitrary next name exists.

### Confirmed insufficiency and supported terminal inspection

The loaded-CST old consumer probe used an unapplied definition `module Left[component C] {public shared inherit C}` alongside a simple created App world. `World.find("Left")` succeeded as a generic module Declaration. `Left.C` retained its known private-member result. Both `Left.T` and the arbitrary name `Left.Future` reported an unresolved dependency on `<sharedmembers>`, rather than E_MEMBER. A selected `Left[first]` in the shared-diamond native fixture is valid; eagerly calling composition_scheduled on the lexical **unapplied** Left[C] instead throws pending. The publication bridge must distinguish those contexts rather than skipping the dependency and declaring its unknown names absent.

Existing finite LookupRecords cannot represent this result for all possible requested strings. A row for T does not cover Future, and no finite expansion enumerates arbitrary unknown names. A formal declaration descriptor does not by itself identify an inherited-member dependency or prove that enumeration completed. Existing unavailable rows cover known immediate names only; neither an empty member list, an absent edge nor a missing row is an honest substitute for an unresolved member universe. No supported existing wire route has been demonstrated to carry this distinction.

### Exact minimal proposed shape and lookup precedence

Add one required enum field to ComponentViewRecord in this coordinated unreleased v2:

`member_lookup_status: complete | pending`

`complete` certifies that this view's captured member inputs enumerate its full member-name universe. `pending` records the actual unresolved inherited-member-universe fact for this view; it is not a blanket error for inspecting its facade. The publisher obtains that fact from the same native session's namespace/composition scheduling result, including its actual pending reason/obligation identifying the unresolved namespace dependency, and preserves known inputs and known outcomes. A typed bridge fact must distinguish a genuine pending namespace obligation from an unrelated error; catching a diagnostic and replacing every failure with pending is forbidden. The wire enum suffices for the defined query behavior; this amendment does not add an untyped diagnostic payload or serialize resolver state. It must not infer pending merely from the presence of a formal, infer complete from an empty list, or rerun resolution to manufacture the status. A selected created application must still satisfy the existing complete-publication gates; this field does not admit an unresolved requested application. An inspectable uncreated definition may honestly be pending without inventing a creation, target edge or specialization.

Lookup consumes a path component in this order:

1. If the name is in the structurally derivable **known** domain, its required authoritative LookupRecord determines found/inaccessible/ambiguous/unavailable behavior. Pending status never overrides a known private outcome, hides a missing required row, or selects a different target.
2. If the name is outside that known domain and the queried member universe is complete, retain the existing missing-member LookupError/E_MEMBER behavior.
3. If the name is outside that known domain and its member universe is pending, raise NotImplementedError with `code=E_GRAPH_UNSUPPORTED`: the immutable graph cannot decide that unknown member query without unresolved dependency work. This is a defined namespace fallback, not a missing LookupRecord and not a fabricated found/missing result. It consumes no invented continuation and performs no resolution. The native source diagnostic may still identify the actual pending `<sharedmembers>` dependency.

The new fallback's E_GRAPH_UNSUPPORTED denotes the graph's unavailable unknown-name query capability. It does **not** change the existing explicit LookupRecord `unavailable_reason=pending` mapping to E_GRAPH_PENDING, nor unsupported-row mapping to E_GRAPH_UNSUPPORTED. That deliberate distinction must appear in live/imported API tests. The terminal lookup of Left succeeds using the containing namespace's recorded found target and continuation even when Left's own member_lookup_status is pending. An empty requested path and invalid path-element types retain the accepted TypeError behavior.

Member-mode pending state is inherited through every relevant named and unnamed base input whose member universe is unresolved; alias routes do not erase it. Initial mode includes its primary view's member universe, so an unresolved remainder there also prevents declaring an unknown initial name missing. Captured lexical-scope lists remain exact lexical declaration snapshots, not inherited member-universe snapshots; merely containing a name Left that denotes a pending definition does not make that containing scope incomplete. Left is known there, and pending applies after continuation into Left. No lexical provider owner or extra pending status is invented for that declaration snapshot. Any native capture unable to certify its required lexical declaration snapshot cannot claim complete publication through this enum.

A surface_projection over a pending underlying namespace cannot claim a complete public partition of unknown names. Its known partition still equals the complete **known** canonical member-name domain, including empty private entries; its status is pending when the underlying unknown public-member universe cannot be certified. Its unknown-name fallback is therefore unsupported, not a fabricated exclusion by the public contract. Known partition entries and the intrinsic Surface outcome remain independently authoritative, with the known-negative-row refinement below. No unavailable Surface selection becomes a fabricated projection merely to fill this field.

### Completeness, corruption checks and explicit supersession

All previously mandatory exact known-domain, partition, edge and exposed-context closure checks remain mandatory for both statuses. Every structurally derivable known name needs its row, including private/inaccessible names; deleting a known member/partition entry jointly with its lookup is still rejected by the existing structural comparisons. Pending allows neither arbitrary extra success rows outside the known domain nor omissions inside it. It records only the unresolved **remainder**, whose names cannot be enumerated. Import validates the enum and structural status propagation over represented pending base/projection inputs; it does not authenticate a compiler's unresolved-dependency judgment or infer nonexistent source edges from a formal descriptor. This is the same trusted checked-fact boundary as authoritative lookup outcomes, stated explicitly rather than presenting status as independently proven compiler correctness.

This supersedes accepted ComponentTransport's definition-only finite-complete-domain assumption, its missing-name-always-E_MEMBER rule for the pending unknown remainder, and this combined draft's projection full-partition language only where it previously implied knowledge of an unresolved remainder. Complete namespaces retain their exact existing behavior. Known-domain closure remains structurally exact; the distinction is **complete known inputs versus complete possible namespace**, not permission to drop known data. V1 JSON/profile/runtime remain unchanged. No new declaration kind, placeholder edge, wildcard LookupRecord, query spelling cache, generic resolver payload or second resolution pass is introduced.

Acceptance covers terminal Left success; known private Left.C; at least two arbitrary unknown names Left.T and Left.Future returning the same unsupported query capability; selected Left[first] complete success; named and unnamed propagation; a known found member coexisting with pending unknowns; and a real complete empty namespace still returning E_MEMBER. Imported/live results must agree. Corrupt enum values, missing required field, missing known rows despite pending, incomplete known projection partitions, falsely complete status over represented pending inputs, and invented success targets/edges reject E_GRAPH_FORMAT. Status facts missing from the native bridge block honest publication of this case; they must be added as same-session scheduler metadata rather than guessed in graph or Python code. Field/tag allocation and production implementation remain gated on review of this exact combined revision.


### Exact pending Surface probe and known-negative precedence

A fresh source-only loaded-CST probe of the exact Left fixture produced the following observations; both routes were tested independently:

| Path | Existing observation |
| --- | --- |
| Left | Generic module Declaration success. |
| Left.Surface | Distinct Surface module Declaration success; no fabricated application. |
| Left.C | StopResolution: `C is private`. |
| Left.Surface.C | StopResolution: `C is private`, not the unknown pending-tail result. |
| Left.T and Left.Future | StopResolution: `world still has an unresolved dependency <shared members>`. |
| Left.Surface.T and Left.Surface.Future | The same unresolved dependency; Surface does not turn unknown inherited names into absent public names. |

This is a necessary additional correction to this combined draft's earlier blanket rule that every empty public_sources partition entry has no LookupRecord and must return E_MEMBER. The full canonical known-name partition remains exact and public_sources remains the checked public subset, possibly empty. However, a **known excluded name with a checked inaccessible outcome** has a required negative LookupRecord, whose candidate evidence is drawn from that name's canonical partition sources rather than from its empty public_sources subset. It preserves LookupError/E_VISIBILITY for the existing private observation. It grants no public success candidate: found targets and ambiguous public selections still require actual public_sources. Known excluded names whose checked result is ordinary absence retain E_MEMBER with no invented inaccessible row. The bridge must carry this distinction as a checked known-name outcome, not infer a privacy result solely from an empty subset.

Consequently projected row completeness has two parts: all names with nonempty public_sources require their authoritative rows, and all known-empty names whose captured checked outcome is inaccessible require their negative rows. A missing known private row must not silently become E_MEMBER or pending; native capture therefore records the known-negative requirement with the known partition outcome (a nullable `excluded_outcome`, limited to `inaccessible` versus ordinary absence, on each existing inline partition entry). When inaccessible, canonical raw candidates are retained in that entry as `excluded_sources` and must match the row evidence; both additions are forbidden for nonempty public_sources and absent for ordinary absence. This is finite typed structural input, not a wildcard lookup or semantic access reevaluation. Joint deletion of required negative row plus partition outcome/source evidence remains a forged checked outcome, within the documented compiler-fact trust boundary, rather than a proof of source correctness. Deleting the complete known partition entry itself still fails name-domain equality.

For this exact pending fixture C has the inaccessible requirement, whereas unknown T/Future have no known partition entries and use the unsupported pending-tail fallback. The projection's intrinsic Surface remains idempotent and authoritative. Add corruption tests for missing/mismatched known private rows, excluded evidence on public entries, invalid excluded outcome categories, and known C incorrectly routed to pending. The general Surface acceptance table's private-name E_MEMBER example applies only when that is the actual captured excluded-name outcome; it is explicitly superseded for the confirmed private-error observation above.

This pending-universe correction explicitly supersedes the accepted component claim that an uncreated definition can always express its unavailable generic members with finite per-name unavailable rows, or else must prevent any graph publication. A real inspectable terminal facade plus explicit unknown-universe status is necessary to preserve the existing contract. The added status and known-negative partition refinement materially amend protocol shape and validators, and must be classified as part of the same combined two-axis revision/remediation review. They are not an independent review gate, an implementation preference promoted to a requirement, or a workaround for review limits. No schema or production implementation is authorized until that review settles the exact shape.
