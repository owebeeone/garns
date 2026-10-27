# Parallel rewrite worker brief

Read the workspace AGENTS files and REWRITE_GUIDELINES.md. The owner approved a
Veo312 pilot followed by one GPT-6.1 Terra worker per remaining public app.
The pilot is reviewed: `veo312/persistence.garns`, README and mapping demonstrate
the target presentation and selected-world composition. Adapt its principles,
not its application-specific structure or constraints.

## Ownership

Edit only the assigned application directory. Update its local generators,
schemas, mapping and explanation as necessary. No shared grammar/frontend/tools,
global coverage.json, GYLD, root docs, dependency or Git operations. No subagents.
Public source checkouts are static reference material; no upstream execution or
installation. No private application files, data or old history.

Parent owns compiler fixes, the shared inventory reader, legacy rejection tests,
global fingerprints/conformance and integration. Send a minimal synthetic compiler
reproducer if blocked; preserve unsupported facts explicitly rather than dropping
them or restoring compatibility syntax. Never edit other workers' directories.

## Required result

- Actual application data, meaningful source behavior and cohesive domains are
  readable without consulting the inventory for every name. Preserve all current
  source-accounting facts and pinned revisions; keep backend/historical profiles
  distinct. Source-specific limitations remain honest.
- Remove synthetic/invented application models. Preserve useful language examples
  only in a later separately owned synthetic area, not in this app's accounting.
- Replace opaque hashes/numbered factories/imports with meaningful names and update
  all corresponding references/mappings. Keep stable audit IDs in metadata.
- Inline true literal defaults and supported predicates; retain minimal genuine
  clock/ID/codec/lookup contracts with meaningful names and correct evaluation
  scope. Do not generate fake one-field Boolean validators for relation-wide rules.
- Preserve validation locus, source null/missing/blank differences, open JSON,
  implicit associations, inherited fields, actual lifecycle conditions, nominal
  domains and distinct resource owners. Consolidate only equivalent definitions.
- Use accepted `create Definition<...> as name`, colon/function signatures,
  component formals and intentionally public parameters. Remove all old instance,
  assembly, method/returns, pure-host returns, shared-inherit using, and selector
  world forms. No deferred spelling/punctuation changes. Use templates and
  specialization for actual reusable structure/profiles; invent no source behavior
  merely to exercise a feature.
- Worlds are actual root composition bodies. Create/select the world explicitly;
  build/deployment reference that selection. The pilot preserves mapping paths by
  making `VeoSource` the selected world containing `Data`. Do not pass a definition
  where a foreign key needs an existing component. Do not create new identities
  merely to access types. Reflection accounting can inspect private schema members;
  it does not require exposing every internal declaration publicly.
- Preserve real query/operation semantics. Source contract descriptions may remain
  explicit unimplemented obligations if GARNS cannot faithfully express them; do
  not invent stronger atomicity, authorization, retries or database guarantees to
  produce executable-looking bodies. State that boundary plainly.

## Validation and handoff

Work from the `garns` member with bytecode disabled and the existing pinned Lark:

```sh
export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH=.:/Users/owebeeone/.cache/uv/archive-v0/mY6l38X45N5FrBKUv7meb
python3 -m garns check examples/public-applications/APP --json --require-complete --cache-dir /tmp/garns-rewrite-APP-cache
python3 tools/check_public_inventory.py examples/public-applications/APP --json --check-selections --cache-dir /tmp/garns-rewrite-APP-cache
```

Check CLI help if an option differs; use the supported route. The parent has
updated the shared inventory reader for selected worlds. Do not run global test
suites or update global coverage. Reuse the per-app parse cache. Some generic
definitions may have residual obligations; report them accurately and send the
case rather than weakening the test or asserting completeness. Run focused
checks again only after relevant edits, not for every formatting change.

Report files changed/removed, source facts retained, substitutions that improve
readability, exact check outcomes and remaining gaps. Update local fingerprints
only from current verified artifacts. Never claim source behavior was executed.
When ready, stop; do not begin another application.
