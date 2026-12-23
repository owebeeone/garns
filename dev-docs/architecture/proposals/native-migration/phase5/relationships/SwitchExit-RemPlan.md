# SwitchExit remediation map, round 1

Review evidence for switchexit.gyld.py at GARNS 1b8c331 and GWZ 8885fd2.
This maps the filed findings to proposed changes and replay tests. It grants no implementation authority.
Use the two original review reports for source snippets and positions in native/resolver/src/resolved_graph/build/application.rs.

| Finding IDs | Disposition for one combined correction | Closure test |
| --- | --- | --- |
| Code P2-1, State P2-1 | Accept. Recognize checked modifiers on ordinary fields independently of relationship modifiers at lines 808–830. Keep invalid defaults rejected. | Parameterize the shared row over numeric and text defaults, optional, immutable, key and assignment policy. Compare ordered fields and declared types on live and reimported views. Invalid name and incompatible default controls must still fail. |
| Code P2-2 | Accept. Unwrap documented record members at lines 746–763 while retaining source ownership. | Compare the documented and plain fields in identical records before and after import. |
| Code P2-3, State P2-2 | Accept. Carry the concrete bound record environment through publication and reuse at lines 593–617 and 724–742. Verify the identity scheme before choosing an internal change. | In one world use R[Text] and R[Integer]. Check identity separation, correct id field types, repeat observations and round trips in both declaration orders. |
| State P2-3 | Accept. Resolve provider-owned records for row and nested field types at lines 598–617 and 884–896. | Replay both d.R variants. Check the actual provider on both sides of import, including distinct instances with identical shapes. |
| State P2-4 | Accept. Preserve checked typed identity without inventing a field path at lines 638–644. | Replay identity Text without a query. Verify field visibility, identity semantics and absence of fabricated paths on live and imported views. |

Replay the original failures through from_documents and resolve_garns. Preserve malformed-input rejections, consumer results and the existing successful relationship and query controls. Rerun the route matrix and both independent axes against one settled revision. If shared identity or representation contracts change, fresh reviewers inherit all closure cases under review-loop step 5.5.

Separately, reproduce the public application graph calls and reduce the component and contextual declaration failures. Their first rejection sites alone cannot establish that the five changes above would suffice. Track these results in switchexitverdict.gyld.py.
