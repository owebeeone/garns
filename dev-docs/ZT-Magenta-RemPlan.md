# ZT-Magenta â€” merged checkpoint correction plan

Object: final checkpoint review, round 1. No commit/push authorized.
The independent reviewer owns closure; this is the implementer's correction map.

| Finding | Disposition | Originating closure test |
|---|---|---|
| P2-F1 | Restore H1 in authored Written and Default formation: preserve Slot and request Source::ApplyFormed with an explicit empty formed pack when the supplied family has only defaulted/pack formals. Captured elements remain formed and bypass this helper. | `written_module_families_auto_apply_but_captured_families_do_not`: explicit/implicit applications, type-defaulted and pack family, module default, captured expansion failure; both orders, warm, no legacy calls. |
| P2-F2 | Prepare source-containing SCCs once, before application-only cycle projection; share a deterministic authored origin, preserve typed SourceSignature/Slot/Selection terminal outputs. Retain SCC ownership with the cache key to prevent pointer reuse. Dependent applications remain symbolic without selecting provisional registries. | `mixed_source_selection_cycles_are_typed_and_leave_the_session_reusable` uses the exact finding's program; repeated/reversed demands and a valid independent demand. `mixed_cycles_share_one_linear_source_aware_retirement_pass` tests 64 -> 256 ring members, every collected counter <=4.5x. |

Focused tests after patch: source suite 14 passed/6 explicitly unfinished ignored;
mixed-cycle growth passed in debug. Release growth, pure retained cycle regression
and corrected broad validation follow. Full operator completion remains NO-GO;
these fixes do not close the remaining six fixtures, retirement or X-14/X-15/X-17.
