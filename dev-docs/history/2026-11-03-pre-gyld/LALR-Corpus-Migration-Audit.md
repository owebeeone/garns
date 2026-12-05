# LALR corpus source migration audit

Status: approved scoped write applied: 178 Garns schemas and their 178 coverage artifact hash entries. All other manifest fields and evidence files remain unchanged.

The proposed write changes only reviewed Garns application syntax plus whitespace reflow. It does not update source evidence, assessment assertions, schemas, backend metadata, or TacticalRMM evidence-script hashes.

## Verified scope

- 13 applications, 201 schema files; all original artifact SHA-256 values match coverage.json before conversion.
- 12,693 application-marker insertions; zero query-semicolon or queue-separator changes required.
- 753 whitespace-only line breaks in 94 files; all final lines are at most 100 characters (unformatted marker-only maximum was 106).
- Reflow occurs only in empty or whitespace-only gaps between complete positioned CST tokens. Commas/application openers are preferred. Strings, comments, documentation tokens, and operators are never split.
- All 201 staged schemas pass strict current LALR parsing and complete positioned CST serialization. Reflow preserves ordered token (type,text) streams and raw CST shape excluding spans.
- Exact inverse edits recover every original byte for all 201 files, including combined marker and formatting edits.
- 178 schema hashes need replacement; all other artifact values remain unchanged.

## Per-application plan

| Application | Files | Changed | Markers | Reflow gaps |
|---|---:|---:|---:|---:|
| kobo | 12 | 10 | 1699 | 10 |
| tacticalrmm | 6 | 4 | 319 | 14 |
| kuberiva-oms | 6 | 4 | 672 | 1 |
| cape | 5 | 3 | 145 | 2 |
| oms-adapter-jira | 6 | 4 | 50 | 0 |
| b2b-outreach | 14 | 13 | 228 | 1 |
| tenantmind | 2 | 1 | 22 | 0 |
| openedx | 107 | 102 | 5110 | 451 |
| osf | 26 | 24 | 2833 | 211 |
| veo312 | 2 | 1 | 30 | 0 |
| plane | 7 | 6 | 1174 | 56 |
| documenso | 6 | 5 | 395 | 5 |
| t2 | 2 | 1 | 16 | 2 |

## Reviewable manifest update

[LALR-Corpus-Migration-Plan.json](LALR-Corpus-Migration-Plan.json) lists each changed schema with exact old/new SHA-256 values. The only permitted coverage edits are existing applications[*].artifacts entries ending in .garns. All original values must still match before applying. No other manifest field changes are proposed.

## Evidence and controls

- Original grammar control: Git 0692ecfb5fa9e6145a54c1d1b7a392a226b70b31; equivalent query optional-tail factoring used only for the offline Earley forest walk.
- Recognition roles derive marker positions from forest tokens, excluding formal template headers and rejecting overlapping application/comparison interpretations.
- Current deterministic grammar uses shallow flat Boolean chains. Existing Kobo country-choice rules contain 249 OR terms: raw CST depth decreased from 509 to 16 without changing authored source or raising the 128-node nesting limit.
- Temporary evidence directory: `C:\Users\gianni\AppData\Local\Temp\garns-corpus-lalr-stage-6d6fc2f0`. It contains exact byte spans, scripts, marker-only and formatted sources, syntax outcomes, and per-file timings. Large evidence is retained there rather than copied into this document.
- `audit.json` SHA-256: `1db56c173d614c1f747d2067da0383147e0469d22bbaab53a4281db77ad61993`
- `format-audit.json` SHA-256: `58085d0dffd043f8dc1e63d1030256123b695af36016bd0dfb5abf1cfc77df24`
- `final-approved-syntax.json` SHA-256: `676b3035ea4e9ae187a4dcf8a4f716c2746a3e9979c94d5d192e368f0150d4ad`
- `stage_audit.py` SHA-256: `d70a91fc4ae44991d8e75029e257755de2fa01c58b01b1aa73665cc44f93a531`
- `format_plan.py` SHA-256: `05badfc60429601377d84d8ea87d1cbf43e606a33a1157458171d8ff8355343e`

This is syntax-admission and source-preservation evidence. It does not claim compiler check, selected-world analysis, public inventory accounting, or full corpus GO; those must run against the approved scoped write.

## Applied grammar and validation

- Grammar SHA-256: `7482b4c3d2dc7930a7403aa6c766415c684a7eda59eb27c88ad0ded029a739ac`.
- Final role classifier excludes anonymous `rule:` and requires a single annotation colon, preserving `optional::<T>` syntax.
- Repeated final-grammar full-tree validation passed all 201 files; formatting token streams and span-independent CST shapes match within that same grammar.
- Combined marker/reflow inverse-byte proof passed all 201 files immediately before writing.
- Actual `PublicApplicationCorpusTests.test_assessment_inventory_and_syntax_admission` passed (1 unittest, all 201 files across 13 applications) in 9.640 seconds. Compiler/analyze/accounting remain separate.
