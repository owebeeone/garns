# Formatter remediation evidence, round 1

See plan.gyld.py and text-addition.gyld.py for the governing proposal.
Both reviews cover c2bb112. The two independent syntax findings share one root.

| Finding | Disposition | Closure check on the plan |
|---|---|---|
| Consistency P2-1 | Gate activation on separately authorized runtime parity | Trace test_calls through both spellings, including mixed operands, before enabling any canonical emission |
| Consistency P2-2 | Require proof of Text for each substitution | Trace integer literals and aliases through preview and write refusal |
| Safety P2-1 | Limit success to eligible inputs | Trace unresolved inputs, integer inputs, grouped text and untouched multi-file refusals |

These are design counterexamples. Executable regressions belong to implementation.
