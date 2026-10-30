# Variadic templates: exploratory review verdict

Later classification clarification: see [the amendment verdict](VariadicsElaboration-ClassificationVerdict.md).
The review and next-action discussion below records the earlier exploratory snapshot.

Status: **exploratory direction accepted** at member
`99ed3abde9ad54c8d87ecdb713153d933bad4677` / workspace
`e2e490e64e1ebcf04da93e5d5422225a16f99608` after
[Consistency](VariadicsElaboration-ReviewConsistency.md) and
[Safety](VariadicsElaboration-ReviewSafety.md) independently returned GO for
this document. This is not an implementation-ready specification, syntax freeze
or implementation authorization. Open policy decisions remain open.

The two drafts were reviewed together under VariadicsElaboration-ReviewBrief.md,
with separate document verdicts. Variadics remain separately useful; they are
required for the proposed pack-driven variable-length elaboration interface,
not for every fixed schema or for existing database lowering.

Both reviewers independently reproduced the existing composition probe. No
proposed feature was tested or certified. Review reports are preserved verbatim.
No blocking findings were returned and no remediation rounds were used.

## Post-review input and next action

The operator supplied additional informal comments after the reviewed revision:
argument-kind classification, family versus empty application, pack-pattern arity,
defaults, forwarding failure boundaries, intent admission, terminology and grammar
cases. These are valuable specification-readiness gaps beyond the narrow GO.
The subsequent proposed resolution-time classification and typed-consumption
clarifications were not part of the reviewed bytes. They must not be presented
as independently accepted by these reports.

Next: incorporate the agreed clarifications, settle the remaining policy choices,
and assess the resulting specification before an implementation plan. Preserve
this exploratory decision as history rather than treating it as closure of the
later comments.
