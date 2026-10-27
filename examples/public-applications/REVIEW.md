# Public corpus migration evidence

The current migration supersedes the historical checks below where files or syntax
changed. Source revisions remain pinned. All thirteen applications are rewritten by
application-scoped Terra workers after the reviewed Veo312 pilot, then integrated
against the strict grammar and inventory gates. No upstream code was executed.

Current validation and exact counts are in `coverage.json`; hashes are refreshed
only after fresh checks. Shared regressions reject superseded syntax and preserve
selected identity, visibility and operation results. Direct/chained source and view
aliases reject mutations. Inventory checks reject nonexistent provider creation
references, including members falsely attributed to an enclosing module.

Source-faithful cleanup removes invented domain/operation models, replaces numbered
payload names with producer/field names, inlines true constants, and consolidates
identical clocks/factories while preserving lifecycle timing. Source-specific dynamic
contracts, physical policy gaps and unverified provider behavior remain explicit.
Open edX's missing provider bindings are recorded as gaps rather than reconstructed
from coincidentally matching types. See `openedx/REWRITE_FINDINGS.md`.

The previous review reports below describe their original snapshots; they do not
certify changed syntax or runtime realization.

## Historical corpus review

# Corpus review and validation record

## Follow-up: nested field-provider template capture

A source-comment clarification explains that DjangoFieldContract's nested Hooks
signature captures Native and Stored from its enclosing module instance. Provider
is the required context binding's name; Hooks has no independent argument list.
The equivalent XBlock contract follows the same scoping rule. Declarations and
behavior are unchanged, and the affected artifact/evidence hashes were refreshed.

The new `test_nested_field_provider_captures_enclosing_template_arguments` loads
the actual field-contracts file and instantiates Text/Integer and Integer/Text
contracts together. It checks each provider's resolved method argument and result
types in both conversion directions. The focused regression passed; the contract
file also passed strict checking with zero diagnostics and obligations. This
follow-up does not claim a rerun of the historical full campaign below.

A separate ordinary-expression call-checking limitation discovered by a synthetic
probe is recorded in FINDINGS.md. Template capture is verified; no frontend or
grammar changes were needed or made for this clarification.

Final frozen source profile: 26 October 2026. Expanded artifacts supersede the
rejected selected-domain delivery. `coverage.json` fingerprints every GARNS file
and each application's source inventory, mapping, assessment and supporting
artifacts. Source accounting and native semantic coverage remain distinct.

## Scope and independent review

Changes are confined to original public-source schemas, source-accounting tooling,
regressions and documentation. Pinned public scratch repositories and the supported
frontend are reference-only. No upstream application code was imported or executed;
no installations, services, migrations, compiler changes, commits or pushes belong
to this work. Workspace status shows the corpus, two regression files, the audit
tool and member README only. Public checkouts and frontend cache remain ignored.

A separate read-only reviewer found no remaining source-fidelity blockers in the
reviewed frozen files. Its conditional final acceptance required OpenEdX's final
strict check and CAPE's final accounting result; both owners subsequently passed
those gates. Independent review samples and automated cross-checks included:

- Source model/subclass discovery across the four largest Django applications,
  framework ownership and implicit associations. The installed OpenEdX forum
  plugin was followed to its actual local SQL models rather than treated as a
  wholly remote provider. Its twelve concrete tables, abstract contribution,
  inherited fields and migration graph are included.
- Actual field-bound domains: all 1,267 OpenEdX VARCHAR bindings, 882 MySQL integer
  bindings, 521 OSF VARCHAR bindings, Veo's Permission codename width, all seventy
  PostgreSQL arrays, and thirty-nine Mesh SQL CHAR/VARCHAR declarations. Nullable
  children, input-only validators and SQLite's lack of VARCHAR enforcement remain
  distinct from actual stored domains.
- Documenso's 53 Prisma tables and 30 Prisma enums, 20 conditional client clock
  bindings, 21 nullable JSON columns, insert-omission defaults and typed codec
  postconditions. SQL NULL, JSON literal null, raw values and decoded projections
  retain their separate meanings.
- All 73 OMS and 46 B2B foreign-key policies against pinned source and actual
  owning fields. ORM-only cascade/orphan behavior is not promoted to SQL cascade.
  B2B's 33 current stored table column sets were also compared directly.
- Association navigation in Veo, KoBo and CAPE: read-only projections use actual
  join rows rather than duplicate persisted set fields. Same-instance references
  are checked from actual selected worlds, including optional provider variants.
- CAPE's actual raw BSON report binding and linked presence view. Missing keys,
  present null, known typed fragments, shots and integer counts survive without
  requiring all optional processing plugins to emit fields.
- Actual selected primary, partial and full T2 template bodies and Documenso's
  primary/partial audit shapes. Dependency bundles retain selected type families.

This is bounded source review of the declared pinned profiles, not a proof of
arbitrary deployment plugins, all upstream business code or backend execution.
Physical policies and host postconditions remain explicitly qualified in
`SEMANTIC_LIMITS.md` and the per-application mappings.

The reviewer revalidated all 62 distinct current Git revision pins: 45 through
public scratch Git objects and seventeen through exact official upstream GitHub
commit endpoints. The added [openedx-forum 0.5.0 release](https://pypi.org/project/openedx-forum/0.5.0/)
was checked against official PyPI metadata, its exact source archive SHA256 and
the source license hash. Its AGPL declaration and license evidence match the
inventory. These provenance checks do not grant permission to copy upstream
expression; the corpus retains independently authored factual models.

## Accounting checker evidence

The shared checker validates exact field/rule/key targets, source-feature bijections,
known typed literal default agreement, primary/unique field sets, actual bound
length and nested-array policies, many-to-many storage separation, signature methods,
format policies, and selected instance reachability from worlds. It also compares
nominal reference families with actually selected target instances.

Sixteen focused regressions include negative cases for unrelated qualified paths,
key presence masking allocation, Boolean versus numeric defaults, unrelated unique
rules, unused correct length intents, wrong nested element bounds/nullability,
unselected resource families, duplicated association storage, missing query
parameters, missing signature methods and missing open-format policies. All sixteen
passed before the consolidated campaign. Metadata flags alone do not prove native
semantics or source equivalence.

The final manifest records 3,762 inventoried entries, 27,448 field/member facts and
30,019 constraint facts. Entries include abstract models, enums, nested values,
projections and historical/optional variants; they are not table counts. Every fact
has a keyed mapping. Twenty field annotations describe nineteen excluded B2B
framework-state fields and one disabled Tactical provider branch, not silently
missing stored columns. The 4,635 constraint annotations include native physical
policy gaps, provider contracts, source behavior and profile accounting; they must
not all be interpreted as grammar deficiencies. The 1,495 selected resource
mappings span the explicitly documented profiles, not one fictitious deployment.

## Compiler admission

All thirteen whole-application checks pass with zero diagnostics and fully
instantiated read dependencies. Ten are strict-complete as whole applications.
The supplementary canonical schema programs also pass `--require-complete`:

| Application | Canonical strict program | Whole-directory open obligations |
| --- | --- | ---: |
| Plane | `plane/complete.garns` | 3 |
| Documenso | `documenso/persisted-audit.garns` | 6 |
| T2 | `t2/persistence.garns` | 3 |

Those retained obligations belong to open generic definitions, not unresolved
canonical schema instances. The regression suite checks both whole directories
and the three strict canonical programs; it does not erase templates to manufacture
completion. The supported frontend validates admitted static contracts and does
not execute providers or establish distributed transaction guarantees.

## Consolidated regression result

The full supported suite ran **159 test methods in 923.005 seconds**. All compiler,
canonical strict, selected-specialization, syntax, frontend and audit-tool tests
passed. One subtest failed because two Tactical authoring-helper fingerprints were
captured before the same owner's final CAPE presence repair updated those shared
helpers. No GARNS schema, inventory or mapping changed in that repair interval.

The two exact evidence hashes were refreshed. The affected
`test_comprehensive_accounting_and_selected_resource_families` method was rerun
against all thirteen frozen applications and **passed in 214.659 seconds**, using
the supported content-addressed parse cache. This rechecked all evidence hashes,
field/constraint totals, actual selected resources and discovery flags. There are
no remaining known failing methods. This is a full campaign followed by a focused
successful metadata-repair check, not a claim that the first full invocation
returned success.

All 200 GARNS files also pass the 100-column/trailing-whitespace scan. Final
`git diff --check` is clean. Hygiene scans found no private application references,
archived repository paths or machine-specific absolute paths in the corpus and
its two tests/audit tool. Public scratch references and the frontend parse cache
remain ignored. No grammar, frontend, runtime, dependency or history modifications
were made by the corpus task; no commit or push was performed.
