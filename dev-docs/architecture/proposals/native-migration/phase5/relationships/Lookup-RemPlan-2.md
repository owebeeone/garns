# Lookup remediation at 7b0d2e6

Both axes returned NO-GO. Accept Code P2-2 and State P2-2 as two manifestations of the same missing discriminator. State identified an architectural cause. A component alias can be absent from the selected inventory. No spelling rule can reliably recover the original selection.

* Code P2-2. Remove suffix inference. Exercise test_stripped_projection_and_qualified_reads including a matching source name and a sibling alias. Keep ordinary qualified reads intact.
* State P2-2. Carry checked projection direction, source and receiver in a distinct expression arm. Validate the type and field independently of aliases. Test the stripped xyz path and test_imported_alias_is_a_read_even_when_it_looks_like_a_field with both qualifiers.

Regenerate both graph bindings. Preserve existing plain reads. Use fresh reviewers for the changed wire arm, with both prior rounds for closure. Structural import cannot authenticate an internally consistent replacement of an entire expression by a different valid read.
