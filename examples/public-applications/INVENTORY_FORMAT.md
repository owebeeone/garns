# Comprehensive source inventory and mapping contract

The expanded task covers all shipped application persistence modules in the pinned
public sources. Earlier operational examples remain separately identified.
Do not claim full schema coverage from compiler acceptance or a model count.

Each app owns `inventory.json`, `mapping.json`, coherent GARNS domain files and
its README. Inventory source facts separately from persistence-facing behavioral
contracts. No upstream source, private data, old snapshots or application output
is copied. Facts and definitions are independently expressed.

`inventory.json` uses `schema: garns.public-inventory.v1`, `application`,
`source_repositories` (id, url, revision), `discovery` (roots, method, exclusions),
`models`, `contracts`, and `external_dependencies`. Each model has:

- `id`: stable `repository:path:declaration` identity; implicit joins get a suffix.
- `name`, `repository`, `path`, `line`, `kind`, `storage`, `abstract`, `bases`.
- `fields`: an array of field facts with unique `name`, normalized `type`,
  optionality/nullability, generation/default facts, relationship target and
  inverse/delete rules where declared, and evidence locations. Preserve inherited
  and implicit framework fields explicitly, with their provenance.
- `constraints`: an array with unique `id`, `kind`, relevant field names and
  normalized semantics/evidence for keys, uniqueness, checks, indexes and domains.

Inventory enums/value/document shapes and implicit association models, including
dynamic document construction where there is no ORM declaration. Distinguish
abstract models, actual tables/collections, alternative providers and migrations.
Record framework dependencies explicitly and follow public sources when needed
to resolve their persisted model contributions. Do not invent missing tables.

`contracts` lists recoverable persistence-facing query/mutation/job/provider
boundaries with id, kind, repository/path/line, signature and factual roles. This
is separate from exhaustive model/field inventory and is not a reimplementation
of all imperative application behavior.

`mapping.json` uses `schema: garns.public-mapping.v1`, `application`, `models`.
Each model mapping has `source` (inventory model id), `target` (app-relative GARNS
file, module, declaration, and optional resource), and dictionaries `fields` and
`constraints` keyed by every inventoried field name/constraint id. Each mapping
entry has `status: modeled` and its target field/rule, or `status: gap` with an
exact reason and source evidence. Classify gaps as unfinished authoring, native
language expression, provider/backend realization, or source behavior/defect;
only demonstrated native limitations imply a language amendment. A model
without a direct target needs an explicit reason/status; it cannot disappear.
Concrete model mappings also include `selection` with `status` (`default`,
`optional-variant`, `abstract`, or `schema-only`), `assembly`, `world`, and the
fully qualified selected `instance`/`resource` path where applicable. Canonical
resources must belong to coherent selected programs, not remain unreferenced
declarations beside an unrelated selected slice. Cross-domain references must
use the same selected identity family. Incompatible/optional providers need
distinct variant programs or an explicit reason they remain schema-only.

No unsupported constraint may be fabricated. Unsupported indexes or backend
semantics remain precisely documented gaps while their owning models/fields are
still modeled. A broad Json/Text placeholder does not count as precise mapping
of a source structure whose fields are available. Current source field facts
must agree with authored GARNS, not merely appear in the mapping report.

Use builtin scalar carriers, nominal identities, explicit resource references,
same-instance dependency bundles, and natural templates/specializations. Admit
each app independently with `python -m garns check APP --json`; use strict mode
where supported and report open generic definition obligations separately.
Frontend, grammar, runtime and upstream repositories remain reference-only.

## Confirmed supported feasibility

The supported semantic CLI accepts this synthetic program with strict completion:

```garns
module Probe {
    public value Json = null | Boolean | ExactNumber | Text | list<Json> | object<Text, Json>
    public record Row { id: Text; payload: Json; active: Boolean default false }
    public resource Rows of Row { identity(id) supplied }
}
instance app = Probe
```

Do not mark recursive JSON or literal defaults unrepresentable because a runtime
is absent. A logical default/generation/codec declaration and executing an ORM
are different deliverables. Truly unexpressible physical indexes or backend
guarantees require precise evidence and gap accounting; supported semantics must
first be attempted through the existing language.

Preserve the **enforcement locus** of every constraint: database, ORM save hook,
form/full-clean/serializer validation, application precheck, provider protocol or
documentation-only expectation. Django choices/blank/validators do not become
unconditional persisted-state rules merely because they appear on a field.
Conversely, actual database uniqueness and referential actions cannot be weakened
to advisory host checks. Keep public source state admission, intended validation,
and backend-realization limits distinct in both metadata and authored contracts.

## Accounting check limits

`tools/check_public_inventory.py` validates feature bijections and actual target
declarations. It rejects unrelated qualified fields, missing default/allocation
policies, differing known literal defaults, unrelated primary/unique keys, and
detectable maximum-length mismatches in the field's actually bound type. A
many-to-many navigation cannot become a separate stored owner field beside its
association table. Read-only query projections identify the actual query and
parameter; this proves target existence, not the join's semantic equivalence.

PostgreSQL `ArrayField` facts include `array_element_domain`: `storage_nullable`,
`logical_type`, and any actual stored `max_length` or integer `minimum`/`maximum`.
The checker follows aliases to the list element and its bound intent, rather
than confusing outer optionality or list cardinality with element admission.
Django input validation of null elements, choices or array size remains separate
from the stored PostgreSQL array domain.

`--check-selections` resolves canonical targets and follows assembly instances
and shared aliases from authored worlds. A different unselected instance of the
same declaration does not satisfy this check. Profile fidelity and complete
source discovery still require source review. Accounting success and counts of
facts without recorded gaps are not an automatic proof of semantic equivalence.
Selected typed references must resolve to an actual world-reachable instance of
the target resource, including separately selected optional provider profiles.
