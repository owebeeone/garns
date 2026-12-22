# ExpressionPass combined remediation

* Code P2-1 accepted. Reuse the projected key's declared term when comparing fields and testing membership. Verify test_key_nominal.
* Code P2-2 and State P2-1 accepted as one defect. Keep the declared field or guarded payload for signature checking, preserving outward carrier use. Verify test_host_nominal for both findings.
* Code P2-3 accepted. Check comparison literals in the exact operand's context. Verify test_step_spellings including floating and integer negatives.

Rebuild, rerun native and installed suites and public gates, then obtain both re-verdicts on the combined correction.

The original installed gate also expected rejection of Float64 against literal 8 under the earlier C1 boundary. The later expressionrulings owner decision explicitly supersedes that expectation. Keep the literal as a passing regression in test_record and retain a negative variable comparison.
