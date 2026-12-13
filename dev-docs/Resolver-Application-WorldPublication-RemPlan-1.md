# World publication remediation 1

Authority remains the operator's phase-three native-consumer migration directive and the scope in Resolver-Application-Phase3.md. This is one merged correction to the reviewed additive application/publication checkpoint at GARNS 617a6ca8c89648754aaf50439af8d10de2e15d80. No Taut, grammar/parser behavior, dependency or production-consumer change is needed.

| Finding | Disposition | Correction and closure test |
| --- | --- | --- |
| Code P2-1 | Correct | Explicitly classify selected consumer body/header forms. Resolve supported consumer-owned world creations through the scheduler; reject unsupported members/configuration rather than skipping them. Test invalid records, aliases and unused creations in build and deployment bodies, positioned failure, and retained normal/owned-world success. |
| Code P2-2 | Correct | Build an import-time world inventory owner index. Supported resources and record-valued fields must reference a record in the same owning world's inventory and at the same component-relative path prefix. Reject an authored member shared across distinct world inventories in this owned-only slice. Test cross-world and cross-owned-module rows/field types, including equal-looking bindings/paths, retaining same-component nested/recursive links and scalar sharing. |
| State P2-1 | Correct | Compare a record's transported binding table with each owned field's table before publication. Reject missing, extra or substituted bindings. Test empty substitution and another created world's binding sequence in Rust and Python; retain matching owner/field contexts. |

The ownership index reconstructs only the already supported owned component closure from existing world inventories; it does not claim general shared/external row support or re-resolve imported semantics. Existing graph IDs remain opaque. The correction must not rely on matching binding values alone to identify an owning component. Field/record binding equality is an ownership consistency check, not a proof that arbitrary imported type choices match authored source semantics.

Focused gates: Rust application_graph, resolved_graph, library_entry and internal application::tests; rebuilt real-extension application, existing graph and library-entry tests; conditional-boundary scanner and whitespace check. Source/transport API shape is unchanged. Original reviewers must verify each original counterexample on the corrected settled tuple; no owner self-closure or phase-three completion claim.
