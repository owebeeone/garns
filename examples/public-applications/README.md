# Public application regression corpus

This corpus contains independently authored GARNS models informed by fresh public
source inspections on 26 October 2026. It is distinct from the invented parser
fixtures and contains no earlier application studies, private application material,
production data, upstream source copies, or historical repository objects.

The expanded corpus accounts for the declared persistence profiles of all thirteen
applications, including shipped modules, inherited framework tables, implicit
associations, provider alternatives and known persisted document builders. The
earlier selected-domain delivery did not satisfy that breadth and is superseded
by the inventories and expanded schemas here. Exact source profiles and exclusions
remain explicit in each application assessment.

**Source accounting is comprehensive; native semantics remain qualified.** Every
inventoried field and constraint has a target or a precise recorded limitation.
The `.garns` files alone do not capture every physical index, referential timing,
collation or provider codec guarantee. [SEMANTIC_LIMITS.md](SEMANTIC_LIMITS.md)
identifies the remaining language and realization work without treating inventory
sidecars as an alternative schema language or claiming an executable application.

## Application and file index

All 200 GARNS files are linked individually in [FILES.md](FILES.md). The entrypoints
below select the documented schema/profile assemblies; incompatible providers remain separate.

| Application assessment | GARNS files | Schema entrypoint |
| --- | ---: | --- |
| [KoBoToolbox](kobo/README.md) | 12 | [worlds.garns](kobo/worlds.garns) |
| [Tactical RMM](tacticalrmm/README.md) | 5 | [application.garns](tacticalrmm/application.garns) |
| [KubeRiva OMS](kuberiva-oms/README.md) | 6 | [deployment.garns](kuberiva-oms/deployment.garns) |
| [CAPEv2](cape/README.md) | 4 | [application.garns](cape/application.garns) |
| [EOSC OMS Jira adapter](oms-adapter-jira/README.md) | 5 | [program.garns](oms-adapter-jira/program.garns) |
| [B2B Lead Gen and Outreach](b2b-outreach/README.md) | 14 | [assemblies.garns](b2b-outreach/assemblies.garns) |
| [TenantMind AI](tenantmind/README.md) | 2 | [persistence.garns](tenantmind/persistence.garns) |
| [Open edX](openedx/README.md) | 106 | [catalogue.garns](openedx/catalogue.garns) |
| [Open Science Framework](osf/README.md) | 26 | [application.garns](osf/application.garns) |
| [Veo312 Web](veo312/README.md) | 2 | [persistence.garns](veo312/persistence.garns) |
| [Plane](plane/README.md) | 8 | [complete.garns](plane/complete.garns) |
| [Documenso](documenso/README.md) | 7 | [persisted-audit.garns](documenso/persisted-audit.garns) |
| [T2 modulith](t2/README.md) | 3 | [persistence.garns](t2/persistence.garns) |

## Task boundary

Deliverables are public-source assessments, pinned source and license evidence,
comprehensive original GARNS schemas, explicit coverage and language gaps, and regression
admission through the supported semantic frontend. Changes are confined to this corpus,
regression test integration, and documentation. Public repositories under the ignored
workspace `scratch/public-applications/` directory are read-only references; they
are not GWZ members or dependencies. No upstream scripts, services, installations,
parser language changes, backend implementations, or dependency changes are part of
this work. There are no credentials or populated example records.

The supplied *Polyglot Database Backend Repositories* report identifies candidates;
it is not a schema or an authoritative source. Its counts and collection names
are checked against pinned public source, and discrepancies are recorded by app.
KoBoToolbox's repositories together represent one candidate. Plane, Documenso,
and T2 are supplementary cases independently inspected from public upstreams.

## Reading the corpus

Each application directory contains an upstream assessment, `inventory.json`,
`mapping.json`, and original GARNS modules. The inventory records the declared
source profile, source revisions, model and field facts, relationships, constraints,
value/document shapes, and persistence-facing contracts. The mapping accounts for
individual facts against actual declarations or explicit unresolved semantics.
Counts distinguish persisted owners from abstract records, enums, nested values,
provider documents, projections, and historical or optional variants.

The frozen index contains 200 GARNS files, 3,762 inventory entries, 27,448 field/member
facts and 30,019 constraint facts. These are accounting totals, not table counts.
All facts have a mapping; explicit limits and profile annotations remain visible.

These schemas describe persisted structure and recovered persistence contracts;
they do not reproduce every upstream imperative operation. Public model identifiers
provide traceability. Missing license evidence is recorded while model facts are
independently expressed; upstream code, comments and populated data are not copied.
Source observations distinguish default backends, optional alternatives, external
providers, and historical definitions. Mutually incompatible deployment profiles
have separate selections instead of a fabricated shared authority.

The expanded persistence schemas replace the earlier domain slices with coherent
selected resource families. Original operational examples remain where useful,
with their narrower behavioral coverage documented separately. Typed resource
identities preserve local relationships; read-only navigation projections avoid
creating extra stored state beside association tables. Literal defaults and fresh
host-generation contracts retain their different lifetimes. Raw stored JSON and
more restrictive decoded values remain distinct where source validation differs.

Templates factor source-supported recurring membership, grouping, audit, reference
and expiration structures. Module dependency bundles preserve one selected identity
family. Full and partial specializations have concrete selection evidence in the
regression checks; their source-specific reasons and selected instances are recorded
by the relevant applications. Open template definitions may still carry generic
obligations even when concrete canonical schema assemblies are complete.

Inventory accounting is evidence, not an alternative schema input for a future
backend. A fact present only in JSON is not a native GARNS guarantee. Mapping gaps
must distinguish unsupported native expression from provider/lowering contracts,
source behavior or defects, and unfinished authoring. Exact source accounting and
compiler admission do not by themselves prove source-semantic equivalence.

## Validation

From the implementation member root:

```sh
python -m garns check examples/public-applications/kobo --json --require-complete
python -m garns parse examples/public-applications
python -m unittest discover -s tests -p test_public_applications.py -v
python -m unittest discover -s tests -v
```

The existing `requirements.txt` pins Lark 1.3.1. No dependency change is necessary.
The regression suite checks every app separately through `python -m garns check`,
following its imports without mixing unrelated application name spaces. It also
admits every file through the canonical syntax parser and checks the assessment
inventory, pinned public source metadata and 100-column convention. The example
command above checks KoBo; the corpus regression command covers every listed app.

The separate frontend promotion superseded this corpus's initial syntax-only
validation. Current `check` resolves admitted scopes, imports/exports, identifiers,
visibility, types, collections, template applications and inherited contracts.
`passed` requires zero diagnostics; `complete` additionally requires no dependent
obligations. `--require-complete` makes that distinction an exit-status gate.
Open generic definitions are retained rather than deleted to manufacture a
complete result; the manifest records actual per-app results and remaining
obligation scope, if any.

Checks do not establish runtime permissions, transaction semantics, adapter
compatibility, task execution or full source fidelity. Those remain bounded by
the per-app assessments and host contracts. The frontend implementation was
reference-only during these corpus repairs; no compiler or grammar change was
made to accommodate an application.

See [coverage.json](coverage.json) for the assessment index and each linked app
README for source-specific findings and limits. Outside-scope findings are
recorded in [FINDINGS.md](FINDINGS.md), and completed review/check evidence is in
[REVIEW.md](REVIEW.md). [SEMANTIC_LIMITS.md](SEMANTIC_LIMITS.md) separates native
declarations, host contracts, source behavior and amendment candidates.
