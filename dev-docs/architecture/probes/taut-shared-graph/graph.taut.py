"""Synthetic payload-only graph. References are IDs, not nested copies."""
from taut.ir.dsl import BOOL, INT, STR, F, List, Msg, Ref, schema

SCHEMA = schema(
    Node=Msg(
        id=F(1, STR),
        kind=F(2, STR),
        name=F(3, STR),
        target=F(4, STR, optional=True),
        boolean=F(5, BOOL, optional=True),
        integer=F(6, STR, optional=True),
        children=F(7, List(STR)),
        next_id=8,
    ),
    Graph=Msg(
        version=F(1, INT),
        roots=F(2, List(STR)),
        nodes=F(3, List(Ref.Node)),
        next_id=4,
    ),
)
