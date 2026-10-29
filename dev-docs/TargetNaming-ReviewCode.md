# TargetNaming — CODE-AXIS REVIEW

**Review object:** Target naming frontend implementation, `5b76e718d7b729ce47dd9f2a9b16b3c66c28e0ea..1719cf7c1269cf03e3df1539dc347a88f603fb05`; implementation acceptance candidate, 29 October 2026.

**Baseline:** GARNS `1719cf7c1269cf03e3df1539dc347a88f603fb05`; workspace root `101c9d26d5cd074037f6c53aaa7ed8b9bee3b04c`. Sources were read from the checked-out files and the exact baseline-to-candidate Git diff. Both repository HEADs were verified at the start and end; neither moved. The only untracked files were the explicitly excluded drafts and review prompts.

**Date:** 2026-10-29

**Axis:** Code architecture, binding interfaces, compatibility and public surface. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings established.

---

## 0. Evidence base

Read the complete canonical `dev-docs/TargetNaming-PromptCode.md`, member and workspace `AGENTS.md`, workspace `AGENTS_GWZ.md`, and the review-loop skill.

For the Surface mandate, read `TEMPLATES.md`, `garns/resolved_graph/api.py` and `examples/target-naming/naming.garns` before reading implementation code or controlling design documents.

Inspected every changed file in the exact object:

- `TEMPLATES.md`, especially the target naming section at lines 157–186.
- Both controlling documents: `dev-docs/ScopesAndMigrator-DRAFT.md` and `dev-docs/TargetNaming-Implementation.md`.
- All six lines of `examples/target-naming/naming.garns`.
- Grammar changes at `garns/grammar.lark:108`, 256–258 and 712–713.
- Complete new `garns/frontend/target_naming.py`.
- Creation and registration changes in `composition.py`, `module_creation.py`, `instantiation_context.py` and `resolver.py`.
- Resource checking in `semantics.py`, including its surrounding active-reference and selected-instance traversal.
- API, exports and adapter changes under `garns/resolved_graph/`, including graph construction, resource discovery, structured paths and attachment lookup.
- All 186 lines of `tests/test_target_naming.py`.

Also inspected existing shared binding and ownership machinery: `CreationBinder.bind`, lexical environment capture, `composition.selected`, resolver lookup and active-reference capture, context allocation/sealing declarations, and graph construction’s diagnostic/completeness boundary.

Ran the permitted focused test command:

```text
../.venv/Scripts/python.exe -B -m unittest discover -s tests -p test_target_naming.py
Ran 9 tests in 3.330s
OK
```

Ran additional read-only, in-memory Python probes covering:

1. A resource attachment forwarded through a module parameter.
2. A nested policy module whose default captures its enclosing instance’s value, with two independent selected instances.
3. A resource defined by a full specialization, together with a creation scope attachment.
4. A resource attachment incorrectly naming a created component.
5. Open generic creation metadata.

The first probe invocation used `main` instead of the analyzer’s required `mainBuild`; graph construction rejected that harness input with `E_ANALYZE_NO_TARGET`. The corrected invocation completed all five cases. No files were written, builds run, helpers used, or Git state mutated.

## Problem, requirement provenance, and scope

The requested outcome is to let authors attach ordinary bound module definitions through an optional `target_scope` creation suffix and `target_name` resource header, while retaining logical names, structure and identity and exposing the attachments through the resolved graph.

The original operator authority supplied with the canonical prompt explicitly authorizes grammar, both frontend routes, graph API/adapter, focused tests and examples/documentation. It also selects one final implementation gate without a separate design gate. The implementation document records the same boundary; it is corroborating documentation, rather than the source of expanded authority.

The concrete gap addressed is the absence of binding and explorer plumbing for these naming attachments. The remedy extends the existing grammar and delegates binding to existing module, argument, alias, constant and specialization services. Inspection and the successful focused tests demonstrate that the existing supported routes can deliver this slice. No dependency or infrastructure change is presented as necessary, and none appears in the diff.

A localized extension of existing binding and graph views is appropriate here. A separate naming evaluator or selector would add unnecessary machinery; the candidate does not introduce one. External packages, backend generators, legacy renaming and migration implementation remain untouched.

Physical composition, separators, backend capability checks, collisions, migration artifacts, hints and automatic table naming are explicitly deferred. Their absence does not block this frontend deliverable. The standalone route’s import and resource-semantics limitations remain visible through explicit failure or diagnostics.

No unsupported prerequisite or unauthorized component expansion was established.

## 2. Invariant analysis

**Public surface.** The cold-read documentation identifies clause placement, singularity, omission behavior, the illustrative library and `prefix` defaults. The graph contracts provide empty/None defaults for existing implementations. Documentation clearly separates frontend module binding from deferred backend interpretation. This change adds no CLI lifecycle requiring additional commands.

**One binding mechanism.** The promoted route calls ordinary `resolve_type` and dereferencing services; the standalone route calls `CreationBinder.resolve` and `bind`. Neither adds a duplicate evaluator or specialization selector.

**Creator versus selected resource environment.** The focused tests establish creator value forwarding and nested scope order. Additional probes confirmed that a resource attachment forwarded as a module parameter resolves to `Name<"X">`, and that a local policy default captures `"One"` and `"Two"` independently for two instances. No cross-instance binding contamination was observed.

**Specialization and aliases.** The focused alias/specialization/default test passes. An additional full-specialization probe exposed the specialized resource’s `Name<"Special">` attachment and its enclosing `Tag` scope through the graph.

**Definition-kind enforcement.** Tests reject unknown names, ordinary types, missing or malformed arguments, extra arguments and created components. The additional resource-component probe returned `E_TARGET_MODULE` and published no resource-name attachment. Arbitrary valid custom modules remain accepted; no frontend spelling-based backend policy was introduced.

**Logical identity and allocation.** Attachment records are stored separately from component identity. The allocation test confirms that metadata modules do not become created components. Structured resource paths and original case survive exposure.

**Ownership and sharing.** Adapter scope traversal follows prefixes of actual selected instance ownership. The focused nested-world test verifies outer-to-inner ordering and owner paths; the shared-provider test verifies identical resource identity across two worlds while retaining the provider’s own scope.

**Open generic handling.** The additional unselected generic probe was accepted without inventing concrete arguments. Concrete forwarded and specialized probes exposed evaluated values.

**Publication and compatibility boundaries.** Creation metadata is recorded after successful attachment binding. Resource metadata is assigned after attachment resolution succeeds. Graph construction rejects diagnostics or incomplete analysis. Standalone maps use the context’s existing mapping-freeze mechanism; the mutation test passes. Attachment origins are read-only mappings. API defaults preserve parser-free implementations that have no naming metadata.

## 3. Risks and next action

This verdict covers frontend binding and explorer exposure only. It does not certify physical naming, collisions, backend recognition, migration behavior or standalone execution of unsupported resource semantics.

The full regression suite was intentionally not run by this reviewer because the canonical prompt assigns it to the owner.

Next action: merge this independent GO with the other axis’s verdict and the owner’s required regression evidence for the same settled tuple.
