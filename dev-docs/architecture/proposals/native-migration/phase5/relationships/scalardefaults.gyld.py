"""Direct stored field inputs following hostdefaultsverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. Owner requested shared compiler fixes against historical Python parity on 22 December 2026. Address stored field defaults from required runtime values and scalar literals on intents. GARNS native resolver, synthetic regressions and records only. No general expression language, intent execution, graph schema, parser, dependencies, SQL, application or expectation changes.'
    problem = 'Against 554569b an ordinary string for a Text-based intent, an integer for an Integer intent and a required Timestamp input used as a field default all pass. Native e1506fd reported E_CONSTRAINT in all three. Python also accepted wrong literal types. Preserve typed admission and the compile-time barrier on required values. Restrictions on dynamic validators are separately checked on their declarations. No runtime validation guarantee follows from default type compatibility.'
    solution = 'Check scalar literals against the direct intent carrier in its own selected scope. For an unqualified required input, compare the actual declared type with the field expectation using the existing host result check. Preserve field and external declarations, optional absence and pending checks. Restrict dispatch to stored field defaults. Runtime arguments to template creation remain errors.'


class Evidence(Component):
    baseline = 'GARNS e1506fd and GWZ 183b9a0. Initial candidate 3173 check and 2170 analysis diagnostics, 2105 library obligations. Compared with hostdefaultsverdict, 921 removed, zero additions on the multiset of application, mode, file, position, code, message and source line. Check and analyze all thirteen without changing coverage settings. No application passes both.'
    limits = 'Compound literals, union types, qualified or computed runtime expressions, evaluation of validation predicates and graph publication for fields with defaults are separate. Do not infer acceptance of a migration phase, backend behavior or representational equivalence.'


@model
class ScalarDefaults(Component):
    scope = use(Scope)
    evidence = use(Evidence)
