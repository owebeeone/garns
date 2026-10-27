# Backend schema IR and plugin interface — merged verdict

Status: **accepted at GARNS `5f7ca35b2a857e14798b2cc1413c4f90975b8aa5` /
workspace `9d41fc2241380a883232da603bf0de8d0451ebc5` after
BackendPluginInterface-ReviewConsistency-3.md and
BackendPluginInterface-ReviewSafety-3.md both reported GO. This accepts the bounded
draft design for the next implementation increment only.**

This disposition supersedes historical preparation/NO-GO status in the DRAFT and
prior-round records. It does not amend the reviewed contract bytes, freeze a
complete general IR or certify executable lowering, runtime behavior or databases.

## Final object

- [Backend interface design](BackendPluginInterface.md).
- [Initial logical schema IR slice](BackendSchemaIRSlice.md).
- [Final Consistency verdict](BackendPluginInterface-ReviewConsistency-3.md).
- [Final Safety verdict](BackendPluginInterface-ReviewSafety-3.md).
- [Checkpoint ledger](BackendPluginInterface-Checkpoint.md).
- [Exact accepted content hashes](BackendPluginInterface-AcceptedContent.json).

## Findings and closure

| Root cause | Discovery | Final disposition |
| --- | --- | --- |
| Operation requirements lacked an explicit lowering input | Both initial axes independently | Explicit purpose/selected-plan bundle, transaction derivation and artifact identity; closed by both |
| Initial IR had no narrow shared validation oracle | Initial Consistency | Bounded integer/resource/expression slice, presence semantics and negative cases; closed |
| Verification evidence lacked connection scope and validity | Initial Safety | Binding identity/generation, replacement and setting-change invalidation; closed |
| Derived expression type was not related to its destination | Both replacement axes independently, classified non-architectural | Exact nominal equality before mapping, including narrower and same-bounds nominal counterexamples; closed by both |

Blind convergence occurred twice: on the missing operation input, then on the
Derived destination-type omission. Initial reviews produced four P2 reports across
three distinct roots. First-remediation reviews closed those and found two P2
reports of one local root. Final focused reviews have no open findings.

Exactly two reviewers covered each revision. Shared-interface remediation used a
fresh replacement pair; local second remediation continued that pair with context
intact. Reports were filed verbatim and blocking findings were not self-closed.
Two remediation rounds were used; no third architectural-root stop condition arose.

## Evidence and limits

The initial implementation baseline passed 42 backend/reference/analysis tests.
No implementation code changed during the design remediation. Review closure is
based on independently retraced document-level counterexamples and positive/negative
oracles, not execution of an unimplemented schema IR or backend generator.

PostgreSQL stored-routine lowering is recorded as a future extension with caller,
effect, authority, host-binding and transaction semantics preserved. General IR
coverage, command generation, physical mappings, codecs, runtime verification and
actual database conformance remain subsequent implementation work.

The separately recorded direct-insert reference-coverage defect remains unresolved
and affects interpretation of mutation-only usage findings. It does not block the
accepted design and was not added to this review's implementation scope.

All checkpoint and evidence commits are local. Nothing was pushed under this
review authorization. The pre-existing module-policy edit remains excluded.
