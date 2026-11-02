# Phase-two review remediation — bounded non-architectural completion

Status: State P2-2 remains open at GARNS `426088e`; workspace `355b4c8`; reference-only Taut `5b5280e`.

Round-three verdicts: Code GO; State NO-GO, closing P2-1 but reopening P2-2 through canonical aliases. State explicitly identifies incomplete remediation of the same root, not a new architectural root. The review-loop skill permits: “A third round confined to non-architectural corrections is permitted; any architectural root cause found in it triggers the cap.” This correction is restricted to existing alias proof composition and zip-failure classification; it does not authorize a new proof architecture or broader semantics work.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| State P2-2 | Reproduce direct-versus-aliased independent zip failures. Correct the existing caller-permission projection and apply decisive zip-witness classification at the caller boundary, retaining canonical causes and legitimate lexical support. | Ordinary/indexed aliases and nested aliases; both lexical length orders; several unrelated candidate lengths; direct/aliased forms, cold/warm query order and healthy recovery; genuinely candidate-dependent alias mismatch stays soft; D-25, lexical support, sharing and growth controls stay unchanged. |

The source revision remains frozen while the second correction's combined run finishes. New regressions are built afterward. No prior finding is self-closed. Reviewers must classify any architectural consequence independently; a new architectural root in this third correction stops the lane for an operator decision. No Taut, parser, grammar, dependency, phase-three application or release work is authorized. No push is included.

## Executed result and unresolved representation question

The alias baseline failed at `426088e` (`/tmp/garns-phase2-review-alias-baseline.log`). A bounded correction makes alias projection test permission against the parent token rather than treating any nonclosed cause as permission. Zip failure normalization is also applied after caller projection. Canonical causes remain shared; caller context is not added to producer identity.

`/tmp/garns-phase2-review-round3-focused.log`: five support-edge, twenty probe-source, ten structural-path, six scheduler-alias and eight regression tests passed (49 total, excluding the subprocess's duplicate nested result). Direct, named and twice-wrapped alias forms agree; genuinely candidate-dependent alias mismatches still reject; original lexical-support and D-25 controls remain unchanged.

A broader counterexample then FAILED: `scheduler_review_regressions::alias_zip_witness_must_survive_different_caller_input_ownership`, log `/tmp/garns-phase2-review-alias-ownership.log`. Its shared alias expands three packs with lengths As=length(Xs), Bs=1, Cs=2. Xs belongs to the candidate. The canonical alias can retain the mismatching As/Cs pair and later project that pair as candidate-dependent. But Bs/Cs are fixed unequal lengths, so changing Xs cannot repair the expansion; hard E_PACK_LENGTH_MISMATCH is required. The current result is successful fallback.

This demonstrates a limitation of retaining a single selected mismatch pair before caller ownership is known. The remaining question is whether correct caller-independent storage requires preserving all relevant contradiction witnesses (or equivalent constraints). No new proof representation is implemented here. The next independent review must classify this consequence under the skill's third-correction architectural stop rule.

The candidate intentionally retains the failing test; it is not ignored or weakened. Acceptance remains NO-GO. No full matrix is claimed for this last correction. The previous settled `426088e` completed 509 Rust tests with one preexisting ignore, but omitted the newly discovered ownership case and therefore does not close it. No push/release is authorized.
