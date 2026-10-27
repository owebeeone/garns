# Renamer inheritance stress findings

Follow-up implementation: [NamedInheritancePaths.md](NamedInheritancePaths.md)
implements ordinary inheritance aliases and creation-derived storage paths. The
findings below record the pre-fix behavior and its reproductions.

28 October 2026. Follow-up to the committed naming implementation. The operator
requested stress-testing whether fully resolved renamer paths can omit template
arguments, specifically when a module inherits one template family with different
arguments. This is validation and findings only; no compiler hotfix is made here.

Scope: synthetic frontend/renamer probes. Database adapters, dependencies, schema
lowerers and migration execution remain reference-only. The preceding checkpoint
has already been committed and pushed; this findings document is a later change.

## Confirmed path-addressing limitation

The ordinary frontend accepts:

```garns
module Base<type Id> {
    public record Row {id:Id}
    public resource Rows of Row {identity(id) supplied}
}
module Both inherits Base<Text>, Base<Integer> {}
world App {public create Both as data}
```

After selecting App through a deployment, ordinary member lookup of
`mainDeployment.application.data.Rows` reports an ambiguous inherited Rows member.
The two bound base references remain distinct internally, but the merged member
path does not select one of them. The language deliberately diagnoses inherited
ambiguity on use, rather than rejecting the unused definition upfront.

Therefore the earlier general statement that parameter-free full paths always
suffice was too broad. It is established for addressable named component instances,
not for every currently accepted inheritance graph. A fully resolved graph can
still have an ambiguous exposed member path. We need an explicit rule for inherited
branch addressing: named base edges, or bound-base qualification that carries
arguments or an equivalent resolved branch identity. Merely concatenating source
member names does not solve it. This observation does not by itself select a new
syntax or authorize a grammar change.

A same-binding diamond was separately probed: both branches inherit Base<Text>,
and the Rows member resolves uniquely. That must keep deduplicating the same bound
origin. It must not be confused with Base<Text> plus Base<Integer>.

## Confirmed inventory defects

1. `member_names` includes every `parameter` as a storage candidate, then visits
   inherited type formals. A private Id produces a visibility error even in a
   single-base graph whose storage can be addressed. Publishing the formal makes
   the single-base case work, demonstrating that this is an inventory bug rather
   than a need to change template parameter visibility. Only supplied component
   parameters belong in component traversal; type formals do not allocate storage.
2. Named shared inheritance exposes valid paths through its selected aliases,
   but inventory also enumerates merged unqualified base names. Hidden inherited
   formals then prevent the proposal before those valid paths can be used. Direct
   semantic lookup through a named shared branch succeeds. The fix must separate
   enumeration of concrete component edges from enumeration of merged exported
   names, while proving every selected storage object is included. Simply dropping
   failed lookups would risk silent omission.

These defects block proposals for the affected valid schemas. They do not show
wrong names being applied: every failing probe returned no proposal, and no
migration or database operation was attempted. No code or grammar change has been
made in response to these discoveries.

## Reproduction evidence

A synthetic twelve-case matrix compared ordinary selected analysis to renamer
analysis. Every ordinary graph completed. Four naming cases produced the expected
unmapped proposals: independent creations with different arguments, independent
creations with identical arguments, one inherited base with a public formal, and
forwarded public component parameters. Eight cases failed naming inventory: a
private-formal single base, both two-bound-base variants, both diamond variants,
named shared distinct components, named shared aliases of one component, and
unnamed shared distinct components.

Three additional direct member lookups isolated the addressing semantics:

- Different inherited arguments: ambiguous Rows lookup.
- Same-binding diamond: unique Rows lookup.
- Named shared branch: unique Rows lookup through its alias.

The matrix runner and structured results are retained outside the repository at
`/tmp/garns-renamer-inheritance-stress.py` and
`/tmp/garns-renamer-inheritance-stress.json`. These are synthetic diagnostic probes,
not database tests. Proposed follow-up: preserve these counterexamples as regression
tests, fix component inventory, and settle a canonical address for independently
bound inherited branches before expanding the path guarantee.
