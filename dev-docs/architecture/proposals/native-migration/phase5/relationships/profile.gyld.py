"""Profiling follow-up to switch.gyld.py Scaling and Switch-Resolver.txt."""
from gyld import Component, model, use


class Scope(Component):
    request = 'Owner requested profiling the scheduler slowdown. Temporary probes and GARNS evidence only. No product, dependency or policy change. Current GARNS b2f4562bf23ada03f8f33ae1129edca0147ea8b9, native unchanged from 4944b2e. Historical da8c30ea also uses async scheduling. See templates/retained_selection/source_task.rs resolve_scheduled and run_graph. This comparison cannot isolate the cost of choosing async.'
    setup = 'Use the Switch-Resolver.txt release comparison setup, same host Mac15,7. Retain phase3/timing.rs run and case generation. Restrict the jobs loop to a single size 256 generator and engine, repeating run with fresh sessions for eight seconds. All nominal Integer assertions passed. macOS sample PID 5 1 after about half a second, one process each, then repeat current in reverse workload order. Sampling binary SHA256 062b930c9249ceb6530f470292b61ffb1b8497f54e7ff7f7389ebdbd3b8dbf4d. Use original unsampled timings for speed comparisons.'


class Stacks(Component):
    method = 'Profile-Stacks.tsv. Subtract child counts from each call tree node and assign the residual to its full stack once. Keep stacks inside Db::resolve or Session::resolve_scheduled, excluding parse, setup, destruction outside resolution and waiting main thread. all counts retained samples. hashLeaf identifies hashbrown, core::hash or core..hash.. leaf symbols. execLeaf identifies ::execution:: leaf symbols. These exclude inlined or indirectly called work and cannot bound total scheduler costs.'
    current = 'Current-only inclusive groups. dep has garns_kernel::dependence on stack. intern and union include Sets::intern and Sets::union respectively. both is their intersection. sets counts either once. hash is hashLeaf within dep. Approximate shares of resolution samples, overlapping groups. Sets accounted for 86.0 and 85.5 percent on peel, 62.9 and 61.5 on x14_projected. Dependency hashing and table work alone appeared in about 65 and 54 to 55 percent respectively. Historical resolver also spends substantial time in hash operations. No attribution of the entire timing difference to one function.'


class Counts(Component):
    method = 'Profile-Work.tsv. Run the original release jobs once for both sizes and inspect Db::metrics after timing. First five measures after size are runtime and dependence Work counters. A separate temporary kernel copy counted Sets::intern calls, final nodes length, Sets::wrap calls and distinct incoming (key, dep) pairs before mutation, unions.get queries and hits and final unions map length. Existing Work counters matched across probes. Count instrumented work only, never its timings. Zero stall passes in all four cases.'
    result = 'In native/kernel/src/dependence/runs.rs Sets::run wraps each leaf. dependence.rs Sets::wrap makes 67 fork interning calls per invocation for 32 root bits, 32 path bits and three facet bits. At 256 peel repeated 11201 identical wraps and projected repeated 8192. repeat_forks equals 67 times wraps minus distinct, with subtraction before multiplication. These account for 49.8 and 30.6 percent of interning calls respectively. These are repeated lookups even when nodes are already shared. They are not measured speedups.'
    next = 'First experiment proposed for separate approval. Reuse a wrapped result per identical key and leaf within its owning Sets. Compare extra memory and lookup cost against saved fork work on both jobs and controls with few duplicates. Preserve identity, projections, diagnostics, demand, order and existing growth checks. The pair cache also had 5358 hits in 463337 queries and zero in 160042. Other shapes rely on pair reuse, so these samples alone cannot justify removing it. No change to D-31 or the Switch gate.'


@model
class RelationshipProfile(Component):
    scope = use(Scope)
    stacks = use(Stacks)
    counts = use(Counts)
