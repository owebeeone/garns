# Source observations outside implementation scope

These observations do not authorize changes to upstream sources, dependencies or the GARNS
frontend. None blocks admission of this corpus. Source anchors refer to the pinned repositories
in `inventory.json`; no upstream application or database was executed.

- The export-settings request schema declares `lang` as Boolean in
  `kpi/schema_extensions/v2/export_settings/extensions.py`, while its response schema uses a string
  and `kpi/models/import_export_task.py` reads the task language from task data. This is a confirmed
  declaration inconsistency, not proof of a runtime failure. Review the API documentation against
  worker language handling upstream; both source facts remain visible in the inventory.
- The current report SQL builder joins subscription-item `price_id` to `price.djstripe_id` in
  `kobo/apps/user_reports/utils/migrations.py`. KPI configures `DJSTRIPE_FOREIGN_KEY_TO_FIELD = id`,
  and djstripe's `StripeForeignKey` chooses that string key. The SQL join may therefore compare a
  string FK against a numeric key. This is a source-level compatibility concern requiring actual
  migration/database verification, not a demonstrated execution failure. Review the optional
  Stripe report-view join against the configured schema; no upstream SQL was changed.
- `EmailContent.email_name` and `section_name` declare `default=None` without nullable storage in
  `kobo/apps/accounts/models.py`. This distinguishes unsaved initialization from stored admission;
  it does not establish that invalid rows are saved. The exact default/storage conflict remains
  explicit in the mapping. An upstream review could remove the initializer ambiguity.
- djstripe `UpcomingInvoice` has migration-backed storage declarations but overrides saving and
  reports no ordinary ID. The inventory retains the table authority and marks its write behavior;
  it does not invent active upstream writes. Any runtime lowering must respect that restriction.
