"""Stored field alternatives following collectiontypesverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. Owner requested union default value handling after the recursive declaration gate. Phase 5 native GARNS stored field checks, tests and records only. No parser, application, SQL, dependency, wire schema or expectation changes. No phase exit.'
    problem = 'All 42 added diagnostic rows in collectiontypes involved a qualified enum variant on a union of an enum and a record. Python 554569b Resolver.run and analysis.analyze both accept the test_provider_identity shape with one provider, and local enum and scalar examples. Both preserve E_MEMBER for a missing variant. They also accept true for Text | Integer. Retain native typed admission on mismatches instead of copying that permissiveness.'
    solution = 'Walk the checked alternatives of transparent field types and optional payloads without expanding recursive collection elements. Compare resolved enum owner and provider frame, preserve hard lookup errors, and reuse scheduled literal admission per arm. Check absence and empty object shape contextually. Admit an exact required input type against a declared arm. Defer genuinely dependent matches for later concrete checking. No evaluation of runtime predicates.'


class Gate(Component):
    evidence = 'From GARNS 4e54cdd and GWZ 084854b. Same corpus inputs and row comparison as collectiontypes.gyld.py. Initial native check 1863 and analyze 1153 diagnostic rows with 2109 library obligations. Removed 327 including all 42 qualified Documenso cases, 236 unsupported constant operations and 49 invalid constants. Zero added. All 26 acceptance assertions still fail.'
    limits = 'Bounded to scalar literals, enum variants, null, empty collections and exact required inputs on stored unions. General nonempty composite evaluation, host callback admission, unrelated single-type defaults, format wrappers and graph publication for fields with defaults remain separate. No new constant representation or first-class object evaluator. Existing stand-alone enum fields can still fail admission.'


@model
class UnionDefaults(Component):
    scope = use(Scope)
    gate = use(Gate)
