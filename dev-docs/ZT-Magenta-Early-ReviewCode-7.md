# ZT-Magenta — focused regional-composition check

**Verdict: NO-GO for the shared regional invariant until P2-S1 and P2-S2 are corrected.** The named growth path is promising, but it does not establish these premises.

## P2-S1 — coverage compaction can discard a distinct element contribution

**Locations:** `guard_proofs.rs::compact_summary`; `retained_support_composition.rs::retained_projected_region` and representative-image construction.

The new premise accepts an anchor through its projected **pack** provenance. That establishes provenance for element descendants, but does not establish that the anchor’s own aggregate facets have the same image.

Counterexample:

- A use has a wholly projected pack view.
- Its `shape_evidence` is closed.
- Its element values carry parent-seed markers.
- The recipe contains both `(Slice(...), Shape)` and a contained `(Element(...), Value)`.

`compact_summary` drops the contained element region and keeps the slice’s representative. Projecting that `Shape` representative produces closed evidence; the mapped summary can become empty and permission false, although the element value remains dependent.

This is the earlier representative problem in a different form: a conservative coverage anchor does not make every facet at or beneath that anchor uniform.

**Required correction:** retain exact anchor-level facet contributions separately from strict-descendant coverage, or establish complete provenance/permission contributions independently of the selected representative. Geometric containment alone cannot discard a distinct contribution.

**Closure:** a primitive recipe test for closed slice shape plus projected element value, then a scheduler case with known length and dependent elements. Verify exact eager/deferred results, permission dependence and complete coverage, including two successive prefix/tail compositions.

## P2-S2 — projected-origin recognition follows structurally changed copies

**Locations:** `retained_projected_region`; `uses.rs::record_base`/`undecorated`; `source_uses.rs::symbol_use`.

`retained_projected_region` trusts a seed origin found through `uses.undecorated(argument)`. However, `record_base` unconditionally records the ancestry even when a copy changes structural fields.

`symbol_use` changes a `FamilyView`’s environment to `uc.environment`, then records the previous use as its base. The new use can therefore be recognized as uniformly projected while `Binding`/`Argument` descendants consult a different use environment.

The closed-certificate propagation check correctly compares structural fields, but that check does not restrict the separate ancestry consumed by `undecorated`.

**Required correction:** distinguish structurally preserving origin ancestry from general provenance, or validate the actual use’s structural fields before accepting projected purity. Term unaliasing may be handled by an explicit proven rule; arbitrary environment/link/pack replacement must decline.

**Closure:** a projected family-view copy with a token-bearing replacement environment must reject the uniform fast path. Include environment-preserving copies and decorations as positive controls, and compare eager/deferred results.

## Positive findings and limits

The exact-use closed certificates and inductive raw-pack/concat certificates are a reasonable direction. The inspected construction sites retain empty environments and absent links where required; they do not infer closure solely from six facets.

Slice reanchoring also addresses the earlier loss of a common provenance anchor. Checked offset addition is preferable to narrowing arithmetic. Neither improvement resolves the two findings above.

Ran the focused `trace_small` test: **1 passed, 0 failed**. It enables eager/deferred verification for the existing small X15 shape. I inspected the supplied growth log; it records the reported linear storage/comparison/traversal results. I did not rerun the full suite or independently close X14/X15/X17.

This was a live early mechanism check, not a frozen-object acceptance review. No reviewer edits or Git mutations. The production premise, adversarial certificate/region cases and observer work remain prerequisites to final acceptance.
