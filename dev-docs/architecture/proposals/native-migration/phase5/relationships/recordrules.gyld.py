"""Record rule checks following parityverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    direction = 'DRAFT. Owner directed work through shared compiler failures against Python parity on 22 December 2026. Address scalar record rules in GARNS Rust library and selected checks with synthetic tests and records only. Resource and view checks have different bindings and graph constraints and stay unchanged. No permission inferred to change parser, dependencies, SQL, benchmarks, historical evidence, public inputs or Phase 6.'
    problem = 'Python 554569b accepts record rules for integer ranges and length limits. Its semantics.py rule_decl walks expressions and does not enforce every operand type. Synthetic examples also accepted length of Integer and equality of Integer with Text. Preserve existing Rust rejection of mismatches and unresolved fields. Existing Rust predicate() only handled Boolean terms and equality of fields with identical terms. Applying this narrow test to record rules rejected common bounds.'
    change = 'Use the runtime expression checker with stored fields in their own environment. Follow intent carriers for scalar operations. Compare declared field terms for direct equality even with grouping. In absent(field) or condition allow that optional payload inside the immediate right operand only. Keep unrelated names and expression types checked. Open dependent rules remain obligations with strict completeness distinct from ordinary success. Recheck at concrete bindings.'


class Evidence(Component):
    baseline = 'GARNS db71221 GWZ 41629f9. Public checks and selected analysis across thirteen applications had 9316 diagnostics including 1879 E_COLLECTION_TYPE. Initial scalar trial lost open x==x so test it separately. Check generic integer success, text failure, both request orders and missing independent fields.'
    replay = 'Candidate 7669 diagnostics. Comparing application, mode, file, coordinates and code with multiplicity, zero extra and 1647 removed, all E_COLLECTION_TYPE. KoBoToolbox 1053, KubeRiva OMS 448, Open Science Framework 96, Tactical RMM 48 and CAPEv2 two. Of these 231 KoBoToolbox check errors became pending rather than proven. Changed record-rule failure message names Boolean record rules. All thirteen still require work. No inference of phase completion.'
    remaining = '232 E_COLLECTION_TYPE remain including conditional resource keys. Existing graph record rule publication unsupported in build/application.rs, separately from validation. Keep fail-closed behavior. Further work on compound constants, runtime predicates, host members, generic constraints and other parityverdict limits remains.'


@model
class RecordRules(Component):
    scope = use(Scope)
    evidence = use(Evidence)
