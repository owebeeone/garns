"""Phase 5 investigation following inheritedsourceverdict.gyld.py and parity.gyld.py."""
from gyld import Component, model, use


class Evidence(Component):
    authority = 'Observation and proposal only. Owner requested a complete diagnosis of the apparent evaluator gaps before implementation. GARNS 52f1691, GWZ a83132e. No product changes, language decision, review acceptance or phase waiver.'
    method = 'Both public check and analysis modes for all thirteen applications. Filter the 1422 diagnostics by E_CONSTANT_ prefix. Count each reported row once, also grouping by application, file, line and column across modes. In a disposable build log engine failure location, syntax rule and resolver call site. Match to the emitted reports and enclosing syntax. Scans with instrumentation matched the original diagnostic rows byte for byte. Internal attempts repeat and must not be counted as extra errors.'
    totals = '509 rows at 306 sites. Check 306, analysis 203. Nine observed patterns, not nine proven independent bugs. Counts below are rows then sites. The grouping covers reported failures, not unseen failures masked by earlier diagnostics.'
    baseline = 'Python 554569b in isolation. In 35 synthetic library probes even Text default false, Integer default 0.25, list[Integer] default ["a"] and Text default 1 + true passed. Both implementations flag missing references. Python frontend/semantics.py walks many expressions for references and classifies number tokens as Integer. Acceptance does not establish evaluation or permissible conversions.'


class Paths(Component):
    external = '281 / 173. external_resource_type reaches native/engine/src/scalar.rs form fallback through library.rs visit and analysis/calls.rs checked_term. Signature members 140, derived 108, query 32, field 1. Four split declarations missed by the 277 line-text count. Python frontend/templates.py represents resource_kind. Resolve type identity, constraints and references without treating the type as a scalar value.'
    validation = '70 / 35. validation_input hits the same fallback. check_runtime in analysis/runtime.rs skips dotted clauses and library.rs schedules the expression. Host list membership 58, numeric special cases 8, record paths 4. Check typed runtime operands, member access and calls without executing host code. Keep compile-time guards separate.'
    fractions = '65 / 34. native/values/src/evaluate.rs number accepts digits only. Float64 60, ExactNumber 4 and named score 1. Establish target-specific precision, range and transport before admitting fractional defaults.'
    compatibility = '66 / 44. engine/src/compatible.rs maps builtin mismatches to ConstantOperandType. Integer to ExactNumber 28 or Float64 26. Separately integer to Boolean 6, integer to identity 4 and Boolean to Text 2. Adjudicate conversions independently. Do not silently admit all mismatches.'
    absence = '14 / 12. Nine optional defaults reach library.rs default_value as PendingApplication. It unwraps Application only. Five reference named types without explicit optional syntax. Check nullability and deferred binding separately.'
    collection = '4 / 2. scalar/types.rs list compares inferred item types with expected optional elements. Test present and absent elements, intent carriers, heterogeneous lists and typed empty lists.'
    concatenation = '4 / 2. Text ++ reaches scalar.rs fallback. Text + works. Decide permitted constant context and normalization for ++.'
    objects = '3 / 3. Nonempty object defaults hit scalar/types.rs operand on field-name paths. A synthetic key named list yields ConstantRuntime and an unknown key yields E_NAME. Bind labels against the destination shape and validate each value, union arm and nested object independently.'
    argument = '2 / 1. TenantMind runtime Text input to a compile-time value parameter. compatible.rs reports at the bracket and the public diagnostic points at the argument. Python already rejected this with E_CONSTANT_RUNTIME. Follow parity.gyld.py and scalardefaults.gyld.py. Preserve rejection and compare the diagnostic separately.'


class Recommendation(Component):
    sequence = 'Separate type and runtime routing first. Then handle contextual defaults and settle numeric policy across literals and integer conversions together. Resolve object labels and text composition using the same expression machinery. Do not broaden template constants by accident. Recheck downstream failures after each group.'
    gates = 'Use TEMPLATES.md for historical boundaries subject to current/capture/requirements/language_h6.gyld.py and application.gyld.py. Keep exact integers and shared constant list indexing. Paired probes of defaults and value arguments accepted integer addition, subtraction, multiplication, comparisons, logical operations, text + and list indexing. Division, remainder, Boolean equality, membership and ++ were rejected in both. Optional null passed only as a field default. These observations are not requests to admit every operator.'
    verification = 'Require independent positive and negative expectations, generic unbound and rebound cases, checked and selected results, source diagnostics, repeated queries, graph persistence where supported and all thirteen application pairs. Retain historical captures. Any decisions on conversions, precision or scope need explicit provenance.'


@model
class ConstantInventory(Component):
    evidence = use(Evidence)
    paths = use(Paths)
    recommendation = use(Recommendation)
