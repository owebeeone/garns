"""Evidence for the single example correction to operators.gyld.py."""
from gyld import Component, model


@model
class ExampleCorrection(Component):
    prior = """Isolated review snapshot 641637114ed822b6543d5f5c57d5805836d3c5d2, SHA256 27481ebbf19780a6fd0ddcc34ec763d3cfe0459f365eef3c75b51ba07041467b. To reconstruct from revision two, replace the text between 'at equality. ' and ' No implicit' in Cases.time with 'Reject a reversed call, two instants, mixed milliseconds or a plain integer variable.'"""
    disposition = """Consistency P2-1 and Safety P2-1 independently identify the same contradiction at T1. Preserve Contract.selection and Gates.tests unchanged. Correct only the contradictory example. Retrace a guard with two instants (pass), a checked write with two instants and no matching acknowledgement (reject after binding), and instant plus duration with its ordered signature (accept). Current check and analysis on synthetic Instant inputs both accept the same-unit guard and direct field initializer. A computed initializer currently hits E_NAME first, which does not prove an overload rejection. Both mixed orders currently fail in guards."""
