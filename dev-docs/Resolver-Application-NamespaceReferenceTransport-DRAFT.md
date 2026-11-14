# Consolidated graph transport redesign — draft

Status: **design and review only**, 2026-11-03. The user's renewed instruction is “Let's adjust the redesign to remediate those issues, and do yet another re-review”. It authorizes this consolidated document and review, not schema, generated code, runtime changes or production cutover. Implementation remains frozen until both replacement reviews return GO; the user has authorized implementation to proceed autonomously after that gate, without another confirmation. Settling and committing the review documents is authorized; source acceptance and production cutover are separate. The original ComponentTransport review object and its two remediation rounds remain in the review history; this is a consolidated redesign of that object, not a filename reset or an independent gate to evade its limit. The [operator-decision record](Resolver-Application-NamespaceReferenceTransport-OperatorDecision.md) pins that history, the withdrawn accidental click and the controlling renewed directive.

## Scope, provenance and acceptance boundary

The deliverable is one coherent GARNS graph contract covering existing public declaration/expression APIs, component namespaces, contextual field references, Surface projection and honest pending inspection. It incorporates the accepted ComponentTransport design (`f07930e9976830749d69a5a48155618d95c34eea`), the accepted LiteralTransport design (`96d92c68ced70a2b617ab158cef192633c0db994`), and the confirmed completeness findings below. Their unchanged requirements remain in force; the explicit supersession table here identifies changes. This document replaces the earlier append-only normative sections of this NamespaceReference draft.

Potential implementation is limited to GARNS-owned schema/generated records, same-session native fact bridges, publisher/importer/immutable views, and existing Python graph bindings. **The installed released `taut-proto==0.11.1` compiler/runtime and grammar remain reference-only. Sibling Taut source checkouts are not build or review inputs.** The independently authorized release switch is pinned at root `60262712dcedc0fc27edfe37845932d5f9621ac5`, GARNS `0dbd82a2f165c2e7d1d4cd4f9452c3866fe85ebf`. Existing supported enum/message/nullable-reference/sequence generation routes suffice for the proposed wire deltas; no dependency change is demonstrated necessary. There is no query execution, provider backend, new workflow semantics, Python checker fallback, second resolver run or generic dynamic-message payload.

Both review axes must return GO on the replacement contract before the user-authorized implementation proceeds autonomously. A design GO is not source acceptance. Full acceptance requires the API coverage matrix, actual-source/live/imported tests, corruption checks, migrated current-format JSON goldens and source review. The wire choices below are normative design decisions. Their producer and source-to-import tests are implementation acceptance obligations, not claims that the unfinished producers already exist. An unwired existing field does not justify a new field by itself.

## Confirmed probes and requirements

All fixtures are synthetic, parsed normally and inspected through the source-only reference adapter. They do not authorize changes to that adapter.

| Probe | Confirmed public observation | Required consequence |
| --- | --- | --- |
| `record Row{id:Integer}; source Items of Row{key(id)}` in a created world | Items is generic Declaration, kind source, without Resource properties. Items.id and Row.id share symbol/type/path/origin but have different identity; Items.id has role owner Items. | Relation transport cannot impersonate Resource or normalize contextual identity away. |
| `resource Rows of Row{identity(id) supplied unique(id)}` | Resource.fields returns canonical Row.id; World.find(Rows,id) returns a contextual Field with role Rows. | Keep public fields and namespace-selection identity separate. |
| `extern resource R{identity Text}` with **no declared row** | R.row_type is None and R.fields() is empty; World.find(R,key) is Field Text, path `(app,R,key)`, origin the identity clause, role owner R. | An empty Resource.fields sequence does **not** mean an empty resource namespace. The canonical key is an actual resource-owned field, not a row field. |
| Row contains Detail-valued detail | Items.detail is contextual; Items.detail.value is the ordinary canonical Detail.value. | Role context applies to the selected operation, not every later suffix. |
| Created `Data[Text]` owns Row; a different created App owns Items/Copy/Rows of `data.Row` | Contextual fields retain Data's exact field symbol, T=Text, data instance, arguments/path/origin/type. Only role owner is the App relation/resource. | Never rebind a selected field into the relation owner's environment. |
| Data versus Data.Surface | Distinct module facade identities; Surface.Row and Row share canonical identity. Surface.Surface is idempotent. | A projection is a distinct non-owning namespace view, not a new component or copied members. |
| Public alias A points to unmarked/private formal T | Surface.A can succeed and return T while direct Surface.T is excluded. | Partition raw source candidates by name before dereference; do not filter selected targets. |
| Named Base[Text] as base owns leaf | Both unqualified leaf and base.leaf resolve to the same component. | A named base contributes inherited names **and** its alias. |
| Two distinct Base[Text] providers expose the same formal T | T is ambiguous despite equal final actual Text. Repeated edges/diamond to the same provider deduplicate. | Candidate context includes selected owner/definition/full bindings, not just final actual type. |
| Unapplied `Left[component C]{public shared inherit C}` | Left and Left.Surface are inspectable declarations; C is known private under either; T and arbitrary Future report unresolved shared members. | Preserve terminal inspection, known negative results and a pending unknown-name remainder. |
| `concept C=evaluate(false) and evaluate(1)` | Both literals remain LiteralExpression with values False and Decimal('1'), but result_type is None, including evaluated false. Condition root is Boolean. | Payload availability is independent of observed type/evaluation. |
| Runtime `check(1)` and qualified `data.ok(1)` | Full path is CallExpression with actual return type. Raw name/member prefixes remain structural, with actual Callable/instance Declaration result references. | Preserve visitor class separately from reference/result category. |
| `world App[value N:Integer]{} create App[1] as app` | Old arguments and binding actuals are Declaration `<constant>`, kind value, with typed IntegerValue through constant_value. Installed native views returned bare IntegerValue instead. | Correct the actual-view boundary; keep root constant_value's typed Value API separate. |
| Two explicit C[1] uses and implicit C with default 1 | Constant argument and formed Concept public identities are equal across uses, but argument origins differ, including through `.concept.arguments`. Expression occurrences are distinct. | Separate semantic identity from occurrence observations; do not merge away origins. See the settled semantic-reference route below. |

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

The native regressions `scheduler_composition::inherited_lexical_names_and_named_base_views_keep_owner_context` and `shared_formal_ambiguity_preserves_provider_identity_before_dereference` establish the named-base/provider rules above. The latter checks equal-binding distinct providers, repeated same-provider edges and a same-provider shared diamond without extra warm-run instance allocation. Tests of scaffolding alone do not replace the source-to-import proof requirements.

## One wire proposal and unchanged existing routes

Use one coordinated **unreleased v2** schema. Do not publish two incompatible formats called v2. Tags are allocated only after this shape is settled; existing numbers are not reused. If a v2 release intervenes, these deltas require the next supported version.

| Record | Proposed delta | Why existing fields are insufficient |
| --- | --- | --- |
| FieldDetails | Nullable `default_expressions` and `policy_expressions` sequence NodeRefs | Proposed unreleased additions: the pinned authored baseline has only declared_type. These links associate ordered expression roots with a field; absent means no routines. Parameter defaults have at most one root and no policy roots. |
| DeclarationRecord | New relation view arm with RelationDetails below | Source/View are generic public Declarations, but need explicit checked row/key/query/forwarding links. ResourceDetails would change their public class/contract. |
| DeclarationRecord | Nullable paired `referent`, `role_owner` | Owner, component_view, alias_target, source origin and bindings cannot distinguish canonical Row.id from Items.id without false ownership or substitution. |
| DeclarationRecord | Nullable `semantic_reference` to a canonical same-kind/view declaration | Nested argument occurrences can share semantic identity while exposing different argument/binding origins. Canonical-only links cannot carry those observations. |
| ComponentViewRecord | Role `surface_projection`; nullable `projection_of` and inline `projection_members` | Canonical membership cannot express a distinct non-owning public-contract projection. |
| ComponentViewRecord | Required `member_lookup_status: complete | pending` | Finite name rows cannot distinguish a genuine miss from an unresolved arbitrary unknown name while keeping the terminal definition inspectable. |
| LookupRecord | Outcome `absent` | Known Surface exclusion can be ordinary absence or a private error. Root-keyed rows must record that distinction without assuming it is invariant across access contexts or overloading pending. |

**Unwired requirements, target attachments, literal observations, scalar actual declaration wrappers and the basic ConceptApplication arm do not themselves require new fields.** Existing RequirementRecord, TargetAttachmentRecord, Declaration argument/binding sequences, ConceptExpressionDetails and nullable Expression.result_type must be used first. The two FieldDetails routine links above are proposed unreleased additions relative to the pinned authored schema, not an already committed wire route; no further routine field is selected. The semantic_reference field is justified by the nested Box probe below and introduces no new NodeTag or untyped reference blob.

RelationDetails has:

| Field | Contract |
| --- | --- |
| declared_row | Required Declaration reference to the exact checked nominal/constrained row and captured context. |
| key_paths | Ordered **nonempty list** of unique NamePaths; each path has nonempty components. |
| query | Null for Source; actual checked shared-arena Expression root required for View. |
| forwarded_fields | Required sequence of contextual field references in checked canonical row-field order. |

Source/View retain generic Python Declaration class and their real kind. They gain no public row_type, fields, identity_paths or Resource API through this private payload. Targets retain ResourceDetails and Resource class. No source declaration is relabeled to fit a convenient facet.

## Ownership, canonical members and contextual references

Retain the accepted distinctions between source-definition descriptor, canonical created component, selected body view and public declaration facade. A primary facade owns its exact created body; an owned-base facade belongs to that same canonical component and owns its selected base body. A member's owner is the **immediate enclosing declaration facade**, not blindly the primary creation. The separate component_view identifies the selected interpretation. Shared edges never reparent a provider. Real definition namespaces have no fabricated creation. Owned creations can be declared in an actual definition namespace; their checked primary facade still belongs to that exact declaring facade.

Every Source/View/Target namespace uses a definition-role ComponentView whose facade is that bound relation/resource declaration, with its actual enclosing declaration owner and separate context-independent source descriptor. `component=null` fabricates no new creation. Its ordinary physical members retain actual owners. Field namespace lookup uses the checked contextual references below, not a fast path that returns canonical fields.

For a role owner O, define its canonical selectable-field domain from **two explicit structural inputs**:

1. Fields of its exact declared row/carrier/data-namespace links, preserving that nominal row's identity and checked field order.
2. Actual canonical Field declarations physically owned by O and recorded as ordinary members of O's namespace. This includes the real identity-clause key of a rowless extern resource. Such a field may have O, rather than a record, as its owner.

Source/View use the applicable checked row-field domain. Targets include their applicable row fields and actual resource-owned fields. Native member-selection facts establish the precise domain and any precedence/collision outcome; import follows explicit links and never selects a winner. All real non-field namespace members, such as a supported resource catalogue, remain ordinary checked members, not field facades. Their admission is separately assessed in the coverage matrix.

**ResourceDetails.fields remains exactly the canonical sequence returned by Resource.fields.** It can be empty while the namespace has the implicit key. Do not insert that key into Resource.fields or invent a row to make domain derivation convenient. Conversely, a resource-owned key must not disappear merely because no row links exist. The ordinary namespace members and owner/member inverse checks provide its structural evidence; the complete contextual index must cover it. Deleting a retained canonical member's membership is malformed. Deleting all canonical source inputs and every corresponding record is compiler-fact forgery, not a source-completeness claim import can prove independently.

For paired contextual records:

- kind is Field and view is Field. Referent is an ordinary noncontextual canonical Field, owned by its actual record/type namespace **or actual resource namespace**, as proven by the key case. Self/chained/contextual referents are forbidden.
- role_owner is the exact bound Source/View relation or Target resource selected by the real member operation. It may have different bindings/instance from the referent's owner. No relation payload is attached to a Target.
- The contextual record has no physical owner or component_view and owns no members. Alias/constant payloads are null. It owns no default_expressions or policy_expressions; absence or an explicitly permitted canonical empty sequence is allowed, never copied nonempty roots.
- Public name/path/origin/declared_type/bindings/arguments/requirements/attachments and routine observations delegate to the canonical referent. This is **public metadata equality**, not equality of the facade's empty owned-routine payload. A convenience default_expression getter follows referent before consulting routines.
- Its origin is the canonical field's actual origin: a row field for Row.id, the actual identity clause for implicit R.key. Query/use-site syntax retains its own span separately.
- Its semantic identity is `(contextual_field, referent semantic identity, role_owner semantic identity)`, excluding coordinates, path spelling, traversal indices and report JSON. Repeated routes share it; different selected owners do not.

Build a reverse index over **all** paired records, including unused ones. There is exactly one pair per field in O's complete canonical selectable-field domain and no extras. Source/View forwarded_fields equals the ordered index result for its declared row. Target namespace fields use the same index over its full selectable-field domain while Resource.fields remains independent. Missing key mapping plus missing key lookup still fails against the retained canonical resource-owned member. Facades never enter TypeDetails.fields, ordinary ComponentView.members or World.declarations. Canonical resource-owned members remain ordinary members; whether they enter World inventory follows the established inventory contract, not their availability through lookup.

A suffix after a contextual field follows its canonical declared_type/carrier links with the original root access. Context is not sticky: Items.detail.value returns ordinary Detail.value unless that later operation itself selects another contextual namespace. Owner/referent/alias-carrier walks use identity guards; field/query/reference cycles remain links and finite supplied paths terminate without recursive copying. Native illegal dependency cycles remain native errors.

## Namespace domains, lookup rows and pending inspection

Keep initial and member modes distinct. Initial lookup combines the primary member domain with ordered captured lexical declaration scopes. Continuation always uses member mode; root_world/access context never changes. Lexical inputs are structural snapshots, not fallback caches or invented provider ownership.

The known member domain is the least fixed point of explicit members, canonical/contextual field inputs, actual binding/formal inputs and base edges. **Every inherited base, named or unnamed, contributes its inherited member domain; a named edge additionally contributes its alias.** An owned creation contributes its actual creation declaration/name. A supplied component contributes its formal/name through its explicit binding edge. These inputs do not themselves grant visibility or select a winner.

For each exposed `(root_world,context_view,mode)`, require exactly one authoritative LookupRecord per name in its known domain, and no extra names. Surface contexts additionally require intrinsic Surface. Outcomes are:

| Outcome | Payload and public result |
| --- | --- |
| found | selected_source and target required; no negative candidates/reason. Source is a raw immediate candidate; target follows explicit alias/binding/contextual-reference links. Namespace target requires its exact continuation_view. |
| absent | No target/source/candidates/continuation/reason. LookupError E_NAME in initial mode or E_MEMBER in member mode. This is a checked known-name absence, not pending. |
| inaccessible | No success destination; nonempty canonical name-specific candidate evidence. LookupError E_VISIBILITY. |
| ambiguous | No success destination; actual competing candidate evidence. LookupError E_AMBIGUOUS. |
| unavailable | No success/candidate payload; explicit pending or unsupported reason, mapping to NotImplementedError E_GRAPH_PENDING or E_GRAPH_UNSUPPORTED respectively. |

Negative facts are trusted checked outcomes. Import validates complete coverage, candidate categories/membership and structural links, not compiler visibility/selection correctness. In a projection, found selected_source must belong to that name's public_sources; no excluded source can authorize success. Negative evidence belongs to the complete canonical name-specific domain; its actual discriminator comes from the same checked operation. This preserves known private errors without turning an excluded name into a public success. No arbitrary recovery target is returned.

Ordinary ambiguity requires distinct declaration candidates. A single canonical template formal may justify ambiguity only through at least two represented candidate contexts: direct formal membership with an actual binding, keyed by `(canonical nonprojection component-or-definition facade, selected source definition, full binding map sorted by formal identity)`. Distinct providers with equal actuals count separately; repeated routes/Surface views of the same provider do not. The same component with different bindings remains distinct. Runtime locals, unrelated bindings or route count cannot supply this proof. Initial lexical snapshots can supply only alternatives actually represented; do not invent a lexical provider owner. These are structural consistency checks, not a reconstructed resolver.

`member_lookup_status=complete` certifies a fully enumerated member universe. `pending` records an actual unresolved namespace remainder. It must come from a typed same-session namespace/composition fact containing the actual pending reason/obligation and dependency; it is not inferred from an unbound formal, empty members or an arbitrary diagnostic. The wire status defines query behavior; it does not serialize a resolver-state blob or claim to prove the compiler's pending judgment.

Lookup precedence is exact:

1. A known name always uses its required row, including absent, private and explicit unavailable outcomes. Pending cannot hide a missing row or replace a known result.
2. Outside the known domain of a complete universe, return the normal initial/member miss.
3. Outside the known domain of a pending universe, raise NotImplementedError E_GRAPH_UNSUPPORTED. The immutable graph cannot decide that arbitrary unknown query. This differs deliberately from a known unavailable(pending) row's E_GRAPH_PENDING.

A terminal Left lookup can therefore succeed while Left's deeper unknown names remain pending. Known private C retains its private row. Pending propagates through relevant named/unnamed base inputs and projection_of; no fake target edge or creation represents an unresolved dependency. A selected requested application must still pass complete-publication gates. A lexical scope merely containing inspectable Left is not itself pending; its declaration snapshot remains exact, and pending applies after continuation. Failure to capture a required lexical snapshot cannot be hidden by this enum.

Closure is finite over actual world/view/mode contexts and recorded type/field suffix links, with identity guards. Missing rows, wrong continuation, duplicate keys and contradictory status over represented pending inputs are E_GRAPH_FORMAT. Empty/nontext/dotted-string path misuse retains the accepted TypeError contract. No import resumes resolution, parses sources or infers a winner.

## Surface projection, with one complete rule set

Add surface_projection role with projection_of and projection_members. Projection_of points to an actual **nonprojection** eligible module namespace V. Component/definition/bindings reflect V's real selected context, including no component for an uncreated definition. Its distinct module facade P has its own component_view, no physical owner, and actual Surface metadata. No creation, application, owner reassignment or alias trick is introduced.

P has `members=[]`, `edges=[]`, `lexical_scopes=[]`. Its borrowed projection_members is an inline list `{name,public_sources}`. It has exactly one entry for **every known canonical member name** of V, excluding lexical names and intrinsic Surface, including private/unmarked/formal names with an empty public_sources list. Sources are raw canonical candidates before dereference. Public eligibility is captured by the native Surface operation; no import visibility inference or grouping by target identity is allowed.

Each known partition name requires a root-keyed lookup row, even when public_sources is empty. This redesign replaces the old inline excluded_outcome/excluded_sources proposal and the competing no-row/E_MEMBER rules with the explicit absent row above. Thus known private C can be inaccessible while another known exclusion is absent; root-sensitive outcomes stay on existing root-keyed records. Missing partition entries fail equality with V's structurally derived known domain; missing rows fail row closure. Joint deletion of a public entry and row cannot evade the retained canonical domain. Changing checked eligibility plus outcomes consistently is semantic fact forgery, not independent source correctness import claims to authenticate.

An eligible canonical module contributes intrinsic Surface with its actual found or unavailable outcome. Available P.Surface returns P with the same projection continuation; projection_of cannot point to a projection, so this is an observation cycle, not an ownership chain. Unsupported specialization-family Surface remains unavailable with real source E_FAMILY_SURFACE diagnostics; no selected body/common interface is fabricated. Unsupported kinds do not acquire this intrinsic.

Projection lookup uses member mode, no lexical fallback, the original root access and its checked public restriction. Found members retain canonical identity and continue in their canonical namespace; projection is not sticky on Row.id or a later module. A later explicit eligible Surface request establishes that later projection. Projecting a relation owner does not create a second contextual role owner.

| Surface case | Required result |
| --- | --- |
| Data and available Data.Surface | Distinct facade identities; same actual selected definition/environment/created anchor. |
| Data.Row and Data.Surface.Row; Row.id | Same canonical declarations, owners and field identities. |
| Empty complete namespace | Real projection, empty known partition, intrinsic self-Surface; unknown member is E_MEMBER. |
| Private/unmarked known names | Retained partition entries; required checked absent/inaccessible/other negative row, no success from excluded sources. |
| Public formal T | Its raw formal is eligible; target is actual bound or dependent descriptor, no invented substitution. |
| Public alias A to excluded T | A's raw alias is eligible; target T follows real links. T's own direct outcome is independent. |
| Public/unmarked ordinary alias versus private alias to public Row | Preserve each raw name and actual eligibility; a public target does not publicize its alias. |
| Ordinary generic definition | Inspect only the actual declared contract; no default application or creation is invented. |
| Specialization family without implicit common Surface | Explicit unavailable inspection; source E_FAMILY_SURFACE retained. |
| Left and Left.Surface pending universe | Both terminals succeed; known C stays private; unknown T/Future both unsupported pending-tail queries. |

Projection identity is `(surface_projection, underlying semantic view identity)`. It excludes coordinates and observed payload contents. Borrowed candidates retain owners; projection links/members/lookups never expand World.declarations inventory. No projection membership edge is added. Existing canonical inventory order/deduplication is exact. In particular, old inventory recursion includes record/trait/context/value_type, not automatically Signature or Enum descendants; their fields/variants can remain available through fields/find without invented inventory entries.

## Expressions, constants and occurrence observations

Expression.view and result_type are independent checked observations. Preserve structural/name/call/ConceptApplication/literal/input classes, ordered raw children, actual references, local binder identity and immutable syntax/tokens/spans. A structural raw callee or namespace prefix may carry the actual Callable/instance Declaration result reference. It does not become NameExpression or acquire the completed call's return type. Actual Name and Call results still require their checked type/reference relationship; this is not blanket permission for arbitrary wrong-category edges.

Literal payload is parsed from its immutable admitted token without evaluating its enclosing expression or a skipped branch. A known literal remains LiteralExpression even with result_type null. None must stay None, not inferred Integer/Boolean/Text/null. If Some is present, validate the actual intrinsic relationship and reject module/callable/wrong-node or wrong-intrinsic results. Runtime NUMBER's existing Integer semantic intrinsic is unchanged when observed; exact Decimal tuples preserve scale and exponent without float/rounding. Null value, structural no-value body and missing type observation remain distinct. Root alias/template scalar constant categories are not widened to decimal/null. Python literal.value remains Decimal/bool/str/None; alias.constant_value remains the typed Value API. Extreme Decimal accessor failure stays lazy.

Scalar actuals in Declaration.arguments/bindings must be actual declaration views, not a bare typed Value returned in place of a Declaration. Use existing Declaration/Constant records and preserve `<constant>` kind value, constant_value, actual origin and binding position. Runtime local parameters/binders remain kind local Field views, not template formal descriptors. Template formal validation continues requiring actual formal/base metadata.

For ViewConstant only, public Declaration.identity is canonical value-semantic identity; distinct occurrence declaration records/portable IDs retain their own origins. Equal payloads in redundant external Value records still share that public semantic identity. Other declaration identities are not changed by that correction. Expression/syntax occurrence IDs remain distinct and coordinate-independent. ValueView record identity is a separate API nuance; no unreviewed policy change is implied.

### Semantic references and occurrence declarations — settled shape

The simpler existing-record candidate kept one canonical Concept plus ConceptExpressionDetails.arguments and wrapped `.concept.arguments` with that per-use pack. A bounded probe demonstrates why that alone is insufficient:

```garns
module Box[value N:Integer] {}
world App {
  concept C[module M]=evaluate(true)
  predicate p()=C[Box[1]] and C[Box[1]]
}
create App as app
build mainBuild {world app}
```

The two C applications have equal formed-Concept identity; their Box argument declarations also have equal identity. Nevertheless `.concept.arguments[0].arguments[0].origin` points to different explicit 1 tokens (columns 98 and 112 in the single-line probe). A canonical nonconstant Box link plus only the outer argument pack cannot encode both nested observations. Dropping origins, choosing the first use, returning bare Values or silently changing semantic identity would lose confirmed behavior. This establishes the need for an explicit semantic-reference relationship rather than a speculative generic overlay.

Add nullable `DeclarationRecord.semantic_reference: NodeRef`. Null denotes a canonical declaration/reference; existing ViewConstant occurrence records instead use their Value payload as the semantic anchor and do not need semantic_reference. Some points **directly to a canonical DeclarationRecord of the same kind and view**, representing the same selected semantic declaration. It is neither source_definition, alias_target, the contextual field referent nor a new creation. Semantic-reference chains, self links and cycles are forbidden. ViewConstant uses its existing payload normalization rather than an additional semantic_reference; template formal descriptors also remain canonical. No new NodeTag is needed.

An occurrence declaration:

- Has owner=null and component_view=null, owns no declaration/body membership, and never enters ComponentView.members, canonical field lists, lexical declaration scopes, base/creation edges or World.declarations inventory. It denotes its canonical declaration through semantic_reference; it is not another physical declaration.
- Retains the canonical public class, name, path, selected definition and semantic facets. Its existing argument/binding/origin fields and reference-valued observations carry the **actual per-use** metadata. Origins are actual source facts, not invented application coordinates or an omitted canonical origin.
- Uses existing declaration/view payloads. Semantic facet structure stays equivalent to the canonical facet; per-use references may point to occurrence records recursively. If a public expression observation varies with the captured occurrence environment, its existing expression graph links preserve that observation while retaining the same source syntax/semantic reference structure. This is linked observation data, not a second checker or copied owning body.
- Has public Declaration.identity equal to its canonical semantic target, while its portable occurrence record ID remains distinct. Canonical ViewConstant references continue using exact value identity; redundant occurrence Value records do not change that identity. No arbitrary semantic-ID string is trusted; equality is delegated through an explicit typed canonical reference and validated relationships.

The source publisher interns canonical declarations by the **actual native semantic key**: selected source declaration/body, actual instance or definition context, full captured bindings and default-completed ordered arguments, using canonical semantic actual identities. It obtains these from the retained binder/selection, not a graph-side positional rebind, origin hash or reconstructed application. The canonical Concept link is shared by repeated/defaulted equivalent applications. Each observed occurrence then carries its actual argument and binding references recursively: outer C, inner Box and constant 1 may each have separate occurrence records as needed. The actual declaration origin of C/Box is preserved; nested constant origins remain their own real use/default origins.

Import resolves semantic_reference once and checks the following finite structural contract with identity-pair guards:

1. The target is canonical, same kind/view, with compatible canonical name/path and selected declaration/facet structure. It is not an unrelated node, a source-only placeholder, an alias hop or a fabricated specialized class.
2. Argument lengths and order agree. Actuals are semantically equal only if they normalize to the same canonical declaration identity, or are exact equal **typed** constants (including list element-type identity and recursive payload). Boolean 1 and Integer 1 are different; decimals/null do not enter scalar constant admission. A display name, matching origin, payload hash or equal final schema type is not enough.
3. Binding formal descriptors are canonical actual template formals (semantic_reference is forbidden on a formal descriptor); full binding key sets agree, and each actual is deeply semantically equal. Own-formal versus captured associations are the actual binder-produced associations, preserved by explicit formal references. Import does not zip selected formals to family arguments or infer an association by equal value. Distinct slots with equal payloads retain distinct occurrence references when their observations differ; missing/ambiguous associations reject.
4. Public semantic links normalize consistently, including declared types, aliases, callable parameters/body, conditions/requires, field routines and attachments. Compare source syntax structure/tokens and normalized reference links where applicable, not by evaluating expressions. Actual optional observations remain subject to their own category rules; absence does not authorize inferred facts. Arbitrary changed bodies, targets, binding sets, argument order or facet kind reject.
5. Namespace-valued occurrences continue in the canonical target's namespace view. Lookup validation follows semantic_reference before checking continuation; the occurrence itself does not become a second facade or obtain lexical fallback. Raw candidate-domain and ownership checks use canonical references, while selected public targets may be occurrence records with equivalent identity.

ConceptExpressionDetails.concept may reference the actual occurrence Concept declaration; its arguments sequence must be the exact ordered **occurrence reference IDs** returned by that Concept's arguments. Those arguments semantically match the canonical Concept's arguments under the rules above, but need not be the same physical IDs. `.concept.arguments`, `.concept.bindings` and Expression.arguments therefore agree on per-use observations without losing the canonical semantic identity. Repeated, explicit, implicit-default, named and forwarded bindings require acceptance tests; nested argument/reference packs are traversed as links, not flattened or guessed.

For contextual fields, keep exactly one **canonical contextual facade** per `(canonical referent, canonical role owner)`. A further occurrence of that same contextual reference uses semantic_reference to that facade and leaves its own referent/role_owner pair null; do not duplicate the pair or physical owner. Its public getters retain the actual per-use observations while semantic identity delegates to the canonical contextual facade. A pair's ordinary canonical referent is never an occurrence record. Occurrence role-owner observations normalize to the same actual canonical relation/resource identity; different actual owners remain distinct.

Canonical semantic IDs exclude coordinates and occurrence origins. Occurrence IDs use the canonical semantic identity plus a stable observation owner, relative CST occurrence and argument/binding slot path, excluding source coordinates and global traversal order. Identical payloads in distinct positions remain distinct occurrence records where needed. Inserting unrelated declarations/blank lines preserves those IDs while updating origins. No reference cycle may be hidden by identity normalization; permitted type/field/query cycles use guarded walks.

The same normalization applies to nested actual declaration views, not only the outer Concept. Generic arguments and binding actuals may reference occurrence declarations; typed Value access remains available only through each value declaration's constant_value. The actual formed witness, selected environment, default-completed ordered arguments and source provenance remain required producer evidence. A missing actual frame/provenance hook blocks implementation acceptance, but is not a missing wire choice: existing declaration payloads plus semantic_reference carry it. No fake Unit/result type, caller-derived origin, or invented pack Declaration is permitted.

## Native facts are prerequisites, not serializer repairs

Checked Expression/Callable/Type/Resource/Relation/Field/Concept/Requirement facts must share the existing Session and retained expression arena. Graph construction and import do not run a second checker, re-evaluate constraints, reparse/reopen source, or extract semantics from report JSON. Existing report coverage and graph coverage are separate contracts.

The bridge must retain:

- Actual contextual member selection `{canonical referent, role_owner, selected environment}` for direct row fields **and resource-owned keys/fields**, with ordered complete canonical member evidence. Resource.fields alone is insufficient.
- Exact Source/View row, nonempty unique key paths, successful View query root, query aliases/locals/projections/joins and row/result types; no fabricated Source query or empty successful View fact.
- Actual namespace status with typed unresolved-dependency reason/obligation and known outcomes; actual Surface term/public eligibility; raw lookup source separately from target and continuation.
- Owner-aware IdentityRole semantics and selected member facts under the invariant below; no report-only reconstruction after native owner loss.
- Formed Concept witness plus actual argument/default/forwarded source provenance; real context-slot Signature proof, without a fake callable result or Unit.
- Ordered family/all then selected/local Requirement facts with actual primary/selected owner, captured environment, condition root and clause origin. Selection must not invent a positional family rebind.
- Actual creation target-scope attachments in outer-to-inner order, and target-name attachments, with real module references, owner paths and origins.

If native checking has already lost an owner, reference context, argument origin or query root, adding a JSON field alone cannot restore parity. The appropriate same-session producer hook must be demonstrated. Missing facts yield explicit unsupported/unavailable behavior, never a generic specialized-class substitute or guessed success. Structural type/expression references may legitimately reach lexical helpers/captured bindings beyond world inventory; import must not demand impossible membership-only proof of every checked link.

### IdentityRole owner retention and serialization invariant

The confirmed native owner-loss probe selected the same named field through distinct R1 and R2 identity owners and obtained the same BoundField with role_owner absent, even though the reference consumer distinguishes those owners. This is an earlier semantic evidence loss, not just a missing JSON property. The field/result schema type alone cannot recover which owner was selected.

The source contract constructs `T.IdentityRole` as a role constraint retaining the exact T reference, including an actual resource, resource-kind input or dependent target formal. It does not mean an unowned nominal marker named IdentityRole. A successful native member operation must retain an owner-aware semantic term/fact, conceptually `IdentityRole(owner=T)`, whose key includes the actual canonical owner and selected context. Alias, optional, nominal identity-carrier and trait/interface forwarding cannot replace T with a generic resource kind or only the final row/type. Pending T remains a real dependent owner with its obligation; it is not a completed resource.

Checking a value against `T.IdentityRole` checks the actual field's **role owner** against T (or the existing resource-kind wildcard) and requires an identity-typed carrier, retaining the existing dependent-owner behavior. The carrier's target is a separate reference: a field selected through First can have type `identity[Other]`, satisfy First.IdentityRole, and yield Other from `IdentityRoleTarget`. That constructor extracts the actual type argument of the checked identity carrier, not the role owner. Optional identity carriers and nominal wrappers preserve both facts; neither can be guessed from a field name, path or resource-row shape. This distinction follows `garns/frontend/templates.py:97–111,471–487`, not a new language policy. Distinct role owners sharing one row are not interchangeable; aliases/diamonds reaching the same selected owner deduplicate.

A completed field selection then records a typed same-session fact `{receiver, raw_source, canonical_field, role_owner, result_type, selected_environment}`. The canonical_field is the actual selected row/resource-owned Field; role_owner is the actual resource/relation selected by the owner-aware operation, not its schema type or the caller. The fact is keyed by the actual member operation/context, so the serializer never independently enumerates a row and infers ownership. The native semantic key preserves owner before canonical result-type projection. Required facts must also cover implicit R.key and cross-owner generic rows.

Publication turns canonical_field into the ordinary Field reference, role_owner into its real declaration reference, and their pair into the canonical contextual facade. Per-use argument/binding observations use semantic_reference occurrence records, not a second contextual pair. Name/lookup targets select that reference; result_type remains the actual field type. Any exposed role-constraint declaration retains its actual kind/reference identity from the owner-aware producer; it is not relabeled as Type, Resource or a fabricated argument list. Import validates the resulting category, pair, canonical-domain and semantic-reference links; it does not rerun IdentityRole matching or prove native compiler correctness.

This is a specified producer prerequisite, not a claim that current native code already implements every owner-aware path. Acceptance must demonstrate two distinct owners with identical row/type, aliases to one owner, constrained generic target formals, optional/nominal carriers, IdentityRoleTarget extraction, and imported contextual lookup identity. If an earlier native operation drops owner, fix that operation and its shared fact/key **before** serialization; adding a field to report JSON is not an acceptable substitute. The prospective owner-aware term may be an internal tagged term or equivalent typed retained fact, but its observable owner invariant and serialization path above are mandatory and do not depend on that internal implementation choice.

### Anonymous query rows use existing type/field records

A checked anonymous/projected row is represented by an actual canonical synthetic Type/record declaration and its ordered canonical Field declarations using existing TypeDetails/FieldDetails and declared_type links. Its name/kind, field labels, result types, scope/binder identity and origins come from the native QueryFact/JoinFact/result-type producers; the graph does not invent a named source record, infer fields from display text or erase nominal declared rows. List/optional/carrier applications refer to that actual row declaration through existing arguments and carrier links. Query aliases and implicit-field locals use existing Local Field declarations with actual binder scope/name occurrence identity, not template formals or inventory members. If per-use observations vary, semantic_reference supplies occurrence views of the same semantic row/actuals.

This fixes the representation choice without claiming producer completeness. The native producer must supply a finite typed field/type graph and source provenance; graph import checks those categories, ordering, local-owner and normalized-reference links without evaluating projection/join expressions or reconstructing a query. Actual anonymous-row, renamed/duplicate-label, key-lineage, nested carrier, query-alias and shadowed-local tests are implementation gates. Missing such facts is P (producer/consumer wiring), not authority to introduce an opaque row payload or fake generic view.

## Complete API/declaration coverage ledger

Classification: **N** proposed new shape above; **E** existing wire/API route unwired or incorrect; **P** native producer/admission loss or missing retained facts; **L** confirmed old limitation/no authority to invent a feature; **U** explicitly unproven old-admission/behavior requiring an acceptance probe, not an unspecified wire choice. This is a coverage obligation, not a claim that every row is implemented. Producer work in flight is not acceptance.

| API/declaration family | Required observation and current gap | Classification / representation decision |
| --- | --- | --- |
| Graph roots/worlds/read/write | Same selected worlds/outcomes, stable ordering, one graph per imported/live artifact; production loaded-CST route without reread/reparse/fallback. | E; existing root/graph records. Explicit documents-v2 snapshot smoke exists; no production flip authorized by this design. |
| World.declarations/find | Exact per-world canonical inventory; root-relative initial/member lookup, all base routes, bound/private/recursive suffixes, contextual errors, complete known inputs. | N for status/projection/contextual references; otherwise existing component records. No lexical helper/projection/facade inventory inflation. |
| Generic Declaration metadata | `identity`, `kind`, `name`, `path`, `origin`, `arguments`, `bindings`, `alias_target`, `constant_value`, `template_requirements`, `target_scopes`. Scalar actuals currently exposed as bare Values in native views. | E/P; existing Declaration/Constant/binding sequences. No catchall generic success for unsupported kinds. |
| Source/View | Generic Declaration class with exact checked row/key/query/private forwarding metadata. | N relation arm + contextual pair; P actual successful query/member facts. |
| Governed Target, including rowless extern | Resource class; row_type/fields/identity_paths/constraints/target_name; contextual lookup of row and actual resource-owned fields. | N contextual pair/domain; E existing Resource/Attachment/Field payloads; P real implicit/member facts. Resource.fields may remain empty. |
| Surface and pending definitions | Distinct projection identity, canonical borrowed members, alias/formal source eligibility, private known outcomes, inspectable terminal and unresolved unknown tail. | N view/status/absent outcome. No fabricated selected specialization or pending edge. |
| Type/Intent/constrained nominal/Primitive/Enum | `base_type`, `requires`, `fields()`, `identity`, enum-variant lookup, optional/null purpose-specific types. | E existing Type/Field/expression records; P actual facts. Primitive authored base exposure is a contract-based correction to the old adapter's ignored base (Type.base_type promises the declared underlying type), not a claim of exact old getter parity or an incidental operator approval. |
| Signature and required context Host | Real Type fields and external method parameters; actual context-slot signature proof; canonical method callee with distinct receiver slots. | E/P existing Type/Callable records. Do not add a callee role overlay based solely on report metadata; old public call callee was canonical. |
| Context/Trait/ValueType/Format | Existing public Type class; actual fields/carrier/constraints/member links. Earlier native producer probes were unsupported; producers are being extended. | E/P, not demonstrated N. Require exact source gates; no generic wrapper substitute. Format declared carrier follows actual API, no codec laws inferred. |
| Record conformance/refinements/rules; use/relationship fields | Preserve actually admitted field/type/reference observations and checked clauses. Current graph plain/header gates reject forms. | E/P until exact route tested. Do not invent missing old public rule APIs; retain/report confirmed old limits separately. |
| Callable Predicate/Policy/Derived/Function/Host/Method/Operation/Query/Question | `parameters`, `body`, `implementation_kind`; Expression `children`, `syntax`, `syntax_kind`, `result_type`, `callee`, `arguments`, `referenced_declaration`, visitor dispatch and no-value body. | E/P existing Callable/Expression/Field records. Signature/host functions have no invented GARNS body; external-kind correction is explicit. |
| Recipe/Profile/Workflow/Coordination/Task | Preserve only actually admitted old declarations/semantics and their actual public classes. | E/P or L per source probe; no new workflow/task execution or blanket native-admission bypass. Recipe needs real callable facts. |
| Concept/ConceptApplication | `condition`, `constant_value`, `concept`, `arguments`, canonical public `identity`, per-use nested `.arguments`/`.bindings`/`.origin`, and visitor dispatch. | N semantic_reference with existing payloads; E/P actual witness/provenance wiring. Settled occurrence contract above; source proof remains mandatory. |
| Template requirements | family/all then selected/local role, expression and clause origin in checking order; current native getter empty. | E/P; existing RequirementRecord and declaration sequence; actual RequirementFact producer available. |
| Creation target_scopes / Resource target_name | Exact actual module references, owner paths/origins, outer-to-inner scopes; creation attachment path currently rejected/getter empty. | E/P; existing TargetAttachmentRecord. No backend/placement interpretation. |
| Field defaults/policies and locals | `declared_type`, `default_expression`, `default_expressions`, `policy_expressions`, Name.referenced_declaration, local `identity`/`name`/`kind`; ordered roots, parameter default max one/no policies, no fake formal. | N for the two proposed nullable routine-sequence links above, E/P for their producers and existing local Field descriptors. Facades delegate, do not copy roots. |
| Query aliases/implicit fields/anonymous projected rows/joins | Expression `result_type`, `children`, `syntax`, Name.referenced_declaration, actual row `fields()`/Field.declared_type and binder identity. | E/P; existing Type/Field/expression records plus occurrence references as specified above. Query execution/report JSON is not a wire substitute. |
| Catalogue/Store/Replica/Projection/RepresentationCatalogue and renaming-related declarations | Actual old generic Declaration class where applicable, complete real native checking, named namespace/member routes if actually supported. | E/P or L per kind. Only demonstrated RepresentationCatalogue terminal route exists; Source/View and ContextAlias are not generic fallback cases. |
| ContextAlias/identity-carrier/IdentityRole | Exact `identity`, selected `referenced_declaration`/lookup target, and forwarding/owner context; no descriptor chosen by name. | P/E; mandatory owner-aware semantic term/fact and serialization invariant above. No recovery by serializer guessing. |
| Literal and scalar values | Decimal/bool/text/null payloads, observed optional result refs, raw literal versus typed constant APIs, semantic value versus occurrence identity. | E/P; accepted value arms, nullable result link and declaration records. No decimal/null template constants or float conversion. |

## Import integrity, identity and compatibility

Validation covers unused records as well as roots. Require exact discriminators/payloads, categories, all-or-none pairs, canonical referents, real owners/view inverses, complete member/field/domain/index/partition/lookup closure, key path structure, query/local/result links and status propagation. Rows use actual supported declared type/record/intent references, not values or unselected placeholders. Key lists are nonempty/unique and paths traverse explicit field/type links with valid terminal categories; no key, constraint, assignability or visibility evaluation occurs.

For rowless resources, test deletion of key facade+lookup against retained canonical owned-member evidence, wrong Record-only owner assumptions, wrong identity-clause origin/type and accidental insertion into Resource.fields. For projections, test deletion of partition+row against retained canonical known domain, wrong public source versus selected target, known absence/private outcome precedence and arbitrary unknown pending suffixes. For one-formal ambiguity, test distinct equal-actual providers and same-provider diamonds, forged context/binding evidence and removal of the required second context. Import proves structural consistency of the supplied checked contract, not source/compiler correctness or malicious deletion of all source facts.

Keep semantic identity keys separate from payload observations. Component/view/edge/contextual-field/projection keys exclude coordinates; legitimate repeated occurrences use stable semantic owner plus relative occurrence identity, not traversal order or entire payload hashes. Blank lines/comments/unrelated declarations update origins without changing existing wire identities. Sharing and permitted reference/field-type cycles remain explicit; owner, referent and pure alias/carrier cycles fail. Expression roots must be complete ordered syntax graphs; failed optional attempts cannot leave malformed reachable or serialized partial expressions.

**Single supported graph format (operator decision).** The current format is the one coordinated v2 described here. Public JSON read/write and generated Rust/Python records support that format only. Remove v1 reader/profile/writer branches, downgrade paths and the explicit legacy-format producer rather than retaining a compatibility route. Reject every other version before linking records with a clear unsupported-version error; do not guess a version from fields or relabel old records. Existing root/library/scalar and selected-world entry APIs retain their semantic outcomes and use this same current representation; no created world may be invented merely to serialize a scalar/library root. Semantic behavior and old known failure expectations remain acceptance evidence, even though their old byte representation is intentionally retired.

Migrate all 22 existing `*.resolved.garns.json` snapshots (20 template fixtures plus shared_type and application) to actual current-format production output, preserving source programs, root outcomes, sharing/identity assertions and stable ordering. Snapshot rewrites are explicit and followed by frozen comparisons; changing an expected semantic result requires separate contract evidence. Add focused snapshots for newly represented namespaces and occurrences. Do not maintain parallel v1 goldens, migration adapters, or permissive compatibility readers. Negative tests use minimal synthetic unsupported-version envelopes to verify rejection, not a second reader or a second fixture corpus.

Current generated Rust/Python JSON/CBOR roundtrips must preserve the same graph links and meaning. Historical raw generated-buffer compatibility is not a requirement; the [GeneratedCBOR finding](Resolver-Application-GeneratedCBOR-FINDING.md) remains historical evidence rather than a blocker or an invitation to add a compatibility stack. Explicit compiler/schema version rejection remains necessary, but supporting older versions does not. This operator decision supersedes all retained-v1, legacy-producer, downgrade and preserved-v1-golden obligations in the inherited ComponentTransport, LiteralTransport, graph-text/schema and prior review documents. Their language semantics, exact-value, privacy, identity, ownership and malformed-input invariants remain in force.

At eventual approved cutover, keep Python resolve_application_sources's user-facing name and use the native v2 capability. from_documents consumes supplied validated CST snapshots; resolve_garns loads once. Missing capability fails explicitly. Nothing here authorizes the flip while implementation/coverage decisions remain open.

## Supersession and required review package

| Earlier normative rule | Consolidated replacement |
| --- | --- |
| Retain v1 read/write, explicit legacy producer, downgrade and parallel compatibility goldens | Operator requires one current format: remove compatibility paths, reject unsupported versions, migrate all 22 current snapshots while preserving semantic assertions. |
| Component roles limited to primary/base/definition and owning membership only | Add non-owning Surface projection role/links/complete known partition; canonical ownership/inventory unchanged. |
| Named base contributes only alias | Named base contributes inherited member domain plus alias; retain actual context before dereference. |
| Every ambiguity needs two distinct declarations | Bounded canonical-formal exception with two distinct actual provider/definition/full-binding contexts. |
| All inspectable namespaces have complete finite universes; unknown always miss | Explicit complete/pending universe, exact known rows, unsupported unknown remainder. |
| Empty projected public subset has no row and always E_MEMBER; inline excluded outcomes | Every known partition name has a root-keyed row; explicit absent distinguishes checked absence from private error. No competing inline excluded-outcome fields. |
| Target contextual domain derives only Resource.fields/row links; referent must belong to record | Include actual resource-owned canonical fields, especially rowless identity key, without changing Resource.fields. |
| Literal result_type always required/intrinsic; raw declaration results globally Type-only | Preserve actual None and scoped actual Declaration observations/classes; validate intrinsic only when Some. |
| Physical occurrence record equals public semantic identity | ViewConstant uses typed value identity; other occurrence records explicitly link canonical semantic references. Physical origins/arguments remain per-use without changing canonical identity. |

The review object includes this full contract and coverage ledger, original Component/Literal drafts, both earlier Namespace reports, remediation history and parent's exact operator-decision record. The same two axes assess technical correctness, scope/provenance, source-owner prerequisites, minimality, open choices and history classification. A fresh replacement is appropriate only if the review interface materially changed; do not exceed two simultaneous review agents or reset history by renaming.

Required proofs include: same/cross-owner generic rows; Source/View and governed Target API classes; rowless extern key; canonical versus contextual fields and nested suffixes; complete/malformed reverse domains; Surface public/private/unmarked/formal/alias/empty/bound/generic/specialization-family cases; Left/Surface known-private and at least two unknown pending names; selected bound shared diamond; named/unqualified bases, distinct equal-binding providers and repeated same-provider deduplication; scalar actual Declaration classes; explicit/default/named/forwarded duplicate-value Concept arguments with semantic identity and per-use origins; literal None versus observed runtime type and no-value/null separation; requirements/attachments; every admitted type/callable/query/member row in the ledger; stable IDs with changed origins; live/imported visitor behavior; migrated current-format goldens and unsupported-version rejection; malformed categories/links/omissions including unused records; generated Rust/Python JSON/CBOR roundtrips; supplied-CST/no-Python/no-source-reopen execution.

**Wire design versus implementation:** semantic_reference, contextual domains, status/projection/absent behavior and owner-aware serialization are specified here. Complete bound-argument provenance, every native IdentityRole path, anonymous/query rows and per-kind admission remain implementation proof obligations under those shapes, not claims of current completeness. A producer failure cannot be hidden by claiming the format is sufficient. Both replacement reviews must return GO before implementation resumes; the user has authorized proceeding autonomously after that gate. Source review, full acceptance gates and production cutover remain required; no additional user confirmation is required merely to start the already-authorized post-GO implementation.
