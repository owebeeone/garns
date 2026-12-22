"""Stored empty lists following emptyobjectsverdict.gyld.py."""
from gyld import Component, model, use


class Scope(Component):
    authority = 'DRAFT. Owner requested focused empty list support during Phase 5 parity work. Native stored field admission, synthetic regression tests, GARNS records and managed pins only. No parser, application, dependency, SQL, wire contract or historical expectation edits. No phase exit.'
    rule = 'The declared type supplies the missing list element type. Share the empty object traversal of transparent, optional and union types and format carriers in their declaration frames. Evaluate the literal against a concrete list arm in the original field frame. Defer unknown types in library checks and replay bound checks. Preserve ordinary failure for incompatible non-unions and constraint failure for mismatched unions.'
    evidence = 'Python 554569b library check accepted a recursive list format and unbound parameter examples, also accepting [] for Text and a string list for list[Integer]. Retain native typed rejection. No language extension, runtime initialization, codec execution or support for new nonempty expression forms.'


class Gate(Component):
    baseline = 'GARNS b39e6c5 and GWZ 32b0664. Same thirteen application diagnostic comparison as emptyobjects.gyld.py. All 97 rows ending in default [] removed with zero added rows. Open Science Framework cleared 47 check and 47 analysis diagnostics. KoBoToolbox deferred three library defaults on projected types. Obligations 2217 to 2220. Remaining 1519 check and 942 analysis diagnostics.'
    checks = 'test_empty_lists.py covers provider scope, recursive and chained formats, direct and optional lists, union order, invalid shapes, existing nonempty rejection, strict pending behavior and concrete bindings in both orders. Preserve empty object coverage. Verify installed and resolver suites and record application gate separately.'


@model
class EmptyLists(Component):
    scope = use(Scope)
    gate = use(Gate)
