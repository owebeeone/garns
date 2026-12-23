//! Exact closed intervals on a decimal lattice. Endpoints are integer tick
//! counts. A fractional comparison bound can narrow them, never widen them.
//! The proof uses signed 64-bit decimal exponents. A nonzero coefficient
//! requiring more than 65,536 appended decimal zeroes remains unproved,
//! avoiding unbounded allocation from a short exponent. This limit applies
//! only to this proof and does not restrict the language NUMBER syntax.
use num_bigint::BigInt;

#[derive(Debug)]
pub struct Grid {
    low: BigInt,
    high: BigInt,
    tick: u32,
}

// Return floor and ceiling without converting through binary floating point.
// The input is a signed NUMBER spelling. Do not allocate an exponent-sized
// buffer for tiny fractions or expand arbitrarily large positive exponents.
fn endpoints(text: &str) -> Option<(BigInt, BigInt)> {
    let negative = text.starts_with('-');
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (mantissa, exp) = unsigned.split_once(['E', 'e']).unwrap_or((unsigned, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = [whole, fraction].concat();
    if whole.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let shift = exp
        .parse::<i64>()
        .ok()?
        .saturating_sub(fraction.len() as i64);
    let (base, extra) = if shift < 0 {
        let split = digits
            .len()
            .saturating_sub(usize::try_from(shift.unsigned_abs()).unwrap_or(usize::MAX));
        let (integer, tail) = digits.split_at(split);
        let base = if integer.is_empty() {
            BigInt::from(0)
        } else {
            integer.parse().ok()?
        };
        (base, tail.bytes().any(|digit| digit != b'0'))
    } else {
        // Bound work independently of an untrusted exponent. Above this
        // allowance the caller must leave the domain unproved.
        let integer: BigInt = digits.parse().ok()?;
        if integer == BigInt::from(0) {
            return Some((integer.clone(), integer));
        }
        if shift > 65536 {
            return None;
        }
        (integer * BigInt::from(10).pow(shift as u32), false)
    };
    let ceil = &base + u8::from(extra);
    Some(if negative {
        (-ceil, -base)
    } else {
        (base, ceil)
    })
}

impl Grid {
    pub fn new(low: &str, high: &str, tick: u32) -> Option<Self> {
        let (low, l) = endpoints(low)?;
        let (high, h) = endpoints(high)?;
        (tick > 0 && low == l && high == h).then_some(Self { low, high, tick })
    }

    pub fn empty(&self) -> bool {
        self.low > self.high
    }

    pub fn intersect(&mut self, op: &str, value: &str) -> Option<()> {
        let (floor, ceil) = endpoints(value)?;
        let (lower, upper) = match op {
            ">" => (Some(floor + 1), None),
            ">=" => (Some(ceil), None),
            "<" => (None, Some(ceil - 1)),
            "<=" => (None, Some(floor)),
            "==" => (Some(ceil), Some(floor)),
            _ => return None,
        };
        if let Some(low) = lower
            && low > self.low
        {
            self.low = low;
        }
        if let Some(high) = upper
            && high < self.high
        {
            self.high = high;
        }
        Some(())
    }

    pub fn covers_range(&self, other: &Self) -> bool {
        &self.low * self.tick <= &other.low * other.tick
            && &self.high * self.tick >= &other.high * other.tick
    }

    pub fn aligned(&self, other: &Self) -> bool {
        (other.tick.is_multiple_of(self.tick) || other.low == other.high)
            && (&other.low * other.tick) % self.tick == BigInt::from(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_cuts_round_inward_without_binary_conversion() {
        let mut grid = Grid::new("-1e30", "1e30", 1).unwrap();
        grid.intersect(">", "-9007199254740993.00000001").unwrap();
        grid.intersect("<", "9007199254740993.00000001").unwrap();
        assert_eq!(grid.low, BigInt::from(-9007199254740993_i64));
        assert_eq!(grid.high, BigInt::from(9007199254740993_i64));
        grid.intersect("==", "0.5").unwrap();
        assert!(grid.empty());
    }

    #[test]
    fn exponent_work_is_bounded_and_proof_preserves_singletons() {
        assert!(Grid::new("0", "1e65537", 1).is_none());
        let mut grid = Grid::new("-1", "1", 1).unwrap();
        grid.intersect(">", "-1e-999999999").unwrap();
        grid.intersect("<", "1e-999999999").unwrap();
        assert!(!grid.empty());
        let coarser = Grid::new("-1", "1", 1000).unwrap();
        assert!(coarser.aligned(&grid));
        assert!(!coarser.aligned(&Grid::new("1", "1", 1).unwrap()));
    }
}
