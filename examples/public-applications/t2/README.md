# T2 Modulith source model

This example describes the public fictitious tea store's modular monolith at
[t2-project/modulith 5a6e5e9](https://github.com/t2-project/modulith/tree/5a6e5e955ed535191b59b21494165432fcb6ef06).
The microservices variant is outside this source boundary. The deliverables are this directory's
schema, inventory, mapping and audit; the public upstream checkout, framework dependencies,
frontend and runtime are reference-only.

`persistence.garns` describes the two JPA entities and two Mongo documents, their source value
and operational JSON classes, and OrderStatus. The cart keeps its embedded product-to-quantity
map. Reservations own the nullable inventory relationship; its inverse is not a join table.
The reservation predicate tests for at least one matching owner. An unassigned reservation
does not match, and extra matches leave the result true.
Session keys and product-map keys do not create cross-store foreign keys. PostgreSQL owns
inventory and reservations; MongoDB owns carts and orders. `T2SourceWorld` composes the schema,
and the selected `NativeStoreModels` world supplies the four distinct resource identities.

ConstructorHost describes Java overloads and pre-persist drafts, without turning convenience
constructor assignments into database defaults. ClockProvider is host-bound and called at the
creation event. Native ID allocation, physical codecs, cascade/orphan behavior and entity loading
remain provider obligations; see the nine mapped constraint gaps. Inventory and mapping retain
all 15 shapes, 53 fields and 42 constraints, with pinned source evidence.

The source checkout creates an order, pays, commits reservations, and then deletes the cart.
Payment failure rejects the order and retains the cart and reservations. It has no transaction
covering PostgreSQL, MongoDB and the dummy payment provider. Cart content updates preserve
creationDate; reservation increments renew it. Both collectors schedule when taskRate > 0,
including when TTL is zero, and compare dates strictly before the cutoff. These behaviors are
source contract descriptions, not implemented workflow or scheduling guarantees in GARNS.
The proposed normalized lines, stock guards, stable effect keys and reconciliation formerly in
this directory were teaching inventions and have been removed from the application model.

The supported strict frontend check passes with zero diagnostics and obligations. Selected-world
accounting passes for all four resources and one canonical identity reference. These checks do
not execute the application, provider, codecs or constructors. See `AUDIT.md` for source evidence,
limits and the commands used.
