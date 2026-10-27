# T2 Modulith: complete application model inventory

The source is the public fictitious tea store's modular monolith,
[t2-project/modulith at 5a6e5e9][source], inspected 26 October 2026. Its Apache-2.0
license permits public review. This directory contains independently expressed schema facts and
synthetic declarations, with no application output, copied implementation or real payment data.
The microservices variant is a different application and is outside this source boundary.

[source]: https://github.com/t2-project/modulith/tree/5a6e5e955ed535191b59b21494165432fcb6ef06

Deliverables and change boundary: this directory's GARNS, inventory/mapping JSON, README and
AUDIT. Upstream, framework references, frontend, grammar, runtime and dependencies are read-only.
No dependency was installed, upstream application run, commit made or code pushed.

`inventory.json` enumerates both JPA entities, both Mongo documents, the OrderStatus enum,
all seven tea-store transport/value classes and all three operational JSON value classes:
15 shapes and 53 fields. Inherited framework persistence metadata is explicit. Every model,
field and constraint has a corresponding entry in `mapping.json`; compiler admission alone
is not evidence that a source fact was represented. `AUDIT.md` records evidence and limitations.

`persistence.garns` is the source-shaped schema. It retains the cart's embedded
`object<Text, Int32>`, rather than substituting a line-item collection. InventoryItem exposes
Reservation's reverse relationship through `identity item ... inverse reservations`;
`HasReservations` concretely exercises the inverse. Identities, optional Java/JPA references,
int32/int64 ranges, Float64 prices, bounded JPA strings, exact enum labels, millisecond dates
and Mongo `_class` metadata are explicit. The four resources are placed in the two source
backend families by `T2NativeStorage`. Scalar session keys and embedded product-map keys do not
create cross-store foreign keys. There is no source database uniqueness on reservation
(session,item), nor a source SQL quantity CHECK; neither is added to the canonical schema.

`create_cart`, `create_order` and `create_reservation` capture the source convenience-constructor
paths by invoking ClockProvider.now() through host-bound context inside each effect.
AddReservation likewise invokes its host clock for each creation/renewal. The non-pure provider
method is not a client argument or module timestamp value. They do not turn constructor defaults
into database
server defaults. UUID/AUTO/ObjectId allocation, JDBC/BSON physical codecs, JPA cascade ALL,
orphan removal and eager/lazy entity loading are individually recorded where the current
language cannot state the full source provider contract. ConstructorHost declares source overload/conversion boundaries with transient draft carriers for
pre-persist nullable identities. Constructor-specific empty/zero/null values and JVM snapshot
computations are implementation facts, not unsupported schema semantics or database defaults.
The inventory preserves those source facts without classifying them as language gaps. Deployment placement does not establish cross-store atomic publication.

`domain.garns` and `operations.garns` retain the original dependency-bundle and workflow
interpretation. Their normalized Lines, clock resource, stock guards, stable effect keys and
reconciliation are proposed authoring examples, separately identified from the source inventory.
They are not extra upstream collections or guarantees of the existing imperative implementation.
The source checkout creates an order, pays, commits reservations, then deletes the cart; payment
failure rejects the order and retains cart/reservations. It explicitly lacks a transaction
covering PostgreSQL, MongoDB and the external dummy payment provider.

The `Expiring<Subject, StoreTypes.Instant>` partial specialization reflects both collectors'
instant-before-cutoff comparison. `StoreExample.ReservationDeclarationClocks` actually selects
it for numeric reservation identities. `StoreExample.DeclarationFamilyClocks` actually selects
the full session/instant specialization. `StoreBundle.Expiration` retains its distinct module
instance identity family and selects the primary template. Neither specialization is described
as an upstream table or executable scheduler.

Persistence-facing source contracts are separate from model inventory: repository reads/writes,
entity mutations, projection, startup generation/restocking, checkout/payment, HTTP handoff and
both timeout collectors. The actual scheduling condition is `taskRate > 0`; positive TTL is not
required by the code. Cart content updates preserve creationDate; reservation increments renew it.
No sampled payload or service implementation has been copied to create these contracts.

Provider discovery is closed with evidence: Spring Boot 3.2.8 selects Spring Data BOM 2023.1.8;
Spring Data MongoDB 4.2.8 supplies inferred `cartItem`/`orderItem` names, `_id` conversion and
`_class`. Boot's default embedded Tomcat session configuration has persistence false and
explicitly disables StandardManager's persistence pathname. The UI only consumes HttpSession
ids; it does not store attributes. There is no Spring Session/Cache/Redis dependency or configured
cache provider. No session/cache table is invented. A separately supplied WAR container could
choose its own provider; it is not asserted to be configured by this pinned application.

Schema authority is JPA annotations plus Hibernate profile DDL: dev/prod use update, simple uses
create. No Flyway/Liquibase migration chain is shipped. Exact physical generator/sequence naming
remains provider-dependent, rather than an invented application migration model.

Validation uses the supported frontend and the existing cached Lark environment, with no install:

```sh
python -m garns check examples/public-applications/t2 --json
python -m garns check examples/public-applications/t2 --json --require-complete
python -m garns check examples/public-applications/t2/persistence.garns --json --require-complete
```

Ordinary check passes with exit 0 and zero diagnostics. Strict check exits 3 with passed=true,
complete=false and the same three open generic module-equality obligations (Carts Stock.S==S;
Orders Cart.S==S and Stock.S==S). No new source-schema or concrete-instance obligation is present.
The selection trace distinguishes the primary, partial and full Expiring bodies. These checks
admit declarations and their frontend contracts; they do not execute repositories or providers.
The canonical persistence.garns source program independently passes strict completion with zero
diagnostics and zero obligations. Its resources are selected by NativeStoreModels/T2SourceWorld.
