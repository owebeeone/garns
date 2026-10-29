# Final Gate 3: merged remediation 1

Initial reviewed source: `66c3efe244c3539b6de99560815455a62ca5276c`.
Both initial reports are filed verbatim. Code raised two local roots; State
raised one local root. Neither reported a new architectural root. This is the
first of at most two remediation rounds within the authorized final gate.

| Finding | Disposition and correction | Required closure |
| --- | --- | --- |
| Code P2-1 | Correct decimal-token ingress in the existing evaluator using bounded decimal chunks and exact integer arithmetic. Do not change interpreter-wide limits or the supported value domain. | Original 4,301-digit literal succeeds exactly in direct evaluation and both frontend consumers under the normal finite host conversion setting; malformed/unsupported tokens remain typed errors. |
| Code P2-2 | Encode existing constant canonical keys without decimal integer rendering in `Symbol.uid`. Keep the public canonical key, equality, hashing and opaque/nonpersistent graph-identity contract unchanged. | Original 450-factor product, equality/adjacent inequality, nested-list keys and selected-world graph bindings/identity succeed without decimal conversion errors. |
| State P2-9 | Route resolved constant aliases through existing formal-aware value admission. Keep bare deduction variables unchanged. Use preceding pattern bindings, retaining pending type context instead of validating against unrelated caller actuals. | Wrong scalar/list aliases hard-fail in both declaration orders and routes, including selected-world analysis; correctly typed aliases, bare value variables, dependent expected-type fallback and empty/nested ordering remain valid. |

All three belong in one combined patch. Editable components remain existing
value evaluation, reference identity encoding, formal-aware pattern adapters,
synthetic regressions and review records. No global runtime setting, dependency,
new value kind, evaluator/selector architecture, backend, scope or migrator work.
Do not modify the unrelated drafts or restore the old IR stash.

The existing public services and representation boundaries remain in place.
Opaque constant UID text is diagnostic/in-graph identity, not a persisted wire
format; its formatting must represent the same canonical values without the
host's decimal-rendering threshold. No compatibility promise is relaxed.

Continue the same two originating Code/State reviewers for focused re-verdicts
on one exact new commit. They verify their original reproductions and inspect
the changed ranges; no extra review or helper axis is introduced. The owner
cannot self-close findings. If implementation requires changing a shared public
interface, architecture or compatibility contract, replace the pair under
review-loop Step 5.5 instead of supplementing it.

Before that checkpoint, run the corrected focused group. Run the full default
database-free suite on the corrected exact tuple, with both re-reviews. Keep
work on main. Gate 3 remains NO-GO until all three findings independently close
and the final regression gate passes; a green initial full suite alone cannot
override the adversarial findings.

Owner pre-checkpoint evidence: **208 tests passed** in **77.429 seconds** in the
expanded focused group. A final **52-test** pattern/value/SFINAE/specialization
follow-up passed in **23.720 seconds** after ensuring fixed references use the
same formal-aware admission. `git diff --check` passed. These are correction
claims pending originating-reviewer closure, not owner-closed findings.

## Executed outcome

Corrected source tuple: `0e2bdeb1b82407ecfbbed12c66fd544855777e46`.
The same originating reviewers independently closed Code P2-1/P2-2 and State
P2-9 and reported **GO/GO**, with no new findings. They retained historical
closures and passed the 208-test focused gate. Complete re-verdict reports are
filed verbatim as ReviewCode-1.md and ReviewState-1.md with the common prefix.

The corrected full default database-free suite passed **517 tests**, with
**zero failures and one skip**, in **372.715 seconds**, exit 0. No production or
test changes were made after review. Gate 3 is accepted at that exact source
tuple. One remediation round was used; no additional round is needed.
