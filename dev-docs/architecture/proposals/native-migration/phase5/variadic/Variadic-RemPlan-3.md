# Final local correction against 13fe0a3

The two replacement reviewers verified earlier findings and classified the remaining failures as local. This is the review-loop exception for a third local correction. No further corrections in this loop.

- Code and State P2-4. Preserve the binding view of a module formal returned from an inherited alias, including a formal passed from another formal. Reuse the projection of relative arguments already used for member access. Check 202/226 and 204/228 and both forwarding hops.
- Code P2-5. Resolve a unique relative binding path at any forwarding hop, including deferred member selection through an alias. Check 210/238 and both hops.

Both follow the same original-source ruling. Exercise both orders, live and imported roots and library diagnostics. Confirm previous controls, locked release Rust suites, Python and conformance replay. Recheck both axes independently with replacement reviewers because inherited projection now invokes shared relative binding logic. Any remaining blocking finding stops this work.
