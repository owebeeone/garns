//! Destination checks for literal stored defaults only. The checked CST owns
//! the exact spelling. Nothing here creates a template value or graph node.
use super::*;

struct Decimal<'a> {
    negative: bool,
    whole: &'a str,
    fraction: &'a str,
    exponent: &'a str,
}

impl<'a> Decimal<'a> {
    // NUMBER is already lexed. Keep the exponent symbolic even for extremely
    // large exact values. No decimal expansion or binary conversion is needed.
    fn from_token(token: &'a str, negative: bool) -> Self {
        let (mantissa, exponent) = token.split_once(['e', 'E']).unwrap_or((token, "0"));
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        Self {
            negative,
            whole,
            fraction,
            exponent,
        }
    }

    fn binary64(&self) -> Result<f64, &'static str> {
        let digits = [self.whole, self.fraction].concat();
        let significant = digits.trim_start_matches('0');
        if significant.is_empty() {
            return Ok(if self.negative { -0.0 } else { 0.0 });
        }
        // Removing trailing zeros before applying the decimal scale makes
        // 10, 10.0 and 100e-1 subject to the same integer exactness check.
        let coefficient = significant.trim_end_matches('0');
        let exponent = self
            .exponent
            .parse::<i128>()
            .map_err(|_| "Float64 exponent out of range")?;
        let shift = exponent
            .saturating_sub(self.fraction.len() as i128)
            .saturating_add((significant.len() - coefficient.len()) as i128);
        let power = shift.saturating_add(coefficient.len() as i128 - 1);
        if !(-324..=308).contains(&power) {
            return Err("nonzero literal outside Float64 range");
        }
        // Normalize before parsing so even large cancelling exponents do not
        // depend on the exponent range of the host decimal parser.
        let (lead, rest) = coefficient.split_at(1);
        let value = format!("{lead}.{rest}e{power}")
            .parse::<f64>()
            .map_err(|_| "invalid Float64 literal")?;
        if !value.is_finite() || value == 0.0 {
            return Err("nonzero literal outside Float64 range");
        }
        if shift >= 0 {
            // Fixed notation exposes the exact integer represented by the
            // float. Shortest round-trip formatting can hide rounded units.
            let integer = format!("{value:.0}");
            if integer.len() as i128 != power + 1 || integer.trim_end_matches('0') != coefficient {
                return Err("integer literal is not exactly representable as Float64");
            }
        }
        Ok(if self.negative { -value } else { value })
    }
}

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library::analysis) fn fits_float(
        token: &str,
        negative: bool,
    ) -> bool {
        Decimal::from_token(token, negative).binary64().is_ok()
    }

    pub(super) fn numeric_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        mut env: EnvironmentId,
        mut ty: TermId,
        fact: &Json,
    ) -> bool {
        let g = self.session.core.grammar();
        let mut atom = self.default_atom(site);
        let negative = g.is(atom, "negate");
        if negative {
            let Some(inner) = nodes(atom).next() else {
                return false;
            };
            atom = self.default_atom(inner);
        }
        if !g.is(atom, "number") {
            return false;
        }
        let Some(token) = first_text(atom) else {
            return false;
        };
        let mut seen = HashSet::new();
        while seen.insert((ty, env)) {
            // Only transparent declarations share their target's admission.
            // A constrained type owns its identity and validation.
            if let Term::Declared { transparent, target, .. } =
                *self.session.store.term(self.session.store.unalias(ty))
            {
                if !transparent {
                    return false;
                }
                ty = target;
                continue;
            }
            if let Some((family, args)) = self.builtin_application(ty) {
                if Some(family) != self.session.core.intrinsic("optional") {
                    return false;
                }
                let Some(inner) = self.session.store.element(args, 0) else {
                    return false;
                };
                ty = inner;
                continue;
            }
            if !self.selected && self.open_constructor(ty) {
                self.obligation(id, site, "field default", None, fact);
                return true;
            }
            let Some((owner, frame)) = self.row(ty, env) else {
                return false;
            };
            let core = &self.session.core;
            if Some(owner) == core.intrinsic("ExactNumber") {
                // Every NUMBER token is already an exact signed decimal with
                // a finite coefficient and scale. Keep it in the source CST.
                return true;
            }
            if Some(owner) == core.intrinsic("Float64") {
                if let Err(reason) = Decimal::from_token(token, negative).binary64() {
                    self.fail(id, site, "E_CONSTANT_INVALID_VALUE", reason);
                }
                return true;
            }
            let decl = core.symbol(owner);
            if !matches!(decl.kind(), Kind::Intent | Kind::Format) {
                return false;
            }
            let Some(base) = decl.declaration().and_then(|d| d.declared_type) else {
                return false;
            };
            let scope = decl.members().unwrap_or(decl.scope);
            let Some(carrier) = self.checked_term(id, base, scope, frame) else {
                return true;
            };
            ty = carrier;
            env = frame;
        }
        self.fail(id, site, "E_CONSTRAINT", "cyclic numeric default carrier");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn source_decimal_is_exact() {
        let d = Decimal::from_token("9007199254740993.10000000000000001e-250", true);
        assert!(d.negative);
        assert_eq!(
            (d.whole, d.fraction, d.exponent),
            ("9007199254740993", "10000000000000001", "-250")
        );
    }

    #[test]
    fn rounding_and_range() {
        let parse = |s: &str| Decimal::from_token(s, false).binary64();
        assert_eq!(parse("0.1").unwrap().to_bits(), 0x3fb999999999999a);
        assert_eq!(parse("125e-2"), Ok(1.25));
        assert_eq!(
            parse("1.00000000000000011102230246251565404236316680908203125"),
            Ok(1.0)
        );
        assert_eq!(parse("5e-324").unwrap().to_bits(), 1);
        assert_eq!(
            Decimal::from_token("0.000", true)
                .binary64()
                .unwrap()
                .to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(parse(&format!("{:.0}", f64::MAX)), Ok(f64::MAX));
        for s in [
            "1e309",
            "1e-324",
            "1e9999999999999999999999999999999999999999",
        ] {
            assert!(parse(s).is_err());
        }
    }

    #[test]
    fn exact_integer_after_scaling() {
        for s in [
            "9007199254740993",
            "9007199254740993.0",
            "9007199254740993e0",
            "90071992547409930e-1",
            "1e23",
        ] {
            assert!(Decimal::from_token(s, false).binary64().is_err(), "{s}");
        }
        for s in [
            "9007199254740991",
            "9007199254740992",
            "9007199254740994",
            "1e22",
            "10.0",
        ] {
            assert!(Decimal::from_token(s, false).binary64().is_ok(), "{s}");
        }
    }
}
