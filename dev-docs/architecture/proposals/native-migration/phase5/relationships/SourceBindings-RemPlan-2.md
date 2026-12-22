# SourceBindings remediation 2

GARNS 8047329, GWZ c668f1f. Both axes NO-GO. Final bounded remediation. One importer and regression patch. Keep the checked link representation and engine unchanged.

* Code P2-4. Constrain the intermediate creation path by the provider marker. Require checked_intermediate_share_constrains_an_inventoried_creation to accept both visibility orders and reject an intermediate redirect and either resource swap.
* Code P2-5 and State P2-2. Compare effective declaration IDs across inherited aliases, preserving rejection of different targets. Require inherited_aliases_agree_by_effective_target with Ref, L, via and w, opposing visibility and wrong-target redirects.
* State P2-1. Index synthetic shares outside direct declarations. Require shared_provider_labels_are_not_direct_declarations to cover both member shapes, both read orders and swapped resources.

Rerun focused tests, the full locked engine and resolver tests, installed and unit gates and paired application comparison. Require original reviewers from round two to replay each counterexample. No language change or phase waiver.
