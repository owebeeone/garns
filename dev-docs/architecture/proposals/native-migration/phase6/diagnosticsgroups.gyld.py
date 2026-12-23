"""Phase 6 | Follow-up to diagnosticsrepair.gyld.py"""
from gyld import Component, model, use


class Scope(Component):
    reason = """At b314899b the code review identified another consumer of grouped errors. Type defaults and parameter declarations can lose a sibling or duplicate the first error across creation. Diagnostics-RemPlan-2.md specifies the narrow presentation correction. Preserve the public single-diagnostic interface and admission behavior. Both reviews remain required."""
    evidence = """The historical snapshot has temporary filenames but no source strings on line 1457. Reconstruct those two sources from test_validation_cli.py test_imported_template_and_inherited_substitution. Both passes agree on strict completion. The other 1456 replay calls contain their source text."""


@model
class DiagnosticsGroups(Component):
    scope = use(Scope)
