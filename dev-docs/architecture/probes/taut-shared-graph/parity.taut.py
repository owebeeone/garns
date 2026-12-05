"""Additional synthetic field kinds, separate from graph navigation."""
from taut.ir.dsl import BOOL, INT, STR, Case, Enum, F, List, Map, Msg, OneOf, Ref, schema

Choice = Enum("Choice", empty=0, text=1, count=2)
SCHEMA = schema(
    Choice=Choice,
    Child=Msg(label=F(1, STR), next_id=2),
    Packet=Msg(
        child=F(1, Ref.Child),
        maybe=F(2, STR, optional=True),
        values=F(3, List(INT)),
        labels=F(4, Map(STR, INT)),
        choice=F(5, OneOf(Choice)),
        text=F(6, STR, Case(choice=Choice.case.text)),
        count=F(7, INT, Case(choice=Choice.case.count)),
        boolean=F(8, BOOL),
        next_id=9,
    ),
)
