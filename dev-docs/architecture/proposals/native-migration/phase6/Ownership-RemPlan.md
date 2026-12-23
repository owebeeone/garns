# Ownership review correction

| Evidence | Scope of correction | Controls |
|---|---|---|
| Code and State P2-1 | Include declared query and predicate parameters in selected owner checks | Uncreated target fails, created target passes, query graph retains target |
| Code and State P2-2 | Complete inherited declarations under the selected receiver | Check and analyze agree on invalid ownership and inherited local creation |
| Code P2-3 | Prove the intrinsic role constraint on a target header | Universal and receiver-specific roles complete in both modes, scalar fields and wrong owners still fail |
| State P2-3 | Carry consumer world restrictions through file aliases | Direct and forwarded world dependencies fail in modules. Build use remains valid |
| State P2-4 | Look through transparent identity type declarations | Wrapped records fail and wrapped text passes |
| Native regression | Preserve direct inspection of selected declarations without relaxing authored world checks | Unmodified corpus_captures and world dependency tests |

Rebuild and repeat historical comparison, native suites, legacy import blocking, unit tests, public application tests and peer-blind review. Use strict checking to expose residual obligations even when diagnostics agree.
