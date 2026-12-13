"""Restore work checks on the product, preserving the original conformance registry."""
from gyld import Component, model, use
from execution_concepts import Source, Policy, Cites
from switch import SwitchStep

class WorkRestoration(Source):
    """Step 5.3a. Product session metrics come exclusively from Db::metrics()."""
    pair = '44fd3372c303b8ea4eb7459630b0d0a395ad3e8b cc4f884efa497328c7893c23f6ad5e8a62c9b798'
    digest = '997ea8ec7b7cfb002862ccac74ccee5fd0ac57e202dcde617462790666142181'
    evidence = '533 lines added against the 450 estimate, 99 removed. Two independent reviews. The first constraints timing sample grew from 0.0667s to 0.4954s. A serialized release rerun passed all 442 tests, including the unmodified coarse time backstop, the original zero comparisons and all restored counts. All 109 engine and 13 structure tests passed. The complete replay matched the switch comparison digest.'
    sizes = 'Additional review restored 26 exact cold or positive-work checks to 256 and 1024 across nested guards, concept evaluation and shared support. Bounded nested arithmetic stays at 4 and 16.'
    steps = 'Snapshot the existing runtime, store and declaration counters in the session frame, without a resolver request. Keep the original product behaviour and all registered growth inputs. Restore cold and warm work windows for family forwarding, cyclic fanout, primary requirements and scalar defaults at their original scales.'
    checks = 'Exercise all twelve earlier-binding lookup pairs, deep binding steps, declaration pack lookups, specialization node counts, default lookup deltas and registration matcher work. Check repeat tasks, polls, stalls, limit retries, the task ceiling, pack sharing and matcher reuse. The declaration pack fixture links its input a second time to inspect a fresh session before resolution.'
    limits = 'Aggregate engine work cannot recover all previous per-producer and per-body counts. Examples include separate normalization, default, admission, replay, guard, fallback, composition, proof, dependency and publication counts. Unavailable counters are gaps. Warm task reuse and aggregate work do not prove those counts individually. The previous six registry exclusions remain recorded.'

class PatternRepair(Source):
    """Defect handback to the Phase 4 engine implementer during cost restoration."""
    source = 'The original peeling.garns check at bda5dfe3 in template_sources.rs requires zero value-pack comparisons immediately after many. Restoring that assertion found three. An isolated instrumented reproduction located all three in patterns::sequence and patterns::complete, where linked lookup rebuilt singleton arrays already formed during registration. Tail slicing was not the cause.'
    change = 'Intern singleton pattern arrays by exact raw TermId in the engine identity store after formation. Resolve registration and linked references independently. The mapping holds only PackId identities. No kernel or query contract change. No adjustment to the zero bound. Two independent reviews confirmed scope and semantic isolation.'
    distinction = 'This repairs the newly restored comparison check. Recursive dependency projection and other deferred growth failures still require the original final performance measurements.'

class TestNames(Source):
    """Step 5.3b. Content-only names replace work-lane prefixes."""
    pair = '4df8e16ededff3b1f01cd349fd50282a2dbd9075 de4ad063869b5a8b787b7193c93fd4ef5b93ad9a'
    evidence = 'All 24 file moves preserve the original bytes and all 6492 lines. The recorded Git object pairs give the old-to-new name mapping. Historical provenance and fixture paths remain unchanged.'

class WorkBoundary(Policy):
    """Original evidence and the deferred performance obligation remain in force."""
    rule = 'Do not infer full-scale growth from a product sample, or replace a captured threshold with a new observation. Preserve original lineage names in the frozen case sources through the subsequent file renames.'
    cites = Cites[SwitchStep, WorkRestoration, PatternRepair, TestNames]

@model
class ResolverWork(Component):
    prior = use(SwitchStep)
    restoration = use(WorkRestoration)
    repair = use(PatternRepair)
    names = use(TestNames)
    contract = use(WorkBoundary)
