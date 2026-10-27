# Public application schema rewrite

Authorized scope: rewrite the 13 reviewed public application examples to the
accepted composition syntax, improve their explanatory quality, remove the
superseded compiler syntax, and refresh tests and evidence. Begin with Veo312;
review that pilot before parallel application rewrites. Use GPT-6.1 Terra for
application workers. Shared grammar/frontend, tests, corpus-wide manifests and
GYLD evidence belong to the coordinating agent. GYLD, Lark, public upstream
checkouts and database/runtime implementations are reference-only. The separate
LLM spelling proposal is deferred. No private application content belongs here.

## Quality target

A reader should understand the application's persistent data, meaningful rules,
reads and mutations from the GARNS files. Completeness includes real framework
contributions and implicit association tables, but counts and compiler success
are insufficient evidence of a faithful, understandable model.

The examples are language specifications of actual public source behavior, not
mechanical ORM API dumps or invented improved applications. Keep a small entry
point and cohesive domain modules. Separate framework contributions, genuinely
external providers and alternative source profiles from the primary application.

## Authoring rules

1. **Preserve source facts.** Keep every inventoried field, key, relationship,
   default and constraint accounted for. Map it to an actual declaration or a
   precisely described gap/host contract. Preserve source revisions and evidence;
   do not delete facts to make the result smaller or pass a check.
2. **Remove invented application models.** A teaching-only film, fulfillment or
   workflow model must not remain beside the canonical app under an ambiguous
   name such as `domain.garns`. Replace it with source-backed behavior, or remove
   it from the application corpus. Shared synthetic language examples have a
   separate home and do not count toward application coverage.
3. **Use meaningful names.** Prefer source-domain names for modules, selected
   components, providers and operations. No business-facing hash identifiers,
   numbered `sourceFactory` methods or imports whose only name is `P49`. Stable
   opaque source IDs may remain in mapping/evidence metadata. Resolve name
   collisions explicitly with aliases; never silently combine owners.
4. **Put literal defaults at their fields.** Recognized negative numbers, enum
   constants, strings, booleans, lists and documents do not need a host function
   merely because an extractor failed to recognize them. Retain actual nonempty
   defaults. Preserve fresh-container semantics and input omission behavior.
5. **Retain genuine dynamic behavior.** Time, random IDs, sequence allocation and
   database lookups are different operations. Use a small, meaningfully named
   shared contract where the source needs one. A current-time binding is evaluated
   at its declared write/default event, never frozen at module creation. Preserve
   transaction-time versus wall-clock distinctions, update conditions and explicit
   supplied-value overrides. Do not claim the frontend implements their lifetime.
6. **Express supported rules directly.** Use literal constraints, predicates and
   logical uniqueness instead of one opaque Boolean hook per field. A host
   contract is appropriate only for a real external or otherwise unexpressible
   behavior; explain why it is needed, where it runs, and what source behavior it
   promises. Uniqueness and multi-field identity cannot be replaced by an
   unimplemented single-value validator.
7. **Preserve the enforcement locus.** Distinguish stored constraints, ORM
   lifecycle behavior, form/serializer validation and advisory application checks.
   Choices do not automatically become database enums. Observed JSON writer
   shapes do not close an open stored JSON domain. Keep missing, explicit null,
   blank, empty collections and omitted updates distinct where the source does.
8. **Consolidate only equivalent definitions.** Reuse scalar carriers, codecs and
   helpers where their meanings match. Preserve genuine nominal domains,
   per-resource sequences and differing lifecycle rules. Identical shapes or
   template arguments never justify merging two selected resource identities.
9. **Make composition intentional.** Use `create Definition<...> as name` for
   ownership and `component` parameters for existing selected owners. Use `module`
   parameters for reusable definitions/configuration; projection must not erase
   a foreign-key target. Mark only intentionally exposed formals/members public.
   Use direct `shared inherit selected [as name]` and explicit aliases. Worlds
   have composition bodies and must be concretely selected for build/deployment.
10. **Use templates for real reuse.** Repeated contracts and actual source
    alternatives are good candidates. Preserve meaningful specialization and
    bound configuration instead of forwarding many unrelated scalar parameters.
    Do not invent database support, provider alternatives or application behavior
    just to demonstrate specialization; dedicated synthetic fixtures cover that.
11. **Write source-backed reads and operations.** Preserve actual filters,
    authorization, mutation conditions and ordering. Do not invent business
    safeguards, retries, transactions or cross-store atomicity. A declared
    provider contract is not an implemented database/runtime guarantee.
12. **Use only the chosen migration syntax.** Replace `instance`, `assembly`,
    signature `method ... returns`, pure-host `returns`, explicit shared-inherit
    `using`, and selector-only world wrappers. Preserve operation result blocks,
    adoption `using`, and other unrelated uses. Do not introduce the deferred
    identity/reference, optional, punctuation or query spelling proposals.

## Concrete baseline observations

These observations refer to member baseline
`59420afb1dd6d27df2e449def6405e97b0520c08`; locations may move during rewriting.

- [OSF's recorded cleanup](osf/FINDINGS.md:60) already corrected hashed hooks
  for literals and misleading single-value uniqueness validators. Preserve it.
  Its [write-time and fresh-container limits](osf/FINDINGS.md:82) remain real.
- [Kobo billing](kobo/billing.garns:5) has `sourceFactory1` through
  `sourceFactory7`; their source meanings deserve names rather than numbers.
- [Open edX field contracts](openedx/field-contracts.garns:15) capture native and
  stored type arguments; this is meaningful reusable structure. Its many hashed
  profile/component names and mechanically repeated selected contracts obscure
  that structure. Consolidation must preserve genuine receiver/provider bindings.
- [Veo's scalar declarations](veo312/persistence.garns:14) repeat equivalent
  carriers under field-specific names; assess reuse without erasing real nominal
  intent. Its README identifies `domain.garns` as invented teaching material.
- [Documenso's update contracts](documenso/persisted-schema.garns:14) repeat
  per-model write-case/resolver declarations. Distinguish actual source differences
  before consolidating them; repeated layout alone does not prove equivalence.
- [CAPE validation](cape/persistence.garns:51) exposes field-level blank/length
  machinery. Prefer comprehensible shared rules while retaining enforcement locus.
- [Kuberiva's profile notes](kuberiva-oms/README.md:62) distinguish open document
  projections, provider worlds and ORM callbacks; these distinctions must survive.

## Worker ownership and acceptance

Each application worker edits only its assigned directory, including local
renderers and mapping metadata. No shared compiler edits, global `coverage.json`
edits, GYLD changes, Git operations or dependency installation. Report compiler
defects with a small synthetic reproducer; the coordinator owns those fixes.
Read existing source evidence first, consulting only the pinned public source
when a real ambiguity requires it. Never execute upstream application code.

Each worker reports what became clearer, preserved source/profile boundaries,
renamed/removed artifacts, the supported check command and results, and remaining
obligations or gaps. Update artifact fingerprints only after actual verification;
never relabel an old pass as a new result. Keep source revisions unchanged unless
the owner authorizes a source-version update.

The coordinator reviews the pilot against these rules before dispatching the
other 12 apps. Then one worker per application can proceed in parallel. Shared
grammar and inventory-reader changes remain centralized. Final gates check new
syntax, rejection of legacy forms, public visibility and selected identities,
source-accounting mappings and every application's supported frontend check.
Run the full shared gates once on the settled integrated tree; repeat only checks
affected by subsequent changes. Compiler acceptance, source fidelity and runtime
evidence remain three distinct claims.
