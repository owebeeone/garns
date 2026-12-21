"""Focused Switch change following probe.gyld.py. Acceptance requires a separate verdict."""
from gyld import Component, model, use


class IndexScope(Component):
    ruling = 'Owner accepted the next step after the direct indexing probe. Implement direct indexing in production, rerun benchmarks and regression tests, and obtain independent Code and State reviews. Scope is GARNS native/kernel/src/dependence.rs, regression coverage and local decision and verification evidence. Keep dependencies, scheduler, parser, language, graph contract and consumers unchanged. No batching, eviction, compression, phase transition or threshold changes.'
    target = 'Reduce the cost of interning repeated and distinct one-child forks without changing tree history. See alternatives.gyld.py and probe.gyld.py for measured motivation. No minimum elapsed-time improvement is prescribed.'
    invariant = 'Within one Sets the exact child Dep and its occupied side uniquely identify a one-child fork. Dep zero is empty and never indexes the vector. For each new node append a pair of empty parent slots at its one-based ID minus one. Install a new parent only after allocating it. Retain hash canonicalization for leaves and all other forks. Preserve node metadata, work counters, logical paths, sharing, identities and lookup order.'
    tradeoff = 'The new vector reserves eight bytes per capacity slot including leaves and binary forks. Savings depend on the displaced hash entries. Test mixed growth and measure a branch-heavy control as well as the workloads in probe.gyld.py. Compare reviewed replay, work and order receipts to wrapverdict.gyld.py and public outputs to the immediate baseline. Phase 5 gaps remain separate.'


@model
class RelationshipIndexing(Component):
    scope = use(IndexScope)
