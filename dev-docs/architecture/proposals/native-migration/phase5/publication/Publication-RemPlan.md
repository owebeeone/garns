# Publication correction 1

| Finding | Disposition | Closure in test_graph_publication.py |
| --- | --- | --- |
| Code P2-1 | Allocate the provider closure before filling relation edges, preserving ownership across worlds. | test_external_view_provider |
| Code P2-2 and State P2-2 | Require the enclosing validation owner on every input edge. | test_redirected_input |
| State P2-1 | Reuse parameter checks before runtime typing. | test_runtime_parameter_contract |

Adjacent checks cover named arguments and non-Boolean predicates. The shared call graph changes. Fresh Code and State reviewers must verify closure against the complete corrected revision. The scope in result.gyld.py still applies.
