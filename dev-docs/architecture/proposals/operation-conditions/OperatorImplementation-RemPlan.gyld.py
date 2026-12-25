"""Focused import consistency repairs within the approved compiler boundary."""
from gyld import Component, model


@model
class Repair(Component):
    scope = """Snapshot dee2ed69ca4e5266a4f490e8fd31a63c8d08fc1b. See OperatorImplementation-ReviewCode.md and OperatorImplementation-ReviewState.md. Use existing graph type and parameter fields. No syntax or contract changes."""
    replay = """Code P2-1 and P2-2 require retaining an optional operand's declared type, replaying the null comparison only in the proven arm and following transparent type and value wrappers without crossing intent boundaries. Test both aliases, both logical guards and invalid unguarded expressions."""
    integrity = """Code P2-3 and State P2-1 require rejecting a missing fold for nominal calculations independently of the surviving operator inventory. State P2-2 requires anchoring the root of each operation projection to its declared parameter. Test simultaneous evidence erasure and coordinated redirection between distinct resources sharing one row shape. Preserve older graphs, same-unit guards and legitimate mixed arithmetic. Repeat focused, corpus, native and SRE gates."""
    compatibility = """Snapshot 88ddf8f3543967e0394b62420cbf791be4c2d550 closed the initial findings. Code P2-4 shows a missing operand anchor on an implicit same-unit guard with an unrelated operator. Retain parameter evidence for all participating nominal types including legacy guard operands and only publish the extra facts when a selected table exists. Exercise both operand orders and a table in an unselected module."""
