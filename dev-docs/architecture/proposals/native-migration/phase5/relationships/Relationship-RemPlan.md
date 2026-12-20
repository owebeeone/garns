# Relationship corrections against 224b063

Accept the four local P2 reports, representing three distinct failures of the requested publication contract. Merge the fixes and regressions together.

- Code P2-1. A name alias may link to a checked Resource. Preserve the distinct guards on instance and shared targets. Close with test_relationship_through_resource_alias for both field spellings.
- State P2-1. An ordinary field cannot conceal an identity application behind the supported alias indirection. Close with test_alias_cannot_hide_stripped_relationship and the intact alias control.
- Code and State P2-2. Only field_modifier nodes supply inverse and deletion paths. Close with test_relationship_names_are_not_modifiers, including the analysis properties and both graph views.

All five affected test cases failed before correction. The 78 focused tests passed after it. The importer now admits a previously excluded target category for name aliases. Use fresh reviewers to recheck this compatibility rule, including all original counterexamples and the cumulative diff. Keep the full regression gates and historical evidence intact.
