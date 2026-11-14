//! Reduced exact rationals over the existing arbitrary-precision integer payload.
//! The payload type is inferred from Constant::Integer; no duplicate numeric engine.
use garns_values::Constant;
use std::cmp::Ordering;
use std::fmt;
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Rational {
    numerator: Constant,
    denominator: Constant,
}
fn integer(value: i32) -> Constant {
    Constant::integer(value)
}
fn binary(a: &Constant, b: &Constant, op: char) -> Constant {
    let (Constant::Integer(a), Constant::Integer(b)) = (a, b) else {
        unreachable!("integer payload invariant");
    };
    Constant::Integer(match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        '%' => a % b,
        _ => unreachable!(),
    })
}
fn negate(a: &Constant) -> Constant {
    let Constant::Integer(a) = a else {
        unreachable!();
    };
    Constant::Integer(-a)
}
impl Rational {
    fn new(mut numerator: Constant, mut denominator: Constant) -> Option<Self> {
        let zero = integer(0);
        if denominator == zero {
            return None;
        }
        if denominator < zero {
            numerator = negate(&numerator);
            denominator = negate(&denominator);
        }
        let mut a = if numerator < zero {
            negate(&numerator)
        } else {
            numerator.clone()
        };
        let mut b = denominator.clone();
        while b != zero {
            let rest = binary(&a, &b, '%');
            a = b;
            b = rest;
        }
        Some(Self {
            numerator: binary(&numerator, &a, '/'),
            denominator: binary(&denominator, &a, '/'),
        })
    }
    pub fn whole(value: i32) -> Self {
        Self {
            numerator: integer(value),
            denominator: integer(1),
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        let (mantissa, exponent) = text.split_once(['e', 'E']).map_or((text, 0), |(m, e)| {
            (m, e.parse::<i32>().ok().unwrap_or(i32::MAX))
        });
        if exponent == i32::MAX {
            return None;
        }
        let negative = mantissa.starts_with('-');
        let mantissa = mantissa.trim_start_matches(['-', '+']);
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = format!("{whole}{fraction}");
        let mut numerator = Constant::Integer(digits.parse().ok()?);
        if negative {
            numerator = negate(&numerator);
        }
        let scale = i64::try_from(fraction.len()).ok()? - i64::from(exponent);
        let mut power = integer(1);
        let mut exponent = scale.unsigned_abs();
        let mut base = integer(10);
        while exponent > 0 {
            if exponent % 2 == 1 {
                power = binary(&power, &base, '*');
            }
            exponent /= 2;
            if exponent > 0 {
                base = binary(&base, &base, '*');
            }
        }
        if scale < 0 {
            numerator = binary(&numerator, &power, '*');
            power = integer(1);
        }
        Self::new(numerator, power)
    }
    pub fn mul(&self, other: &Self) -> Self {
        Self::new(
            binary(&self.numerator, &other.numerator, '*'),
            binary(&self.denominator, &other.denominator, '*'),
        )
        .unwrap()
    }
    pub fn integral_multiple_of(&self, other: &Self) -> bool {
        let n = binary(&self.numerator, &other.denominator, '*');
        let d = binary(&self.denominator, &other.numerator, '*');
        d != integer(0) && binary(&n, &d, '%') == integer(0)
    }
    pub fn floor(&self) -> Self {
        let mut result = binary(&self.numerator, &self.denominator, '/');
        if self.numerator < integer(0)
            && binary(&self.numerator, &self.denominator, '%') != integer(0)
        {
            result = binary(&result, &integer(1), '-');
        }
        Self {
            numerator: result,
            denominator: integer(1),
        }
    }
    pub fn ceil(&self) -> Self {
        let negative = Self {
            numerator: negate(&self.numerator),
            denominator: self.denominator.clone(),
        }
        .floor();
        Self {
            numerator: negate(&negative.numerator),
            denominator: integer(1),
        }
    }
    pub fn plus_one(&self) -> Self {
        Self::new(
            binary(&self.numerator, &self.denominator, '+'),
            self.denominator.clone(),
        )
        .unwrap()
    }
    pub fn minus_one(&self) -> Self {
        Self::new(
            binary(&self.numerator, &self.denominator, '-'),
            self.denominator.clone(),
        )
        .unwrap()
    }
    pub fn is_integer(&self) -> bool {
        self.denominator == integer(1)
    }
}
impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        binary(&self.numerator, &other.denominator, '*').cmp(&binary(
            &other.numerator,
            &self.denominator,
            '*',
        ))
    }
}
impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Constant::Integer(n), Constant::Integer(d)) = (&self.numerator, &self.denominator)
        else {
            unreachable!();
        };
        if self.is_integer() {
            write!(f, "{n}")
        } else {
            write!(f, "{n}/{d}")
        }
    }
}
