"""Isolated experiments following alternatives.gyld.py and wrapverdict.gyld.py. See switch.gyld.py for phase status."""
from gyld import Component, model, use


class Design(Component):
    scope = 'Owner approved separate direct, batch and combined experiments and a history control. Baseline GARNS a63e40574b837d21661c3a2399b45d6aba94ae7d at GWZ 046bae16bb8c8faee0ec3132afa18e10cc062672. Temporary copies only. No production change, dependency change, phase decision, scheduler redesign or relaxation of growth checks.'
    direct = 'In kernel/src/dependence.rs Sets::intern, reserve two initially empty Dep slots per node indexed by nonzero child ID minus one. Look up or install the canonical one-child fork by orientation. Retain the hash index for leaves and other forks. Preserve creation order, metadata, logical levels and every intermediate version. The additional vector costs eight bytes per capacity slot. Memory benefit depends on the mix of forks.'
    batch = 'In engine/src/projection/affine.rs Coordinates::intern collect the source atoms for each domain. Keep site and binding construction. Factor the existing run normalization in kernel/src/dependence/runs.rs, intern leaves, sort by 67-bit atom prefix, partition by successive bits, union coincident leaves and intern forks bottom up. This avoids successive growing roots and changes incidental cache warming. Both applies direct and batch together.'
    source = 'Local probe sources identified by SHA256. variants.py 3ef4458adc16047790cadc0ad937d85106fd088837e3efd598d1d3e106c23a57 and bench/src/body.rs 5455286e83bb07634f15ad4516d10569d92da652be3999e22ca1cb9560e57413. Temporary native builds supplied the historical causal contract at the include path per inventory. macOS 26.6.2 Mac15,7, rustc 1.96, release, offline locked.'


class Measurement(Component):
    work = 'Probe-Work.tsv uses scheduler/work:peel and scheduler/causal_work:x14_projected at 64 and 256, plus 8192 Type atom requests over unique roots or cycling 16 roots. Fresh process per observation. One discarded round then eight measured, rotating builds and reversing case sequence on odd rounds. Generator script order stays fixed. Time in ns covers resolving the prepared sites and collecting answers, excluding parsing, setup and validation. Check Integer at every site and validate singleton membership for atom controls.'
    memory = 'peak_rss is whole-process maximum resident bytes from macOS time -l including setup. Allocation columns come from separate System allocator runs once per direction joined to corresponding timing rows. Count successful allocations including reallocations and full new requested bytes. live_delta is net change in live requested bytes across the measured operation. No allocator overhead. nodes counts sets.nodes_allocated including run allocations. It excludes auxiliary tables captured by memory measurements. reuse counts completed hits.'
    observed = 'At 256 median ms in base/direct/batch/both order were 92.471/50.237/57.429/33.473 peel and 144.524/80.467/144.131/80.754 projected. Direct won every pair at both sizes. Direct preserved 706612 and 786934 node allocations, with median RSS falling from 100.16 to 75.74 and 121.88 to 85.07 MiB. Live growth fell from 56.54 to 44.85 and 61.29 to 48.62 MiB despite 15 and 13 extra allocation calls. Unique roots fell from 41.028 to 6.540 ms and warm from 0.419 to 0.369 ms.'
    reuse = 'Separate untimed baseline trace at peel 256 counted 17 affine domain constructions, 5726 extensions and 3592 distinct intermediate root IDs excluding the final ID within each construction. Later Sets::union calls saw 1035 of those IDs as input or result. This includes regeneration and does not establish that other roots or shared descendants are dead. Batch reduced peel allocations to 452603 nodes. Projected never entered that construction path.'


class History(Component):
    setup = 'Probe-History.tsv uses the same release protocol and a fixed program in every fresh session. Target asks for Seed.Result where Seed recursively peels 16 Text arguments to Integer. A queries distinct modules M0 through M255 applied to Integer,Text,Boolean yielding their first argument. B aliases share Seed.Result. Resolve the first n aliases forward or backward, time the first Target alone then time 256 exact repeats together, requiring identical term ID. Check every answer. live_before includes all live process allocations seen by the meter before Target.'
    results = 'After 0/1/16/64/256 A roots baseline medians were 4.734/4.540/4.359/5.011/4.410 ms and direct 2.925/2.796/2.721/3.138/3.257 ms. Baseline prior node count rose from 0 to 139056 and live memory from 22.83 to 39.05 MiB. Zero includes first use. After 256 B roots baseline took about 11 microseconds with no new nodes. Exact repeats took about 41 ns each.'
    limits = 'Prior unrelated queries clearly increased memory. No consistent monotonic latency cost emerged across these samples. Direct was somewhat slower at 256 than 16 prior A queries. This test cannot rule out capacity or locality effects, extrapolate beyond 256 roots or measure persistent database history.'


class Controls(Component):
    semantic = 'Each temporary candidate passed all 835 reviewed switch.py replay cases and five tests across recipe_sets and position_runs. The 151 excluded cases including 27 superseded captures remain outside these results. Both batch variants also passed an untimed canonical Dep equality assertion against the original left fold for every exercised domain in the 23 changed generators at both sizes.'
    work = 'Use resolver-execution/phase4 driver and receipts.excess on the wrapverdict.gyld.py plan. All 102 pairs returned correct answers at both sizes per variant. Direct matched all 60 metrics per observation and the reference work digest f70d5eadc55e95e441105b63e0496ccd4025fc528a490c961065555db2fcab35. Batch and both agreed with each other at 7c23357593e11c1ff5d59638dbca02e575c5e810205880bb6c0468be6147e7f5. Only set.nodes_allocated, work.node_visits and work.unions changed, each on 46 of 204 observations.'
    failures = 'Probe-Growth.tsv gives all nine work.unions growth failures per batching variant. The existing limit is 4.5 times for quadrupled input. Peel dropped from 224262 to 105904 at 64 and from 967838 to 498132 at 256. This improves absolute work but grows 4.704 times from the lower base. The old counters also omit the new sorting and partition work. Preserve the gate. Investigate growth and accounting before considering batching.'
    orders = 'All 1224 order checks per prototype passed with wrapverdict.gyld.py split procedure for the two large support scripts. Recombined digest for each 24bf4e194123a88151d1f73454ce36b24cc3f5f8e218144209cd76058d0779ca.'


class Conclusion(Component):
    replication = 'Probe-Repeat.tsv balances execution positions over eight further rounds after warmup. First four rounds use forward prior roots and last four reversed for A. At 256 median peel ms fell from 92.363 to 49.873 with direct. Projected fell from 145.090 to 80.215. A fell from 4.469 to 3.239.'
    public = 'Probe-Public.tsv uses temporary native extensions and CLI main on tests/analysis_fixtures/main.garns with JSON. Compare status and stdout and stderr hashes across all builds and calls. Check reported E_WORLD_INCOMPLETE at 16:11 and 22:11 with status 1. Analyze passed complete with coverage and status 0. Eight rotating rounds after warmup. Cold includes fresh Python process, imports, validation and harness overhead with shared parser cache. Repeat is the median of ten timed main calls after one discarded in another process.'
    effect = 'Cold check and analyze stayed near 71 ms. Median repeated check fell from 1.156 to 1.081 ms and analyze from 1.220 to 1.160 ms with direct. One small fixture and one host. No general command speedup inferred. Matching baseline output cannot resolve historical parity gaps.'
    recommendation = 'Advance only direct indexing for a separately authorized production change and independent review. Cover empty sentinel, both orientations, canonical identity, table alignment across reallocation and memory on branch-heavy workloads. Keep batching experimental given growth failures. No evidence here requires changing async scheduling or discarding history.'


@model
class RelationshipProbe(Component):
    design = use(Design)
    measurement = use(Measurement)
    history = use(History)
    controls = use(Controls)
    conclusion = use(Conclusion)
