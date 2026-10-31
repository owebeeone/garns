# Rust resolver architecture review

## Scope and provenance

This report records the completed read-only Astra architecture review of the **current Rust implementation in `native/`**, particularly the unfinished parser/resolver and production declarations core. It is an informal architecture and code-quality review, not a formal acceptance review. It does not assess the whole Python/system architecture or treat missing later phases as defects.

The review inspected garns member revision `a91e081d3deb4c86169d7a958dbc36ab179b7bbf`, titled **“Rust resolver Phase 2 core: collection, scopes, imports and exports”**, on **31 October 2026, approximately 16:16–16:18 Australia/Sydney**. At that review's final check, `native/` had no changes from HEAD and no untracked files. These are observations of that snapshot, not a claim about the live development tree when this report was saved.

This document preserves that completed review; it is not a new review of the live tree. Source references were checked narrowly while preparing the report. Relative links and line numbers identify the observed code and can drift during ongoing development. The parent reviewer also independently checked the model, path-normalizer and `Packs::Default` snippets. No builds, tests, source modifications or acceptance verdict were performed as part of the review or this documentation task.

## Overall judgement

The Rust implementation has a sound overall foundation. Localized restructuring is warranted before the production declarations core grows substantially. Preserve the crate design, interned identities, shared pack storage and approved recursive strategy.

The prototype introduces useful Rust-specific improvements. The production declarations core, however, closely mirrors Python `Symbol` fields, string kinds/visibility/flags, optional-field conventions and control flow. Behavioral parity is valuable, but it need not dictate Rust's internal representation. Keep parity JSON as a projection of the domain model.

## Development-cycle policy

**Rust files over 1,000 lines must be physically split only at the end of a development cycle, not mid-cycle.** The observed physical counts were `declarations/mod.rs`: **1,003 lines**, and `prototype.rs`: **739 lines**. The current count of `declarations/mod.rs` is therefore not a present mid-cycle violation and does not justify demanding an immediate split.

Establish responsibility boundaries and interfaces during development. At cycle completion, apply the file-size rule and split files that exceed the threshold along those established boundaries. A mechanical cut of the declarations file achieves less than separating syntax interpretation, collection, linking and reporting responsibilities.

## Ranked recommendations

The ordering below reflects expected maintainability value and concrete correctness concerns, not formal severity labels.

### 1. Strengthen model types and protect invariants

**Evidence.** [`model.rs:13–14`](../native/resolver/src/declarations/model.rs#L13) defines `SymbolId` and `ScopeId` as interchangeable `usize` aliases. [`Symbol` at `model.rs:71`](../native/resolver/src/declarations/model.rs#L71) uses `kind: String`, `visibility: String` and `flags: BTreeSet<Option<String>>`, mixing declaration categories and modifiers while allowing combinations whose validity depends on convention. [`Core` around `declarations/mod.rs:74–82`](../native/resolver/src/declarations/mod.rs#L74) publicly exposes mutable symbol, scope and export storage. The package member-scope invariant is conventional: package lookup checks the string kind at line 854 and unwraps `members` at [`line 855`](../native/resolver/src/declarations/mod.rs#L855).

**Impact.** Wrong ID domains compile, direct mutation can desynchronize indexes, and invalid combinations of fields can spread as templates and composition grow. These conventions also make future changes harder to audit.

**Recommendation.** Introduce distinct ID newtypes, enums for declaration kind, visibility and formal category, and explicit modifiers. Use controlled constructors and insertion operations to preserve storage/index invariants. Represent formal- or package-specific data separately where doing so makes invalid combinations harder to construct. This does not require a large class hierarchy. Convert typed values to legacy strings in the parity/report adapter.

This is high-value foundation work to establish during development; it does not depend on an immediate physical file split.

### 2. Establish one syntax interpretation boundary and separate responsibilities

**Evidence.** CST helpers beginning around [`declarations/mod.rs:95`](../native/resolver/src/declarations/mod.rs#L95) duplicate traversal support in [`cst.rs:46`](../native/resolver/src/cst.rs#L46). The token helpers have different semantics: [`cst::tokens` at line 56](../native/resolver/src/cst.rs#L56) visits direct token children, while the declarations helper at [`line 122`](../native/resolver/src/declarations/mod.rs#L122) gathers descendant tokens recursively. Formal decoding at [`line 588`](../native/resolver/src/declarations/mod.rs#L588), import decoding at [`line 763`](../native/resolver/src/declarations/mod.rs#L763), export decoding inside `link_file`, and reporting from [`line 873`](../native/resolver/src/declarations/mod.rs#L873) all live in one mutable `Core`. At [`lines 503–505`](../native/resolver/src/declarations/mod.rs#L503), an expected name can become an empty string and cause collection to return silently.

**Impact.** Syntax-shape assumptions are distributed across phases. Similar helper names hide different traversal behavior, and malformed shapes can be converted into plausible empty values instead of explicit failures.

**Recommendation.** Introduce small borrowed views such as `DeclarationView`, `FormalView`, `ImportView` and `ReferenceStep`, with explicit malformed-shape errors. Reuse iterator traversal and name direct-token versus descendant-token operations clearly. Collection should consume these views; linking should operate on recorded imports/exports and IDs.

Useful responsibility boundaries are `cst`/`syntax_view`, `model`, `collect`, `link` and `parity`. No second owned AST is needed. Define these boundaries during development, then align physical module splitting with the end-of-cycle 1,000-line policy.

### 3. Centralize file identity and path normalization

**Evidence.** [`join_resolved` at `declarations/mod.rs:650`](../native/resolver/src/declarations/mod.rs#L650) normalizes paths through string splitting. For an absolute POSIX import `/lib/b.garns`, it clears the base, then drops the leading empty component when processing the import. The result is `lib/b.garns`, losing the root. The file-index lookup at [`line 773`](../native/resolver/src/declarations/mod.rs#L773) consequently reports a missing import even when the supplied documents include `/lib/b.garns`.

**Impact.** File spelling and semantic identity can disagree. Rooted Windows paths and path aliases also need an explicit policy rather than incidental string behavior.

**Recommendation.** Introduce a `FileId` and file table with one normalization contract. Either let the loader resolve imports to IDs, or use a dedicated path component that handles both supplied document paths and imports consistently. Preserve original spelling for diagnostics and keep filesystem semantics out of the semantic linker.

The POSIX root-loss defect is established by static inspection. It was not reproduced by executing a test or running the resolver.

### 4. Remove avoidable growing scans and ancestor copies

**Evidence: file provenance.** [`scope_file` at `declarations/mod.rs:379`](../native/resolver/src/declarations/mod.rs#L379) scans all files to locate a root scope. The serializer repeats this lookup in [`scope_owner_json` at line 894](../native/resolver/src/declarations/mod.rs#L894), with the file scan at line 900. With one top-level declaration per file, serialization can perform approximately `1 + 2 + … + N` file comparisons. Diagnostic provenance lookup has an analogous cost.

**Recommendation.** Store file provenance on scopes or maintain a direct root-scope-to-file index. This is a cheap improvement justified even if typical projects contain few files.

**Evidence: import ancestors.** [`link_import` at line 777](../native/resolver/src/declarations/mod.rs#L777) clones the ancestor chain at each recursive edge. An N-file import chain causes quadratic copying and can retain quadratic ancestor storage across recursive calls.

**Recommendation.** Use one mutable push/pop vector of `FileId`s for diagnostic ancestry. Existing `Busy`/`Done` state already supplies cycle membership. When implementing these changes, add meaningful operation-count checks for provenance lookup and ancestor handling, rather than relying only on elapsed-time measurements.

**Recursion policy.** [`core_dump` at line 986](../native/resolver/src/declarations/mod.rs#L986) reaches recursive `link_file` directly, while sized-thread, depth-counted protection currently lives in the prototype. Give production import traversal an explicit depth/stack policy. Keep ordinary recursion and honor the operator-approved design; this finding is not a mandate to replace it with an explicit-stack architecture.

### 5. Make `Packs::default()` preserve constructor invariants

**Evidence.** [`Packs` derives `Default` at `packs.rs:29`](../native/resolver/src/packs.rs#L29), leaving `powers` empty. [`new()` at line 41](../native/resolver/src/packs.rs#L41) initializes it to `vec![1]`. [`power()` at line 52](../native/resolver/src/packs.rs#L52) unwraps the last element at line 54 while extending that table. Packing through a default-constructed instance can therefore panic on its first power-table extension.

**Recommendation.** Implement `Default` by delegating to `new()`. This is a small latent utility defect, separate from the broad architecture findings. The current prototype uses `new()`, so the defect was not observed in the active prototype route. No runtime reproduction was performed.

## Positive foundations to preserve

- The syntax / pure Rust resolver / PyO3 crate dependency direction is appropriate.
- Interned term and instance identities provide a useful foundation for identity and reuse.
- Shared pack tails avoid unnecessary repeated storage.
- Explicit insertion order alongside hash lookup supports predictable output without sacrificing lookup behavior.
- Shared package export tables preserve useful sharing across import relationships.
- Memoized members and the measured recursive prototype show attention to repeated work and traversal behavior.
- Phase-scoped parity evidence is useful. Keep its JSON representation as an adapter rather than allowing it to dictate the Rust domain model.

## Matters safe to defer

Wholesale cleanup of a disposable prototype is unnecessary. Parser-runtime file splitting is not required absent an end-of-cycle policy trigger. Broad abstraction frameworks would add more machinery than the current findings justify.

Prototype evaluator/specialization omissions and limited scans are not by themselves production design failures. Borrowed CST lifetimes are reasonable in the temporary context. If a future retained Python graph outlives the current operation, it will need owned results and stable syntax handles where syntax is retained; that is future boundary design, not a present defect.

## Static-inspection limitations and recommended direction

This review concerns the observed Rust snapshot and the maintainability of its unfinished parser/resolver. It does not establish runtime performance, runtime failure reproduction, system-wide completeness or acceptance readiness. No build or test was run, and ongoing work may change the cited lines and implementation.

Prioritize typed identities and protected invariants, a single syntax interpretation boundary, consistent file identity, the cheap provenance/ancestor improvements, and the `Packs` constructor fix. Establish those structural boundaries during development, preserve the approved recursive strategy, and perform required physical file splitting at cycle completion.
