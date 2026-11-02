# Zip failure implementation — remediation 1

Round one reviewed GARNS `651d55ba` / workspace `d615e699` / Taut `5b5280e`. Code reported GO, State reported NO-GO with P2-1. The merged implementation verdict is NO-GO until that finding closes. This is the first remediation of the new authorized implementation object.

| Finding | Disposition | Closure evidence |
| --- | --- | --- |
| State P2-1: canonical sibling recovery discards another zip operation | Confirmed by the exact synthetic source: `/tmp/zip-sibling-red.log` fails because a required hard error becomes `Ok(TermId(27))`. Preserve mandatory failed checks as separate shared obligations inside the structured carrier. Never merge their fact arrays or union evidence to decide whether all are rejectable. Extend runtime/canonical typed views to project these obligations; collect them at expansion and binder recovery seams, plus analogous mandatory scalar/recovery seams. At owning boundaries, all retained checks must permit rejection; otherwise report the first hard check in source order. | Original and reversed expansion order, warm repeats, both healthy/failing orders, genuinely eligible contrasts, partial-pending recovery, producer reuse; original ownership tests, resource/retry and unchanged growth/golden gates. |

This remains GARNS resolver-internal. No parser, grammar, Taut, values semantics, dependency or public-format changes. The accepted design's one-operation fact identity remains: a mandatory-check node references separate operations rather than combining their lengths. This is a localized failure-obligation container, not a general proof algebra or a new resolver execution route.

Because the correction extends structured publication and the reviewed call graph, the next numbered review uses two fresh replacement reviewers, each inheriting the prior axis findings and original-counterexample closure duty. They replace the round-one pair; no additional current-round reviewers are dispatched. No implementation acceptance or push is claimed.
