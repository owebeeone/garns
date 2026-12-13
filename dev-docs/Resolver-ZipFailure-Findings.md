# Findings outside the zip-failure implementation boundary

## supports expressions used as alias values

A synthetic exploratory program used `public alias Check[...Cs] = supports(Broken[Cs...])`, then consumed it in an evaluated requirement. The scheduler returned `E_SCHEDULER_UNSUPPORTED: causal scalar form supports_expr is not migrated` at the alias value. This is a capability limitation in the source scalar route, before zip classification, rather than evidence that the structured failure classifier selected the wrong result. The baseline scalar route also has no supports-expression handler.

Evidence: `/tmp/zip-boolean.log`; the probe used the shared three-pack alias fixture with lengths (1,1,2). It was newly introduced exploration, not an existing acceptance test, and was removed from the zip acceptance suite after identifying the unsupported entry route. The original ownership regression remains unchanged and enabled.

Impact: a standalone supports-valued alias cannot currently exercise the canonical Boolean forwarding path. Existing supported source/requirement probes and direct internal projection tests remain available for this fix. This does not block correcting the reported zip-contradiction case. A separate investigation should determine the intended support for this expression position against the language contract before implementing another scheduler route. No such route is added by this task.
