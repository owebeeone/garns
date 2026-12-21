"""Condition checking after scalardefaultsverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. Owner requested shared compiler fixes toward Python parity on 22 December 2026. GARNS native resolver, synthetic tests and records. No parser, schema, dependencies, SQL, application or expectation changes. No phase exit.'
    problem = 'Python 554569b accepts a record rule block checking a nullable Integer, a predicate guarding length with equality to null, and predicate and intent membership in a literal set of strings. Rust d482cf6 rejected these forms. Python also accepted mixed integer and string set elements here. Retain native operand checking instead of widening acceptance indiscriminately.'
    solution = 'Check each untimed record condition independently. Check membership against each element of a nonempty set literal using existing operand compatibility. In simple name == null or condition guards expose the optional payload only within the right operand. Preserve comparison shape checks and pending checking. Keep query semantics separate.'


class Evidence(Component):
    baseline = 'GARNS d482cf6 and GWZ 641f9f4. Initial candidate 2599 check and 1609 analyze diagnostics across thirteen applications. 2105 library obligations. Multiset delta by application, mode, file, position, code, message and source line removes 1229 and adds 94 including 84 checked record rule failures in place of block rejection. Counts do not prove parity.'
    limits = 'Supported predicate and intent graphs must round trip. Selected records with rules still lack graph publication. Full Boolean flow inference, timed and resource blocks, general collections, quantified expressions and recursive union carriers are separate work.'


@model
class Conditions(Component):
    scope = use(Scope)
    evidence = use(Evidence)
