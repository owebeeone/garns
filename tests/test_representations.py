"""Numeric representation admission from declarations, independent of application names."""
import unittest
import test_frontend as fixtures


class RepresentationTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def program(self, low=-1000, high=1000, unit='microsecond', epoch='unix',
                logical='D.Instant'):
        return (f'module D {{ public primitive Instant {{epoch unix; unit microsecond; precision exact; '
                f'minimum -1000; maximum 1000}} '
                f'public primitive Physical {{epoch {epoch}; unit {unit}; precision exact; '
                f'minimum {low}; maximum {high}}} '
                'public predicate Bounded(value:Instant)=value >= -100 and value <= 100 '
                'public intent Small:Instant requires Bounded } '
                f'representation_catalogue C {{backend storage {{'
                f'default representation for {logical}=D.Physical}}}}')

    def test_exact_carrier_and_proof_boundary(self):
        _, report = self.accepted(self.program())
        checks = report['representation_checks']
        self.assertEqual(len(checks), 1)
        self.assertTrue(checks[0]['admitted_numeric_domain'])
        self.assertFalse(checks[0]['codec_laws_proved'])

    def test_range_precision_and_epoch_rejected(self):
        self.rejected(self.program(low=-999), 'E_REPRESENTATION_RANGE')
        self.rejected(self.program(unit='millisecond'), 'E_REPRESENTATION_PRECISION')
        self.rejected(self.program(epoch='other'), 'E_REPRESENTATION_EPOCH')

    def test_bounded_intent_and_unknown_domain(self):
        self.accepted(self.program(low=-100, high=100, logical='D.Small'))
        self.rejected(self.program(low=-100, high=100), 'E_REPRESENTATION_RANGE')
        self.rejected(self.program(logical='Text'), 'E_UNPROVEN_DOMAIN')

    def test_validation_input_bounds_numeric_domain(self):
        source = self.program(low=-100, high=100, logical='D.Small').replace(
            'requires Bounded', 'requires $ >= -100 and $ <= 100')
        self.accepted(source)
        self.rejected(source.replace('minimum -100;', 'minimum -99;'),
                      'E_REPRESENTATION_RANGE')

    def test_fractional_predicate_boundary_is_rounded_on_logical_grid(self):
        source = self.program(low=1).replace('value >= -100 and value <= 100',
                                            'value > 0.5 and value <= 100')
        self.accepted(source.replace('for D.Instant=', 'for D.Small='))
        self.rejected(source.replace('minimum 1;', 'minimum 2;').replace(
            'for D.Instant=', 'for D.Small='), 'E_REPRESENTATION_RANGE')

    def test_specialized_support_backend_tag(self):
        base = ('module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public record Tag {backend_name:Text default "storage"}} module F<type T>; specialize module F::<D.Instant> {public type Logical=D.Instant public type Carrier=D.Instant public type Backend=D.Tag} create F::<D.Instant> as chosen ')
        self.accepted(base+'representation_catalogue C {backend storage {'
                      'default representation for D.Instant=chosen}}')
        self.rejected(base+'representation_catalogue C {backend wrong {'
                      'default representation for D.Instant=chosen}}',
                      'E_REPRESENTATION_BACKEND')

    def test_overlay_and_copy_field_resolution(self):
        base = self.program() + ('module M {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} create M as app world Root {public shared inherit app} create Root as W deployment P {world W store main=backend("storage", "test") authority main for app.R ')
        self.accepted(base+'on main {represent primitive D.Instant using D.Physical} '
                      'replica Copy of app.R on main {source main; fields id}}')
        self.rejected(base+'replica Copy of app.R on main {source main; fields missing}}',
                      'E_MEMBER')


if __name__ == '__main__':
    unittest.main()
