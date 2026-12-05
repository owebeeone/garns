The proposed persistent representation can preserve identity and equality without the rejected segment cap. Two points need resolution before its performance claims are credible: **skewed-tree traversal** and **logical-length growth independent of stored elements**.

A plain `Concat(left, right)` tree gives cheap construction, but not necessarily cheap consumption. Repeated append followed by successive tail slices can traverse/rebuild quadratic numbers of distinct spans. Repeated prepend followed by far-end indexing can likewise rescan long chains. Join/subrange caches help repeated requests, not distinct ranges.

Count internal node/span visits and newly created nodes, alongside yielded elements. Exercise append and prepend, both-end indexing, successive slices, cross-boundary ranges and different concatenation shapes. Use those results to decide whether balancing, range views or another traversal strategy is necessary.

The representation invariants should be:

- **Content identity:** flat, sliced, left-associated and right-associated constructions of equal elements produce the same semantic pack identity. Tree shape remains representation detail.
- **Collision safety:** dual hashes select candidates; equality still establishes content equality. Skip work only for identical node-and-span provenance or previously collision-validated identities—never merely matching hashes.
- **Checked capacity:** concatenation checks length addition and representational limits before narrowing. A small shared DAG can represent `2^32` elements through repeated doubling. Stored leaf size no longer bounds logical length.
- **Bounded hashing:** extending a powers table must not unexpectedly allocate work proportional to an enormous virtual length. Define and enforce the supported capacity/resource policy.
- **Metadata consistency:** Store dependence/replay summaries, semantic normalization and raw-use proof summaries fold immutable child nodes once. Their node/array indexes must remain valid when content interning returns an older canonical identity.
- **Causal identity:** concatenated projected/raw use views retain origin, offsets, shape evidence and each child’s decoration. Equal semantic elements do not justify merging different causal uses. Coalesce views only when their provenance and decorations permit it.

The consumer migration list is necessary. Ensure `layout` cannot silently describe a concatenation as one array. Keeping a checked contiguous-only prototype reporting API is reasonable if that caller’s construction invariant remains enforced.

Required evidence should include:

- Deep prepend and append construction without flattening.
- Cross-boundary slicing and indexing, including `2^32` bounds.
- Equal content built with different shapes and sharing.
- Forced hash collisions with differences after shared prefixes.
- Semantic aliases normalizing to equal packs.
- Mixed raw/projected causal concatenation with different decorations.
- Scheduler-driven X15 construction **and consumption**, measuring storage, hashing, equality, internal traversal, proofs, projection and reporting.

This is a suitable direction for the demonstrated storage prerequisite. It is **not yet a representation GO or X15 closure**. The first integrated producer/consumer path and the adversarial traversal/capacity probes should settle those claims before the representation spreads.

## Closed-projector conditional feedback (verbatim)

The proposed pruning is sound **only as a certificate about the existing projector’s descendants of a particular immutable use**. It is not established by six closed aggregate facets.

For the exact result of `fallback_argument(term, site, closed)`, the current projection rules support an inductive argument:

- The use environment is empty; constructor and target links are absent.
- Pack/list views have uniform closed provenance.
- `Binding` and `Argument` fallbacks inherit closed evidence.
- `Element` and `Slice` preserve uniform closed evidence.
- `Family` and `Target` construct closed fallbacks.
- `Reference` and `Surface` preserve the empty use environment.

A nonempty **semantic** lexical environment does not invalidate that narrow projector argument: its unseen bindings receive the fallback parent’s evidence. However, do not manufacture a fallback to erase an existing explicit or projected use environment. Such an environment can carry captured lexical causes even when all six aggregate facets are closed.

The implementation should satisfy these constraints:

1. Attach the certificate to exact `UseId` provenance. Do not infer it from `TermId`, aggregate facets, empty environment alone, or arbitrary `undecorated`/`record_base` ancestry.
2. Propagate it only through transformations proven to preserve structural closure. Decorations, raw pack elements, constructor/target links and environment changes need explicit treatment.
3. Prune **caller-specific projection results**, not the canonical recipe globally. Another caller can supply the same semantic value with different causes.
4. Prune only atoms beneath certified roots. Retain ambient roots and uncertified roots.
5. Preserve path validity and failure behavior. Skipping traversal must rely on a production invariant that the recipe’s paths are valid for this concrete semantic root; a certificate cannot silently conceal an invalid binding or index.
6. Treat this as a cause-projection optimization. Semantic evaluation, admission, guards, defaults and independent failures still execute through their scheduler dependencies.

Before accepting the mechanism, use scheduler-only counterexamples plus primitive certificate checks covering:

- A closed fallback containing nested applications and captured semantic lexical bindings.
- Six closed aggregate facets with a token-bearing explicit/projected child environment.
- Closed aggregates with token-bearing constructor or target links.
- Uniform packs decorated with a token, and raw packs containing token-bearing elements.
- Copies that change the environment or links.
- The same semantic application consumed by closed and dependent callers, in both orders and warm repeats.
- Shared failure projection and reporting after deferred composition.

Reusing the existing `Support(call)` scheduling and composition machinery is appropriate. The causal binder should supply its graph-evaluated arguments to that mechanism without synchronous semantic formation.

This is conditional design feedback, **not approval of an implementation or closure of X-14/X-17**. The measured projection cost establishes the need; the certificate, adversarial cases and counted growth must establish the replacement’s correctness and scalability.
