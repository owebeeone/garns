The regional premise can distinguish the closed prefix from the projected tail, but **“first structural step below Root” is not currently stable under composition**. One representative per region can therefore understate the next summary.

Consider child atoms:

```text
Element(Slice(Root(Xs), 1, n), i)
```

They all belong to the child’s first-step region `Slice(Xs,1,n)`. When `Xs = [closed 0] + projected T`, current projected-pack element lookup normalizes their images to:

```text
Element(Root(T), i)
```

Those images occupy different first-step regions for every `i`. A representative records only one of them.

The defect becomes consequential on the next composition. If `T = [closed 0] + projected U`, the recorded representative `Element(T,0)` is closed, while omitted elements still depend on `U`. A later purity/pruning decision can then discard that dependence. Root-only summaries avoided this particular problem because all those images shared root `T`.

Before proceeding, establish a representation that preserves complete region images:

- Preserve a common slice provenance anchor through rebasing; or
- Represent translated intervals/region transforms symbolically; or
- Use the exact eager rule whenever a region splits and its complete image cannot be represented safely.

Enumerating every resulting element region may restore correctness while recreating quadratic summary work, so count summary entries, merges, region transformations and projection visits.

The production premise must certify **the entire region’s reachable structural uses and facets**, including decorations and captured lexical environments. Certifying one final representative atom is insufficient. Root-level atoms remain exact and separate; overlapping regions must not be merged merely because their ranges overlap.

Strengthen deferred-composition verification to compare complete region coverage or its equivalent—not the existing root-symbol lists alone. Test at least:

1. Two consecutive prefix-plus-tail compositions as above.
2. A closed first element and dependent later element, then the reverse.
3. Slices crossing raw/projected boundaries.
4. Nested slicing with nonzero offsets.
5. Different facets, constructor/target paths and captured lexical bindings.
6. Failure, caller-order and warm-repeat cases.

Keep exact eager materialization as the semantic definition. The proposed structural premise is a useful direction, but the summary’s composition rule needs this correction before one-representative regional deferral is safe. No X15/X17 closure is warranted yet.
