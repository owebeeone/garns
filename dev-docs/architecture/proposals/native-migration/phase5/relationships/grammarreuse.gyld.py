"""Phase 5 | Resolver grammar symbol lookup reuse"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """DRAFT for independent review after profile.gyld.py. Owner requested grammar-symbol table reuse and a parallel dependency performance probe, recorded separately in mergeprobe.gyld.py. Production scope is native engine scalar and requirement evaluation with internal Db storage and regressions. Leave grammar, values API, kernel, application models, SQL and dependencies unchanged."""
    reason = """A current projected 256 sample showed Kinds construction in 500 of 3643 resolver stacks. Repeated construction scans grammar symbols. Retain one lazy evaluator and one lazy validity handle per active Db parser across suspension. Rebuild on a different parser. Keep local operator values, hosts, proofs, counters and caches per call. No global parser assumptions. Independent handles avoid changing the values API."""
    measurement = """Release comparison against GARNS 06026a13a, using phase3/timing.rs workloads and Integer checks. Eight alternating fresh-process pairs after warmup. Time initial Db resolution separately from parsing, linking, setup, site creation and the repeat pass. Projected 64 and 256 median wall ms went from 19.83 to 16.68 and 84.53 to 71.05, faster in every pair. Peel went from 11.81 to 11.83 and 50.72 to 50.75, no material improvement. Repeat medians below 0.08 ms. Separate probes have different baselines. Do not add their gains or infer application performance or Phase 5 acceptance."""


@model
class GrammarReuse(Component):
    ledger = use(Ledger)
