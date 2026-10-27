# Findings outside implementation scope

All observations refer to public revision `9dd166d6c24d9e3f64188a3f8b084f89f3a5742c`.
No upstream, dependency, compiler, runtime or infrastructure repair is authorized by discovery.

| Observation and evidence | Impact and suggested follow-up | Blocks this schema deliverable? |
| --- | --- | --- |
| Current metadata and some declared migration routes differ: Company.organization_id is nullable in models.py but authority SQL requests NOT NULL after backfill; security-evidence SQL has timestamp nullability/default differences; physical indexes also differ. | Confirmed declaration differences, not proof of a broken deployed database. Review actual migration order and deployment state upstream; preserve route-specific profiles here. | No. |
| Early authority CrawlRun, candidate and provenance shapes differ from metadata; later discovery qualification and crawl recovery SQL explain much of the progression. All eight shipped SQL files are inventoried. | Historical differences alone are not current defects. Test the intended complete sequence upstream before asserting deployment equivalence. | No; snapshots and later alternatives remain separate. |
| Several migrations use ADD IF NOT EXISTS. | An existing column bypasses that added definition; source text alone cannot establish every prior database state. Effective profiles state the assumption that the addition applies. | No; this limits deployment claims. |
| Mongo-era descriptions call Mongo primary or SQL flexible, while session.py rejects non-PostgreSQL URLs and Mongo initialization separately requires MONGODB_URI. | Documentation may mislead operators. Review the intended supported deployment and update upstream documentation. | No; authority and alternative helpers are distinguished. |
| Beanie Contact/SocialMedia are Document subclasses absent from DOCUMENT_MODELS. | Definitions alone do not prove registered standalone collections. Inspect intended use before changing registration. | No. |
| Requirements specify beanie>=1.24.0 without an upper bound, while Mongo-session comments refer to 2.x usage. | Installed framework behavior cannot be reconstructed from requirements alone. Record the deployed environment upstream. Minimum-version inherited fields are documented here. | No static blocker; runtime compatibility untested. |
| Dynamic JSON, constructor unpacking and arbitrary Mongo archives admit unknown members. | Open values are a source contract, not missing finite declarations. Known persistence-facing constructors have typed projections and actual preserve_unknown formats; retain recursive JSON extensions. | No; runtime keys are deliberately open. |
| The public checkout contains no license file. | Terms for close source-expression reuse are unestablished. Seek an explicit license before such reuse. | No; schema facts are independently expressed without copying implementation bodies/comments/data. |

The synchronous crawl helper persists gzip JSONL plus newline-delimited visited/hash sidecars and a
completion marker. The asynchronous SQL route has different provider behavior. Deprecated extraction
global-index code follows an unconditional return; it is not evidence of an active writer. The RAG
EMBEDDED_TRACKER constant has no writer reference; active tracking shapes are separately inventoried.
Chroma collection configuration declares cosine distance and is recorded as provider metadata.
These are storage-route facts, not assertions that every alternative runs in the current deployment.
No private data, generated output or old repository history was used.
