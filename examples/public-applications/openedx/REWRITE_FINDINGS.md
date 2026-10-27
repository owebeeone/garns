# Rewrite follow-up

- The baseline mapping associates 2,220 field-provider entries with the wrong file or
  module. These entries have been reconciled to the unique declaration of their original
  profile ID. A further 1,134 entries refer to 196 original IDs absent from all baseline
  field-profile declarations. The inventory retains the source receiver, hooks and, for
  most of these, Native/Stored carriers; these entries now record provider-binding gaps.
  This is a confirmed accounting defect, and blocks a claim of verified field-provider
  completeness even if the current shared checker accepts the metadata.
- There were 236 profile declarations with no identifier reference in the baseline
  mapping or inventory and no GARNS uses beyond their declarations. Of the absent IDs,
  191 have recoverable Native/Stored pairs in the inventory; 107 of those pairs match a
  disconnected declaration by type. Matching types alone does not prove the right
  receiver/provider binding. These disconnected declarations were removed; their type
  matches are leads, not proof of receiver/provider equivalence.
- The default review verified the source constants for OAuth `NO_ALGORITHM` and
  django-user-tasks `PENDING`; their three uses are now literal defaults. Clock, UUID,
  generated client credentials, configured site lookup, settings-dependent expressions,
  and fresh collection factories are distinct categories that must retain dynamic or
  fresh-value semantics. Other named enum constants and validators still require review
  against their pinned source definitions. Existing hooks are retained in the meantime.
- The historical audit's frontend and reachability results predate this rewrite. They
  are not evidence of admission of the changed files. Runtime behavior remains a host
  obligation, not an executed test result.

The current strict frontend check passes for 106 files with zero diagnostics and zero
remaining dependent obligations. This validates frontend admission, not the provider
binding gaps or source/runtime behavior. No upstream code was executed.

The source-backed default cleanup replaces 452 per-field Django `timezone.now` methods
with 63 module-local clock contracts and 52 per-field UUID4 methods with 16 module-local
factories. Each call remains a default-time invocation, and the separate create/change
lifecycle assignments remain at their fields. The bare `now` aliases in submissions and
ORA2 were verified against their pinned Django imports. Two enterprise consent defaults
now inline `at_enrollment`. Calendar-date conversions, lookup and settings-dependent
values, credential generation, custom UUID helpers and expiration factories remain
separate obligations; their behavior was not equated to these shared contracts.
