# Publication correction 2

| Finding | Disposition | Closure in test_graph_publication.py |
| --- | --- | --- |
| Code P2-3 and State P2-3 | Check parameter identity against its owning callable and corresponding name syntax. | test_callable_local_edges |
| State P2-4 | Disallow a structural placeholder for a validation input. | test_callable_local_edges |

The test checks call and parameter identities and SQL in both views before damaging edges. Verify the local importer correction with both axes. Keep prior dispositions closed subject to regression checks.
