# Authored literal transport DRAFT — SAFETY-AXIS REVIEW

**Review object:** `dev-docs/Resolver-Application-LiteralTransport-DRAFT.md`, with `dev-docs/Resolver-Application-NumericLiteralTransport-FINDING.md`, at GARNS `96d92c68ced70a2b617ab158cef192633c0db994`. Proposed design, 2026-11-03; document-only review.
**Baseline:** Root `09c87c78a74a94994f02c1664e719656eb9423be`; GARNS `96d92c68ced70a2b617ab158cef192633c0db994`; Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Repository evidence was read through pinned `git show` objects.
**Date:** 2026-11-03
**Axis:** Safety: malformed values, category confusion, null identity, lazy accessor failure and mixed-version behavior. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings. This approves the literal design only, not executable implementation, component implementation or production migration.

---

## 0. Evidence base

Read the complete canonical prompt at `/tmp/garns-component-design-safety-literal.txt`. The review-loop skill had already been read in this reviewer’s context; this is a separate object with no inherited findings.

Read these repository objects at the pinned revisions:

- Root `AGENTS.md` and `AGENTS_GWZ.md`, and GARNS `AGENTS.md`.
- Complete literal DRAFT, lines 1–89.
- Complete numeric/null finding, lines 1–19.
- Complete `garns/resolved_graph/api.py` and `adapter.py`, read before the DRAFT. These establish the separate literal primitive and declaration constant APIs.
- `dev-docs/Resolver-Application-Phase3.md`, including authority, editable components, reference-only dependencies and remaining migration requirements.
- `dev-docs/Resolver-Application-WorldPublication-ReviewVerdict.md`.
- `native/resolver/src/resolved_graph/resolved_graph.taut.py`, including literal value references, nullable result types, declaration fields, scalar/list constants and graph versioning.
- Targeted source sections in:
  - `garns/grammar.lark`: NUMBER, null and unary-minus productions.
  - `garns/frontend/semantics.py`: runtime number and null cases.
  - `garns/frontend/templates.py`: null type construction and null compatibility.
  - `garns/frontend/collection_types.py`: null data shape, optional assignability and collection lowering limits.
  - `garns/values/evaluator.py`: digit-only numeric constants and unsupported expression handling.
  - `native/values/src/evaluate.rs`: exact integer admission and unsupported forms.
  - `native/resolver/src/templates/constants.rs`: retained scalar constants, intrinsic type identities and typed-list construction.
  - `native/resolver/src/declarations/kinds.rs`: complete closed kind vocabulary and parser.
  - `native/resolver/src/resolved_graph/import.rs`: kind admission and synthetic/authored origin checks.
  - `native/resolver/src/resolved_graph/json_profile.rs`, lines 220–245: exact envelope and version-1 checks.
  - `tools/generate_resolved_graph.py`, lines 17–34: existing sibling-Taut compiler route.

The reviewed commit changes only the DRAFT and finding documents. The scratch generator probe and local-wheel results are recorded evidence in those documents; I did not rerun them or inspect their mutable artifacts.

Root/GARNS/Taut HEAD values matched the required tuple at the start and end. No writes, Git mutations, builds, tests, working-tree source inspection, additional agents or current parallel-review reports were used.

## Problem, requirement provenance, and scope

The parent requirement is complete Rust-backed graph consumer parity while preserving the existing public contracts. The concrete literal problem follows from independently readable source:

- `_Literal.value` constructs `Decimal` directly from every NUMBER token and returns `None` for null.
- NUMBER permits decimal points and exponents; unary minus remains a separate node.
- The constant evaluators admit digit-only integer tokens and reject other numeric spellings.
- Existing graph scalar payloads have no decimal or present-null arm.
- Python runtime null has a distinct semantic reference and optional assignability; the pinned native kind vocabulary lacks a null kind.

Consequently, preserving syntax alone or forcing runtime literals through the integer constant evaluator does not supply consumer parity. Returning text, floats or integer constants would change observable behavior.

The proposed localized remedy is justified: separate runtime literal payloads, preserve existing constant categories, and represent the missing native null identity using the existing declaration-record shape. A genuine GARNS null intrinsic and targeted assignability support address a demonstrated native semantic gap within the phase-three language-service boundary. The design does not use that gap to authorize general decimal evaluation or new source typing.

The recorded scratch probe establishes ordinary enum/message/string shape feasibility through the supported generator route. Existing schema constructs and the generator entry independently support that assessment. No dependency or upstream change is proposed as a prerequisite.

This object authorizes only a design decision. Potential later changes are GARNS publication, import, bindings and the specific native null support needed for parity. Parser/grammar behavior, Taut, dependencies and unrelated language work remain reference-only. Component v2 implementation remains outside this review; the literal design explicitly requires one coordinated version transition.

The known Python extreme-exponent accessor limitation remains a recorded pre-existing limitation, not a reason to narrow source admission or broaden this task.

## 2. Invariant analysis

The following attacks did not establish findings:

- **Precision and quantum loss:** Separate coefficient and exponent strings preserve arbitrarily precise digits without binary floating conversion. Trailing coefficient zeros remain significant. All-zero coefficients retain their exponent, preserving zero quantum.
- **Accidental mathematical interning:** The stored key includes discriminator, sign, coefficient and exponent. Mathematical normalization is explicitly separate and cannot erase representational scale or merge authored expression occurrences.
- **Unary-minus folding:** The design explicitly retains the unary expression and its unsigned NUMBER child. A general signed payload does not authorize signed NUMBER syntax or expanded constant evaluation.
- **Malformed payloads:** Closed sign values, canonical ASCII coefficient/exponent forms, required selected arms and layered generated/GARNS validation reject the enumerated malformed encodings. Exact syntax-to-tuple conversion remains required.
- **Constant-category widening:** Runtime decimal/null payloads cannot enter declaration constants, binding constants or typed constant lists merely because storage is shared. Integer constant identity and wrappers remain distinct from runtime Decimal materialization.
- **Null versus absence:** A present null has a real discriminator, payload and value edge. Null requires a genuine null result type. Missing optional fields and no-value structural bodies cannot impersonate it.
- **Forged null declarations:** The admitted null descriptor has a precise synthetic shape: fixed kind/name/path, no authored origin, ownership, bindings, arguments or semantic payload. Its native identity must be intrinsic rather than an arbitrary declaration with a familiar name.
- **Optional assignability widening:** The proposal requires parity with existing null-type rules, rather than universal assignability based on the transport descriptor. The pinned Python optional rule supplies concrete reference behavior.
- **Extreme exponents:** Transport retains the exact tuple without expanding an exponent-sized string. Python accessor range failure remains lazy, with no rounded or differently typed replacement. This avoids turning a consumer limitation into a source-language restriction.
- **Mixed versions:** Existing readers explicitly require v1. The proposal rejects v2 arms under a v1 label and forbids field-presence guessing or version relabeling. V1 numeric expression access can reconstruct Decimal through its expression edge without changing a shared integer constant node or root constant API.
- **Conflicting v2 releases:** One coordinated field allocation and generated identity are explicitly required across component and literal work and across JSON/CBOR/Rust/Python.
- **False completeness:** Until implementation exists, unavailable literal publication retains explicit unsupported errors. Complete roots cannot conceal missing literals as generic structural nodes.

No CLI surface changes are proposed, so no help walkthrough or command lifecycle is implicated.

## 3. Risks and next action

Implementation still needs adversarial tests for category-confused references, mismatched literal/result types, exact tuple preservation and lazy accessor failures. Extreme-exponent tests should compare the old and new accessors directly, including Decimal context settings, rather than assuming tuple construction produces the same exception automatically.

The recorded generator probe establishes shape feasibility only. It does not prove generated validation, CBOR behavior, native null assignability or binding parity.

Proceed with the separately scoped GARNS implementation using the coordinated single-v2 schema, then review its executable cross-language evidence before accepting implementation or switching production consumers.
