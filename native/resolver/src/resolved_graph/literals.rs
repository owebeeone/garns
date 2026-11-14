//! Exact authored runtime literals, deliberately separate from evaluated
//! template constants. Numeric parsing uses bounded string arithmetic only.

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RuntimeLiteral {
    Decimal {
        negative: bool,
        coefficient: String,
        exponent: String,
    },
    Null,
}

impl RuntimeLiteral {
    /// Parse one unsigned NUMBER token. Unary minus belongs to its own syntax
    /// node and is never folded into this authored child literal.
    pub fn parse_number(token: &str) -> Result<Self, String> {
        let exponent_at = token.bytes().position(|byte| matches!(byte, b'e' | b'E'));
        let (mantissa, explicit_exponent) = if let Some(at) = exponent_at {
            let exponent = &token[at + 1..];
            let (negative, magnitude) = if let Some(rest) = exponent.strip_prefix('-') {
                (true, rest)
            } else {
                (false, exponent.strip_prefix('+').unwrap_or(exponent))
            };
            if !ascii_digits(magnitude) {
                return Err("NUMBER exponent must contain ASCII digits".to_owned());
            }
            let magnitude = normalized_magnitude(magnitude);
            let exponent = if negative && magnitude != "0" {
                format!("-{magnitude}")
            } else {
                magnitude.to_owned()
            };
            (&token[..at], exponent)
        } else {
            (token, "0".to_owned())
        };
        let (integer, fraction) = if let Some((integer, fraction)) = mantissa.split_once('.') {
            if !ascii_digits(fraction) {
                return Err("NUMBER fraction must contain ASCII digits".to_owned());
            }
            (integer, fraction)
        } else {
            (mantissa, "")
        };
        if !canonical_magnitude(integer) {
            return Err("NUMBER integer must be unsigned canonical ASCII digits".to_owned());
        }
        let mut coefficient = String::with_capacity(integer.len() + fraction.len());
        coefficient.push_str(integer);
        coefficient.push_str(fraction);
        let coefficient = normalized_magnitude(&coefficient).to_owned();
        let exponent = subtract_magnitude(&explicit_exponent, &fraction.len().to_string());
        let literal = Self::Decimal {
            negative: false,
            coefficient,
            exponent,
        };
        literal.validate()?;
        Ok(literal)
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Self::Decimal {
            coefficient,
            exponent,
            ..
        } = self
        {
            if !canonical_magnitude(coefficient) {
                return Err("decimal coefficient must be canonical ASCII digits".to_owned());
            }
            if !canonical_exponent(exponent) {
                return Err("decimal exponent must be a canonical signed integer".to_owned());
            }
        }
        Ok(())
    }
}

fn ascii_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
fn canonical_magnitude(text: &str) -> bool {
    ascii_digits(text) && (text == "0" || !text.starts_with('0'))
}
fn canonical_exponent(text: &str) -> bool {
    if let Some(magnitude) = text.strip_prefix('-') {
        magnitude != "0" && canonical_magnitude(magnitude)
    } else {
        canonical_magnitude(text)
    }
}
fn normalized_magnitude(text: &str) -> &str {
    let nonzero = text.trim_start_matches('0');
    if nonzero.is_empty() { "0" } else { nonzero }
}

/// Subtract a nonnegative fraction length from an arbitrary canonical exponent.
fn subtract_magnitude(exponent: &str, fraction: &str) -> String {
    if fraction == "0" {
        return exponent.to_owned();
    }
    if let Some(magnitude) = exponent.strip_prefix('-') {
        return format!("-{}", add_unsigned(magnitude, fraction));
    }
    let order = exponent
        .len()
        .cmp(&fraction.len())
        .then_with(|| exponent.cmp(fraction));
    match order {
        std::cmp::Ordering::Equal => "0".to_owned(),
        std::cmp::Ordering::Greater => subtract_unsigned(exponent, fraction),
        std::cmp::Ordering::Less => format!("-{}", subtract_unsigned(fraction, exponent)),
    }
}
fn add_unsigned(left: &str, right: &str) -> String {
    let mut left = left.bytes().rev();
    let mut right = right.bytes().rev();
    let mut carry = 0u8;
    let mut output = Vec::new();
    loop {
        let a = left.next();
        let b = right.next();
        if a.is_none() && b.is_none() && carry == 0 {
            break;
        }
        let sum = a.map_or(0, |digit| digit - b'0') + b.map_or(0, |digit| digit - b'0') + carry;
        output.push(b'0' + sum % 10);
        carry = sum / 10;
    }
    output.reverse();
    String::from_utf8(output).expect("decimal arithmetic produces ASCII")
}
/// left is at least right, and both inputs are canonical unsigned integers.
fn subtract_unsigned(left: &str, right: &str) -> String {
    let mut right = right.bytes().rev();
    let mut borrow = 0i16;
    let mut output = Vec::with_capacity(left.len());
    for digit in left.bytes().rev() {
        let mut difference = i16::from(digit - b'0')
            - i16::from(right.next().map_or(0, |digit| digit - b'0'))
            - borrow;
        if difference < 0 {
            difference += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        output.push(b'0' + difference as u8);
    }
    while output.len() > 1 && output.last() == Some(&b'0') {
        output.pop();
    }
    output.reverse();
    String::from_utf8(output).expect("decimal arithmetic produces ASCII")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn decimal(coefficient: &str, exponent: &str) -> RuntimeLiteral {
        RuntimeLiteral::Decimal {
            negative: false,
            coefficient: coefficient.to_owned(),
            exponent: exponent.to_owned(),
        }
    }
    #[test]
    fn authored_tokens_preserve_quantum_without_float_or_context_arithmetic() {
        for (token, coefficient, exponent) in [
            ("1", "1", "0"),
            ("1.50", "150", "-2"),
            ("1.5", "15", "-1"),
            ("0.00", "0", "-2"),
            ("0.03", "3", "-2"),
            ("1.2300e4", "12300", "0"),
            ("1E+0002", "1", "2"),
            ("12.50e-0002", "1250", "-4"),
            ("1e-0", "1", "0"),
            ("1e-1000000", "1", "-1000000"),
        ] {
            assert_eq!(
                RuntimeLiteral::parse_number(token).unwrap(),
                decimal(coefficient, exponent)
            );
        }
        assert_ne!(
            RuntimeLiteral::parse_number("1").unwrap(),
            RuntimeLiteral::parse_number("1.0").unwrap()
        );
        assert_eq!(
            RuntimeLiteral::parse_number("1").unwrap(),
            RuntimeLiteral::parse_number("1e0").unwrap()
        );
    }
    #[test]
    fn coefficient_and_exponent_sizes_are_not_language_bounds() {
        let coefficient = "1234567890".repeat(1000);
        let token = format!("{coefficient}.00e9999999999999999999999999999999999999999");
        assert_eq!(
            RuntimeLiteral::parse_number(&token).unwrap(),
            decimal(
                &format!("{coefficient}00"),
                "9999999999999999999999999999999999999997"
            )
        );
        assert_eq!(
            RuntimeLiteral::parse_number("1.00e-9999999999999999999999999999999999999999").unwrap(),
            decimal("100", "-10000000000000000000000000000000000000001")
        );
    }
    #[test]
    fn token_and_transport_admission_are_distinct_and_strict() {
        for token in [
            "", "-1", "+1", "01", "1.", ".1", "1e", "1ee2", "1.2.3", "1e-", "1 e2", "NaN",
            "Infinity", "１", "1e１",
        ] {
            assert!(RuntimeLiteral::parse_number(token).is_err(), "{token}");
        }
        for (coefficient, exponent) in [
            ("", "0"),
            ("01", "0"),
            (" 1", "0"),
            ("１", "0"),
            ("1", "+1"),
            ("1", "-0"),
            ("1", "01"),
            ("1", ""),
            ("1", "NaN"),
        ] {
            assert!(decimal(coefficient, exponent).validate().is_err());
        }
        assert!(
            RuntimeLiteral::Decimal {
                negative: true,
                coefficient: "0".into(),
                exponent: "-2".into()
            }
            .validate()
            .is_ok()
        );
        assert!(RuntimeLiteral::Null.validate().is_ok());
    }
}
