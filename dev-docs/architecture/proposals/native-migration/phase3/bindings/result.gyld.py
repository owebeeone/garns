"""Focused follow-up to ../verdict.gyld.py under ../../plan.gyld.py Library."""
from gyld import Component, model, use


class Correction(Component):
    authority = 'Owner instruction “Proceed with that fix” after discussion of required requester bindings and query identity. Limited to the shared protected-access P2, native checker, tests, review records and managed workspace metadata. No dependency, driver, public switch or Phase 4 work.'
    baseline = 'GARNS 04cbe3e611e2777a98314928a333e774b84692e8. See ../Phase3-ReviewCode-4.md P2-1 and ../Phase3-ReviewState-4.md P2-9. The checker selected A[Text] for B[Text] but evaluated ancestry with an empty environment. Both P and A[U].P could fail.'
    choice = 'Make the reference environment a required Member key field. Empty and partial environments already represent missing arguments. An optional parameter would allow accidental omission. Preserve the requester across receiver changes and use the selected frame of each intermediate base. Track visited owner and environment pairs and guard active owner cycles separately.'
    gate = 'Require Text and Integer targets in both creation orders, direct and qualified access, aliased and transitive bases, open and nested generic declarations, stable ordinary and strict results, external denial and a fixed receiver under distinct requester bindings on warm and cold reads. Recheck both review axes before acceptance.'


class Followup(Component):
    observation = 'An independent open alias case persists before and after this change. With module A[type T] {public type P=Integer} specialize module A[Text] {public type P=Text} alias Base[type V]=A[V] module B[type U] inherits Base[U] {public type X=P} create B[Text] as b the library reports E_BASE and E_NAME even with public P. The applied X resolves to Text.'
    impact = 'This limits whole-library checking for that open alias form. Investigate whether it should remain pending under the Library contract. It does not depend on access grants and does not block the focused correction. No general alias policy decision or change here.'


@model
class BindingResult(Component):
    correction = use(Correction)
    separate = use(Followup)
