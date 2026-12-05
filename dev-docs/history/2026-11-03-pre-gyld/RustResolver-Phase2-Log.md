# Rust resolver Phase 2 log: core

Phase 2 of `RustResolver-ImplementationPlan-DRAFT.md`: loading and the import closure, collection, scopes, imports and exports, lookup, visibility and duplicates. Pack formals are marked at collection, and the D2/D3/D4 shape rules are checked at declaration. Phase 2 is complete; Gate A covers Phases 2–3.

## Core (`native/resolver/src/declarations`)

- **Collection and linking** (`a91e081`). The state after `Resolver.__init__` plus `link_file` for every file matches the Python reference on all 1,458 distinct programs the unit suite runs (`tools/core_parity.py`: 8,294 symbols, 31 diagnostics, 106 programs with imports). The comparison catches a deliberate one-field change.
- **Split** (`1fe3aa1`). The 1,003-line `mod.rs` was split with rust-split 0.2.1. Items were taken from `explode` chunks and grouped by responsibility; the commit only moves code.
- **Architecture review applied** (`47296db`, per `RustResolver-ArchitectureReview.md`):
  - typed IDs and arenas, closed enums, and role-specific data in `Entity`;
  - one syntax boundary (`syntax`, `references`): a malformed tree is an internal error;
  - file identity with one path normalization contract (`files`), which fixes the POSIX root loss;
  - O(1) scope provenance and a push/pop import stack;
  - linking on the sized thread;
  - `Packs::default`.
  - Counter-based complexity tests cover:
    - an import chain of 64 and 256 files;
    - files with diagnostics;
    - 1,024 and 4,096 declarations;
    - a 2,000-file chain within the stack budget (2.4 KB per level in debug, 1 KB in release, against a 16 KB budget).

## Declaration-time pack rules (`declarations/packs.rs`)

One lexical walk per file, after collection:

- **D2, header shape.** A primary or family-formal header declares at most one pack, and it is last:
  - `E_PACK_MULTIPLE` on each pack after the first, with a note for the first;
  - `E_PACK_POSITION` on a pack followed by a fixed formal;
  - `E_PACK_PUBLIC` on any `public` pack formal, including in specialization headers.

  A specialization's own header may declare several packs, anywhere.
- **D3, expansion sites.**
  - `E_PACK_UNEXPANDED`: a pack name outside the pattern of `...` and of `...[I]`, with a note for the formal.
  - `E_EXPANSION_NOT_PACK`: a `...` or `...[` pattern that names no pack.
  - `E_PACK_NESTED_EXPANSION`: a pack already expanded inside the pattern.
- **D4, specialization pattern shape** (`E_PACK_PATTERN`). Each sequence ends in at most one expansion, which must be last and expand a bare pack name.
- **Pack identification.** A name is a pack when its nearest enclosing binding is a pack formal. Bindings that count: declaration and specialization formals, declaration members (found by the same descent collection uses, `syntax::declaring_nodes`), operation parameters, and `let`, `for each`, `every` and `exists` binders.
- **Cost.** Lookups happen only for names currently bound to a pack, and are counted (`pack_lookups`). The counter grows linearly with argument count (256 vs 1,024).

Interpretations made here (for review at Gate A):

1. **What counts as nested expansion.** An outer `...` or `...[` is `E_PACK_NESTED_EXPANSION` in two cases:
   - every pack it names is under an inner `...` (`Box[Xs...]...`);
   - it names a pack both directly and under an inner `...` (`Pair[Xs, Tuple[Xs...]]...`).

   `Pair[K, Tuple[V...]]...` is accepted: the outer expansion expands `K` and carries `V`'s expansion. An index consumes its packs, so `Xs...[0]...` is `E_EXPANSION_NOT_PACK` (as variadic plan 5.4 states).
2. **Indexing follows the same rule as expansion.** An index whose pattern names packs only under an inner `...` (`Box[Xs...]...[0]`) is `E_PACK_NESTED_EXPANSION`.
3. **Where D4 applies.** The shape rule covers sequences in type positions of a specialization pattern: the pattern's applications and their arguments. It does not reach into value expressions, which are not deduced (D4, non-deduced contexts).
4. **`let` scope.** A `let` binds for its whole block, so a use before the `let` is not reported. This can miss a diagnostic but never produces a false one.
5. **Inherited members.** They do not shadow packs yet; inheritance is Phase 5.

Deferred, with reasons:

- `E_PACK_EXPANSION_CONTEXT` (`xs[Args...]`) needs receiver dispatch (H3): Phase 3.
- A specialization pack that occurs in no sequence reuses `E_UNBOUND_SPECIALIZATION_PARAMETER`, which Python raises at registration (`specialization.py:192`). It moves to Phase 3 with registration and P0-1 rule 4.

Finding for the operator:

- `E_PACK_DEFAULT` cannot occur. The approved D1 grammar has no default on `pack_parameter`, so `module F[...Xs = Integer]` is a parse error (tested). Variadic plan sections 3 and 7 still list the code. Either drop it there, or add the alternative to the grammar so the semantic pass can position it, as is done for `public`.

Evidence:

- `native/resolver/tests/packs.rs` (7 tests): valid uses (forwarding, elementwise, concatenation, indexing, zip, nested-but-distinct, several specialization packs), shadowing by every binder kind, each code with its position, and linear lookups.
- Core parity is unchanged: 1,458 programs, 0 differ. No existing program uses packs.

## Parallel work

The constant evaluator (Phase 4, including H6) is being built in parallel as the crate `garns_values` (`native/values`). See the plan's crate list (amended 31 October 2026).
