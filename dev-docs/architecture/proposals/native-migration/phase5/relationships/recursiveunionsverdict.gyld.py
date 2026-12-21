"""Review ledger and supplementary controls for recursiveunions.gyld.py."""
from gyld import Component, model, use


class Verdict(Component):
    status = 'Accepted for owner consideration only at GARNS f034a6c65b40a387c704bdf3a921b57a11f4eea2 and GWZ b29d0459ab79a297992a4313b739324c48605c0b, from f1c3ebb and a75cecf. RecursiveUnions-ReviewConsistency.md GO and RecursiveUnions-ReviewSafety.md GO in one blind round. No blockers or remediation rounds. No product, phase or language approval.'
    agreement = 'Both reviewers independently confirmed that removing descent edges exposes unguarded cycles even inside or beside collections. Both call for owner disposition before tightening unguarded union acceptance. Optional-only recursion is unresolved.'
    priority = 'Of the 97 lexical sites identified in Evidence.impact, 73 are type and 24 value declarations. All use list descent, 95 also use object values. Prioritize those and null typing under Python parity. Declaration counts do not establish graph completeness.'


class Controls(Component):
    safety = 'Safety P3-1 addressed in this supplement. Repeat the Evidence.baseline wrapper with type J[type T] = J[Text] alone, then with record R {x:J[Text]}, then record R {x:J[Integer]}. Python 554569b Resolver.run and frontend.analysis.analyze report no diagnostics for each. Native check and selected analyze both give E_ALIAS_CYCLE at 1:30 for each, including the unused case. This is a parity difference. The selected failure alone cannot establish which downstream uses were evaluated.'
    disposition = 'At Text the next step is the same concrete instance. Recommend retaining the error as an explicit correction subject to owner ruling. Do not describe this as proven Python behavior or conflate it with endlessly changing arguments. Keep the example as a promotion control.'
    additional = 'For type J = list[J] | Missing and reversed arms Python reports E_NAME both ways. Native library reports E_ALIAS_CYCLE and E_NAME respectively. Validate independent names regardless of traversal order. For type A = list[B] type B = B both engines reject the inner loop. The outer list cannot justify B referring directly to itself.'


@model
class RecursiveUnionsVerdict(Component):
    verdict = use(Verdict)
    controls = use(Controls)
