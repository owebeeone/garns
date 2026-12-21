"""Acceptance ledger for wrap.gyld.py. See Wrap-ReviewCode.md and Wrap-ReviewState.md."""
from gyld import Component, model, use


class Timings(Component):
    method = 'Wrap-Timings.tsv compares GARNS 09e97e5 before and 834852e after on Mac15,7 arm64 macOS 26.6.2 with Rust 1.96.0 release. Same Phase 3 timing.rs run function as profile.gyld.py, old flag false on both builds, printing db.metrics().0.work after timing. Each fresh process runs one case. Time resolution only in microseconds, require Integer at every site. Peak RSS in bytes via /usr/bin/time -l covers the whole process. Seven measured pairs per case after an excluded warmup pair, alternating order, after first for odd rounds. Report untrimmed medians.'
    controls = 'Create 8192 paths before timing with Db::path(InputPath::Root(i)). Time 8192 db.atom calls with Facet::Type and black_box of the result. Unique indexes i, warm indexes i modulo 16. Both include the same parser and registry setup outside the interval. Measurements are local estimates. No cross-host claim or phase threshold ruling.'
    measured = 'At 64 then 256, median peel ms 26.649 to 19.604 and 128.100 to 93.888. Projected 37.534 to 32.217 and 174.671 to 146.538. All four improved. At 256 peak RSS medians in bytes were 105136128 to 105103360 and 127664128 to 127827968. Small differences in process peaks do not measure exact cache size. These workloads remain slower than the earlier da8c30ea measurements in switch.gyld.py.'
    observations = 'Warm 15.959 to 0.426 ms. Unique 40.629 to 41.477 ms with one high 54.666 ms after sample retained. Unique peak RSS 79233024 to 79396864 bytes. Extra map storage scales with distinct wrapped leaves. The lookup adds one visit per request. At 256 the expected reductions from Profile-Work.tsv are 750467 minus 15331 and 548864 minus 17411. Measured reductions exactly match at 735136 and 531453.'


class Evidence(Component):
    suites = 'Temporary release copy with the Phase 1 historical causal include, kernel compared to committed sources. Locked offline cargo test --release -p garns_kernel -p garns_engine -p garns_resolver --tests --no-fail-fast passed 763, one separate clock test ignored by default. Reviewed switch.py replay passed 835. Python unit passed 1143. Fresh CPython 3.13.12 installation of offline macOS arm64 abi3 wheel SHA256 cae5ed096cffdac149d0368fe33b4a87edea5617170c842aa72c5c4ea2ca884f passed 161 tests blocking imports of Lark, garns.frontend, garns.values and garns.resolved_graph.adapter.'
    work = 'Reran resolver-execution Phase 4 measure.py driver using switch.gyld.py registry digest and retained exclusions. All 102 size pairs passed 60 metric checks, work digest f70d5eadc55e95e441105b63e0496ccd4025fc528a490c961065555db2fcab35. Against the earlier Switch work receipts just work.node_visits changed. Of 204 observations, 162 fell, 10 stayed constant and 32 rose, at most 1.34 percent. Other counters matched.'
    orders = 'All 1224 order controls passed. Recombined 100 whole generator records and 46 bounded records for supports/positive and supports/work:consumers as in switch.gyld.py. final/orders.py combine digest 24bf4e194123a88151d1f73454ce36b24cc3f5f8e218144209cd76058d0779ca matches the prior result. No cross-host repeat.'
    repeat = 'After all other jobs, reran unique using the same seven pairs. Wrap-Unique.tsv medians 40.999 to 41.445 ms and peak resident bytes 79249408 to 79413248. Small slowdown consistent in direction. Ran the ignored kernel environments prefix clock separately with load averages 3.30, 6.98 and 6.18. Minima 10.5 and 47.0 ms. Report only because small case fell below the 50 ms assertion floor.'


class Decision(Component):
    status = 'Accepted at GARNS 834852e1965b56486ccb7b8f55f52223285c7e24 and GWZ 8353279b76286017a4c5d2ee26b457632fcc2235 after Wrap-ReviewCode.md and Wrap-ReviewState.md reported GO. One peer-blind round. Zero findings or known escapes. This accepts the local completed-path cache only. The unique-case overhead is recorded alongside the gains. No redesign required. No change to outstanding Phase 5 gates.'


@model
class RelationshipWrapverdict(Component):
    decision = use(Decision)
    timings = use(Timings)
    evidence = use(Evidence)
