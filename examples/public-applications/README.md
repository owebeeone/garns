# Public application regression corpus

Thirteen independently authored, source-backed GARNS application assessments, migrated
to the revised composition grammar on 27 October 2026. Pinned upstream revisions and
licenses are recorded by application. Upstream source and private application material
are not copied into this corpus.

The schemas describe declared persistence profiles and recovered contracts. Exact
accounting is separate from native semantics: a mapped fact, host signature or passing
frontend check does not prove backend execution or full source-semantic equivalence.
Missing guarantees remain explicit in mappings and [SEMANTIC_LIMITS.md](SEMANTIC_LIMITS.md).

## Application index

The 188 GARNS files are individually linked in [FILES.md](FILES.md).
Entrypoints select named worlds and their component families. Backend alternatives
and historical profiles remain separate selections. Filenames such as `assemblies.garns`
are historical filenames; there is no assembly language construct.

| Application | Files | Entrypoint |
| --- | ---: | --- |
| [KoBoToolbox](kobo/README.md) | 11 | [worlds.garns](kobo/worlds.garns) |
| [Tactical RMM](tacticalrmm/README.md) | 5 | [application.garns](tacticalrmm/application.garns) |
| [KubeRiva OMS](kuberiva-oms/README.md) | 5 | [deployment.garns](kuberiva-oms/deployment.garns) |
| [CAPEv2](cape/README.md) | 4 | [application.garns](cape/application.garns) |
| [EOSC OMS Jira adapter](oms-adapter-jira/README.md) | 5 | [program.garns](oms-adapter-jira/program.garns) |
| [B2B Lead Gen and Outreach](b2b-outreach/README.md) | 13 | [assemblies.garns](b2b-outreach/assemblies.garns) |
| [TenantMind AI](tenantmind/README.md) | 1 | [persistence.garns](tenantmind/persistence.garns) |
| [Open edX](openedx/README.md) | 106 | [catalogue.garns](openedx/catalogue.garns) |
| [Open Science Framework](osf/README.md) | 25 | [application.garns](osf/application.garns) |
| [Veo312 Web](veo312/README.md) | 1 | [persistence.garns](veo312/persistence.garns) |
| [Plane](plane/README.md) | 6 | [complete.garns](plane/complete.garns) |
| [Documenso](documenso/README.md) | 5 | [persisted-audit.garns](documenso/persisted-audit.garns) |
| [T2 modulith](t2/README.md) | 1 | [persistence.garns](t2/persistence.garns) |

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
python -m unittest discover -s tests -p test_public_applications.py -v
python -m unittest discover -s tests -p test_syntax_migration.py -v
```

The corpus test checks each app independently, source pins, exact file hashes, mapping
counts, selected resource families and the 100-column convention. `passed` means zero
frontend diagnostics; `complete` additionally requires no reported obligations. Neither
means runtime conformance. Provider defaults, effects, transactions, physical indexes,
collations, backend placement and replication require separate implementation/evidence.

[REVIEW.md](REVIEW.md) records bounded checks and remaining work.
[coverage.json](coverage.json) is the current machine-readable accounting index.
