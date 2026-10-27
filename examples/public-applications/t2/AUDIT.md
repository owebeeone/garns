# T2 source audit

Scope authorization: comprehensive pinned public application schema and recoverable persistence
boundaries; edits restricted to this example directory. Dependencies supply reference evidence.
No frontend, grammar, runtime, application, dependency installation or workspace registration edit.

## Discovery and field coverage

Production entrypoints inspected: all Java under
`src/main/java/de/unistuttgart/t2/modulith`, all four application YAML profiles, pom.xml,
JPA/Mongo repositories, UI session access, services, collectors and entity mutations. Static
assets, exception serialVersionUID constants, component dependency fields and process controller
state are not persisted models. Operational JSON value records are retained separately as values.
No private artifacts, old history, recorded payloads or upstream data were used.

The two Entity declarations and two MongoRepository element types yield precisely four persisted
application models. Their 20 fields include the two implicit `_class` hints. Seven tea-store
values contribute 20 fields; three operational JSON values contribute 13. The enum contributes
its two labels. Total: 15 shapes, 53 fields, 42 separately identified constraints. Inventory and
mapping model IDs, field names and constraint IDs have exact bijections. No field is sampled.

Source inheritance is explicit: no application model inherits a persistent superclass field.
Mongo's `_id` is the physical representation of each declared @Id field, not an additional logical
id. Reservations own nullable item_id; InventoryItem.reservations is its inverse, with no implicit
association table. No source SQL unique(session,item), quantity check, automatic Mongo TTL index,
account model, cart-line collection or durable scheduling table is claimed.

`mapping.json` distinguishes carrier/nullability coverage from construction/default facets.
Nine constraint entries remain exact provider/generation/codec gaps; these do not remove the
owning fields. Construction facets reference ConstructorHost overload contracts, not language
gaps: noarg/convenience assignments, defensive copy and JVM snapshots are source implementation
facts. Draft carriers retain null pre-persist identities without calling them SQL/Mongo defaults.
Supported int32/int64 bounds, JPA String length255, identity,
backend authority, inverse navigation and concrete creation paths are authored in GARNS.

Clock authority and lifetime are host-bound: create_cart/create_order/create_reservation invoke
ClockProvider.now() through required context inside each effect. AddReservation does likewise for
creation/renewal. now is a non-pure signature method, not a public timestamp argument or stored
module timestamp. The source Java Date.from(Instant.now()) server construction/renewal locus is
preserved; the host must bind the context, while callers supply only source business parameters.

## Dependency and authority closure

The inventory pins public Spring Boot 3.2.8 and Spring Data MongoDB 4.2.8 source revisions and
hashes inspected files. Jakarta Persistence3.1.0 public source resolves Column nullable/length,
GeneratedValue AUTO and relationship/join defaults. Boot's dependency build names Spring Data BOM2023.1.8 and Hibernate
6.4.9.Final. Spring Data's default mapper writes `_class`; entity metadata derives collection
names; @Id maps to `_id` and supports String/ObjectId conversion. Those native codecs are not
claimed to exist in GARNS. AUTO sequence naming remains provider-selected, not an invented table.

Boot Session.persistent defaults false; embedded Tomcat configureSession installs a listener
which sets StandardManager.pathname to null. HttpSession.getId is the sole session data consumed
by UI code; no session attributes or durable session/cache dependency is configured. An external
WAR container could supply different infrastructure, but no such configuration is shipped here.

JPA annotations and profile DDL are schema authority: dev/prod update and simple create. Mongo
repositories and default mapping metadata govern document layout. Store placement in GARNS
represents these two backend families; mixed-store transaction safety is a runtime gap.

## Source limitations and follow-up boundaries

Confirmed limitation: OrderService.confirmOrder explicitly omits a cross-store transaction. A
payment failure rejects the inserted order and preserves cart/reservations. Stock or cart failures
after payment can leave partial effects. Impact: the original workflow's stable effect keys and
reconciliation are stronger proposed behavior, not observed upstream guarantees. A separately
scoped runtime/provider study would be required; this does not block source schema authoring.

Confirmed documentation mismatch: both collectors schedule for taskRate>0, even with TTL=0.
Evidence: CartTimeoutCollector.scheduleTask and ReservationTimeoutCollector.schedulePeriodically.
Impact: zero TTL with a positive rate can immediately expire records according to their strict
before-now comparison. Suggested follow-up: synthetic collector tests and config documentation
review upstream. No upstream implementation is authorized by this finding.

Confirmed semantic distinction: CartService.saveCart updates content without renewing creationDate;
Reservation.updateUnits does renew creationDate. Impact: one shared renewal rule would misstate
cart lifetime. The source-shaped model/contracts retain the distinction; the retained Expiring
examples demonstrate type-family selection, not a provider implementation.

## Verification

Canonical source-program strict invocation:
`python -m garns check examples/public-applications/t2/persistence.garns --json --require-complete`.
It exits0, passed=true, complete=true, with zero diagnostics and dependent obligations.
NativeStoreModels.Data's four resources all resolve to T2SourceWorld. Whole-application admission
below additionally includes the retained original generic interpretation and specialization demos.

Supported ordinary check: exit0, passed=true, zero diagnostics. Strict check: exit3,
passed=true, complete=false, three open generic module-equality obligations inherited from Carts
and Orders. Source-shaped resources and concrete instances add no unresolved obligation.

Selection trace: StoreBundle.Expiration selects the primary Expiring body; the declaration-family
session/instant instance selects the full body; the numeric-reservation/instant instance selects
the partial body. Both selected specialized bodies remain in source and actually appear in the
frontend trace. All GARNS lines satisfy 100 columns.

Checks use the existing cached Lark1.3.1 site-packages path. No application or framework runtime
was executed, and compiler admission is not integration, codec or provider validation.
