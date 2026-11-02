# Zip failure implementation — remediation 2

Round two at GARNS `3bc6fea9` / workspace `31037991`: State GO, closing its original sibling counterexample; Code NO-GO with one P2-1. Both reports are filed verbatim. This is the second and final planned remediation of the new authorized implementation object.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| Code P2-1: failed-index recovery discards a canonical-soft receiver-type check | Confirmed by `/tmp/zip-index-red.log`: the exact supported indexing fixture returns `Ok(TermId(27))` instead of hard `E_CONSTANT_OPERAND_TYPE`. Retain that ordinary receiver failure with the structured index failure using the existing required-check carrier. Keep an already-hard receiver failure immediate. No representation, interface, scheduler or dependency redesign is needed. | Fixed integer receiver must be hard; genuinely candidate-dependent receiver and valid list receiver must preserve rejection. Exercise both healthy/failing orders, warm repeats and unchanged producer counts. Retain original ownership and mandatory-operation regressions and existing index/alias/resource/growth controls. |

The Code reviewer classified this as a bounded missing integration, not a new architectural root. Continue the same round-two Code/State reviewers for focused re-verdicts, carrying both prior closures. No additional reviewers are dispatched. The full gate's existing declaration timing failure remains explicit and will be rerun without changing thresholds; it is not self-closed as noise. No push, release or broader component work is included.
