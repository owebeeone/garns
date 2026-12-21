# Semantic frontend promotion

Date: 26 October 2026. Scope: promote the connected scope/name/template/inheritance frontend into the clean implementation member, connect it to the supported parser, preserve generic behavior and expose a supported check command. Native lowering, runtime, adapters and archived application models remain reference-only.

## Carried implementation

The promoted modules cover scopes/symbols/reference environments, imports/exports, identifiers and visibility, positional/defaulted template arguments, constraints/surfaces, selected-instance identity, full/partial specialization, inherited bases and overrides. Connected expression/type/collection/protocol analysis is retained because the resolver invokes it. Only pure frontend source and synthetic behavioral tests were carried across. No archived application schemas, reports, caches, baseline snapshots, generated files or Git history were imported.

The loader now invokes the clean parser. Current reports use [`garns.frontend.v2`](FRONTEND_REPORT_V2.md). The supported command is `python -m garns check`; explicit `parse` and previous bare-path syntax invocations remain available. `check --require-complete` refuses unresolved dependent obligations separately from semantic diagnostics. Empty input directories are input failures rather than vacuous success.

## Verification

The promoted generic suite exercises unknown names, closed scopes, imports/exports, aliases, duplicates, visibility, argument kinds/arity/defaults, dependent substitution, surface constraints, nominal and selected-instance identity, inheritance cycles/ambiguity, override/final contracts and specialization selection. Supporting static frontend cases run in the same suite.

New integration cases load an imported base through the supported CLI, instantiate two levels of template inheritance and inspect distinct inherited actual types. They also cover concrete missing names, missing imports, cache invalidation after source changes, empty directories, an open dependent template and the checked-in synthetic inheritance example.

The complete current suite passed 140 test methods on Python 3.12.12 with Lark 1.3.1, including the existing public-corpus syntax test and seven new validator integration methods. That syntax test does not establish semantic completeness of the separately authored public corpus. This document does not inherit archived application evidence. Test fixtures are invented and the implementation contains no private example references.

## Limits and findings

A generic definition with dependent obligations can pass while remaining incomplete. Callers requiring concrete validation must inspect `complete` or use `--require-complete`. This distinction is supported behavior, not proof of a full executable lowering IR.

The parser's older historical-dialect incompatibilities remain; no grammar expansion was attempted here. A complete report establishes the admitted frontend checks, not a proof of runtime semantics, authorization, vendor capabilities or execution. Such claims need separate implementations and evidence.

The parser subprocess has per-file byte/time bounds. Import closure, semantic recursion, total file count and aggregate frontend resource use do not yet have a comprehensive configurable work budget. This limits use as an untrusted hosted compilation service; it does not block local frontend development. A separately scoped bounded-admission design should precede that deployment claim. Local CST caches are trusted optimization state, not security attestations.
