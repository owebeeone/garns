"""Baseline checks are evidence about the unchanged resolver, separate from the new model."""
from execution_concepts import Source

class NativeChecks(Source):
    """Baseline run during integration, in the delivery lane on the Mac."""
    original = 'cargo test --offline --locked -p garns_resolver -p garns_values -p garns_syntax passed 576 with one ignored timing test. The product sources were unchanged throughout.'
    capture = 'Initial frozen suite, separate oracle workspace. 560 passed, three clock failures and one ignored. The two failing binaries passed all 28 tests with --test declarations --test probe_sources -- --test-threads=1 in a new capture directory.'
    completion = 'First capture had 1269 scripts. The focused repeat had 107. The 103 overlaps were byte-identical. The four missing scripts brought the external replay input to 1273 complete records. Neither run reported a capture fault.'
    clocks = 'Under concurrent load, import-chain time grew from 0.0181 s to 0.1152 s and diagnostic provenance from 0.0056 s to 0.0354 s. Nested guard shape 2 grew from 430.54 ms to 2820.58 ms. Each exceeded the sixfold backstop. No work-counter failure at those sites.'
    interpretation = 'Clock results vary on this shared machine. These are observations with existing tests and unchanged limits. They preclude a general R2 verdict. Keep the failures alongside repeats.'

class Conformance(Source):
    """Mandatory replay and freeze checks using the complete combined capture."""
    runner = 'All 42 harness tests passed. No oracle or generator check skipped. The tripwires retained native/oracle fnv1a64:d341efa514146e22 and native/cases/src fnv1a64:5157a14aa4561914.'
    captures = '986 cases matched the comparator, with no rendering collisions. The 113-case reclassification sample had zero changes. All 204 cases from 102 generators reproduced their captured inputs and passed against the oracle. Six historical tests were dropped in Phase 0.'
    independent = 'Of 166 authoritative scripts, 19 still disagree, exactly OW-01 through OW-19. The ledger has zero open or proposed entries. 140 of 140 rows and 10 of 26 probe functions pass. A closed oracle error is still a failing answer.'
    timing = 'The replay started while the final evidence tables were being integrated. No compared inputs changed. At the first candidate, structural lint covered 43 files. Kernel 2279 of 7000 lines, engine 979 of 12000, cases 1439 of 800 and conformance 3124 of 2000. Decl absent as planned.'
    limit = 'No replacement evaluator is running. The replay does not show that variadic source programs now resolve correctly.'

class Repetition(Source):
    """Keep timing failures visible alongside successful repeats."""
    serial = 'Full repeat with --test-threads=1, 562 passed, one ignored and one clock failure. Declaration linking grew from 0.2417 s to 1.5220 s, above sixfold. A separate replay process was busy at the time. Three subsequent runs of the eight declaration tests alone passed.'
    final = 'A third run with --test-threads=2 passed all 563 active oracle tests with one ignored. Both full repeats produced 1273 files byte-identical to the completed first capture. No capture faults.'
    integrity = 'SHA-256 944e4242ec439162e4978cdee1fd7c195d1926a3c2d78f289250a6b2b97c7c6b over sorted records of UTF-8 basename, zero byte and binary SHA-256 of the capture file. The combined, serial and two-thread sets agree.'
    interpretation = 'The input observations are reproducible. Clock variability remains. Do not conclude that the machine is calibrated or that all R2 workloads meet the backstop.'
