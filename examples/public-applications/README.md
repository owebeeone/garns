# Public application regression corpus

Thirteen independently authored, source-backed GARNS application assessments, migrated
to the revised composition grammar on 27 October 2026. Pinned upstream revisions and
licenses are recorded by application. Upstream source and private application material
are not copied into this corpus.

Store syntax now uses `backend("provider", "version")`. Where the assessments did
not establish an engine version, `"source-unspecified"` records that evidence gap;
it is not a validated backend version or a deployable profile. Provider labels are
preserved from the assessments. See [constructor syntax](../../dev-docs/history/2026-11-03-pre-gyld/BackendConstructorSyntax.md).

The schemas describe declared persistence profiles and recovered contracts. Exact
accounting is separate from native semantics: a mapped fact, host signature or passing
frontend check does not prove backend execution or full source-semantic equivalence.
Missing guarantees remain explicit in mappings and [SEMANTIC_LIMITS.md](SEMANTIC_LIMITS.md).

## Application index

The 201 GARNS files (188 source-backed files and 13 analysis entries) are linked in [FILES.md](FILES.md).
Entrypoints select named worlds and their component families. Backend alternatives
and historical profiles remain separate selections. Filenames such as `assemblies.garns`
are historical filenames; there is no assembly language construct.

| Application | Files | Entrypoint |
| --- | ---: | --- |
| [KoBoToolbox](kobo/README.md) | 12 | [main.garns](kobo/main.garns) |
| [Tactical RMM](tacticalrmm/README.md) | 6 | [main.garns](tacticalrmm/main.garns) |
| [KubeRiva OMS](kuberiva-oms/README.md) | 6 | [main.garns](kuberiva-oms/main.garns) |
| [CAPEv2](cape/README.md) | 5 | [main.garns](cape/main.garns) |
| [EOSC OMS Jira adapter](oms-adapter-jira/README.md) | 6 | [main.garns](oms-adapter-jira/main.garns) |
| [B2B Lead Gen and Outreach](b2b-outreach/README.md) | 14 | [main.garns](b2b-outreach/main.garns) |
| [TenantMind AI](tenantmind/README.md) | 2 | [main.garns](tenantmind/main.garns) |
| [Open edX](openedx/README.md) | 107 | [main.garns](openedx/main.garns) |
| [Open Science Framework](osf/README.md) | 26 | [main.garns](osf/main.garns) |
| [Veo312 Web](veo312/README.md) | 2 | [main.garns](veo312/main.garns) |
| [Plane](plane/README.md) | 7 | [main.garns](plane/main.garns) |
| [Documenso](documenso/README.md) | 6 | [main.garns](documenso/main.garns) |
| [T2 modulith](t2/README.md) | 2 | [main.garns](t2/main.garns) |

## Default analysis entry points

Every application has `main.garns` with `mainBuild` and `mainDeployment`.
From the implementation repository root, run:

```sh
python -m garns analyze examples/public-applications/b2b-outreach/main.garns --json
```

These are analysis consumers of existing selected worlds. They do not declare new
physical storage placement, execute deployments or generate executable model code.
Both consumers reference the same world selections. Multiple selected worlds retain
independent resource identities. Historical and alternative profiles remain in the
original profile entry files; the default entry chooses the primary application
profile, with KoBo's two worlds and KubeRiva's distinct storage families kept separate.
Open edX includes its SQL and Mongo selections. Input files and declarations reported
for default analysis can be a subset of the complete source inventory.

`coverage.json` records each default entry's actual analysis results separately from
whole-directory frontend checks and the unchanged source accounting evidence.

## Authoring and scope

The rewrite uses `create Definition<arguments> as name`, explicit `component`
parameters, intentional public formals, direct shared inheritance and selected worlds.
Teaching-only models and unsupported invented operation bodies are removed from app
coverage. Literal defaults remain literals. Genuine clocks, ID factories, codecs and
framework checks retain meaningful contracts and source lifetimes. See
[REWRITE_GUIDELINES.md](REWRITE_GUIDELINES.md).

Current scope includes the corpus, canonical grammar/frontend, synthetic rejection
tests, inventory validation and current documentation/evidence. GYLD, Lark, upstream
applications, runtime backends and physical storage configuration remain reference-only.
No upstream application or provider code is executed.

Each application has `inventory.json` and `mapping.json`. Every inventoried field and
constraint must have an actual declaration target or an explicit reason for a gap.
The checker validates selected resource families and modeled field-provider declaration
targets. It does not implement the provider or prove a codec contract. Open edX records
missing provider bindings explicitly; see its [rewrite findings](openedx/REWRITE_FINDINGS.md).

## Validation

From the implementation member root with pinned dependencies available:

```sh
python -m garns check examples/public-applications/kobo --json --require-complete
python tools/check_public_inventory.py examples/public-applications/kobo --check-selections
python -m unittest discover -s corpus_tests -p test_public_applications.py -v
python -m unittest discover -s tests -p test_syntax_migration.py -v
```

The corpus test checks each app independently, source pins, exact file hashes, mapping
counts, selected resource families and the 100-column convention. `passed` means zero
frontend diagnostics; `complete` additionally requires no reported obligations. Neither
means runtime conformance. Provider defaults, effects, transactions, physical indexes,
collations, backend placement and replication require separate implementation/evidence.

[REVIEW.md](REVIEW.md) records bounded checks and remaining work.
[coverage.json](coverage.json) is the current machine-readable accounting index.
