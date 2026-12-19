# Publication correction 3

Both State findings are local. Apply the review-loop local exception once. Only importer validation and test cases change. Code reported GO. Recheck both axes against the corrected tuple and stop the loop there.

| Finding | Correction | Verification |
| --- | --- | --- |
| State P2-5 | Require callable-local parameter references in the owning inventory. Preserve captured formals. | test_callable_local_edges orphan and historical concept checks |
| State P2-6 | Require linked runtime literals of the corresponding kind outside raw binding heads. | test_callable_local_edges erased number with and without a type and both SQL controls |
