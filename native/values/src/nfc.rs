//! Unicode Normalization Form C (UAX #15), as the reference applies to every string.
//!
//! The tables are generated from the reference's own `unicodedata`, so the two
//! implementations use the same Unicode version. Cost is linear in the string: lookups
//! are binary searches over fixed tables, and each run of combining marks is ordered
//! with a stable sort (O(k log k)), never by repeated insertion.

use std::borrow::Cow;
use std::sync::OnceLock;

use crate::nfc_tables::{COMBINING, DECOMPOSITIONS};

const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

/// The NFC form of `text`. Text below U+0300 is already NFC (the generator checks it).
pub fn nfc(text: &str) -> Cow<'_, str> {
    if text.chars().all(|c| (c as u32) < 0x300) {
        return Cow::Borrowed(text);
    }
    let mut marks = Vec::with_capacity(text.len());
    for c in text.chars() {
        decompose(c as u32, &mut marks);
    }
    order(&mut marks);
    Cow::Owned(compose(&marks))
}

/// Canonical combining class.
pub fn combining_class(c: u32) -> u8 {
    match COMBINING.binary_search_by(|&(first, last, _)| {
        if last < c {
            std::cmp::Ordering::Less
        } else if first > c {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(index) => COMBINING[index].2,
        Err(_) => 0,
    }
}

fn mapping(c: u32) -> Option<(u32, u32)> {
    DECOMPOSITIONS
        .binary_search_by_key(&c, |entry| entry.0)
        .ok()
        .map(|index| (DECOMPOSITIONS[index].1, DECOMPOSITIONS[index].2))
}

/// Full canonical decomposition of one code point, appended with its classes.
fn decompose(c: u32, out: &mut Vec<(u32, u8)>) {
    if (S_BASE..S_BASE + S_COUNT).contains(&c) {
        let index = c - S_BASE;
        out.push((L_BASE + index / N_COUNT, 0));
        out.push((V_BASE + (index % N_COUNT) / T_COUNT, 0));
        if index % T_COUNT != 0 {
            out.push((T_BASE + index % T_COUNT, 0));
        }
        return;
    }
    // Mappings nest a few levels at most; the explicit stack keeps source order.
    let mut pending = vec![c];
    while let Some(current) = pending.pop() {
        match mapping(current) {
            Some((first, second)) => {
                if second != 0 {
                    pending.push(second);
                }
                pending.push(first);
            }
            None => out.push((current, combining_class(current))),
        }
    }
}

/// Canonical ordering: a stable sort of each maximal run of nonzero classes.
fn order(marks: &mut [(u32, u8)]) {
    let mut start = 0;
    while start < marks.len() {
        if marks[start].1 == 0 {
            start += 1;
            continue;
        }
        let mut stop = start;
        while stop < marks.len() && marks[stop].1 != 0 {
            stop += 1;
        }
        marks[start..stop].sort_by_key(|&(_, class)| class);
        start = stop;
    }
}

fn compositions() -> &'static [(u32, u32, u32)] {
    static PAIRS: OnceLock<Vec<(u32, u32, u32)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        let mut pairs: Vec<_> = DECOMPOSITIONS
            .iter()
            .filter(|entry| entry.3)
            .map(|&(composite, first, second, _)| (first, second, composite))
            .collect();
        pairs.sort_unstable();
        pairs
    })
}

/// The primary composite of a starter and a following character, if any.
fn pair(first: u32, second: u32) -> Option<u32> {
    if (L_BASE..L_BASE + L_COUNT).contains(&first) && (V_BASE..V_BASE + V_COUNT).contains(&second) {
        return Some(S_BASE + ((first - L_BASE) * V_COUNT + (second - V_BASE)) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&first)
        && (first - S_BASE) % T_COUNT == 0
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&second)
    {
        return Some(first + (second - T_BASE));
    }
    let pairs = compositions();
    pairs
        .binary_search_by_key(&(first, second), |&(a, b, _)| (a, b))
        .ok()
        .map(|index| pairs[index].2)
}

/// Canonical composition of a decomposed, canonically ordered sequence.
fn compose(marks: &[(u32, u8)]) -> String {
    let mut out: Vec<u32> = Vec::with_capacity(marks.len());
    let mut starter: Option<usize> = None;
    // Class of the last character kept after the starter; None when adjacent.
    let mut last: Option<u8> = None;
    for &(c, class) in marks {
        if let Some(index) = starter {
            let blocked = matches!(last, Some(previous) if previous == 0 || previous >= class);
            if !blocked {
                if let Some(composite) = pair(out[index], c) {
                    out[index] = composite;
                    continue;
                }
            }
        }
        if class == 0 {
            starter = Some(out.len());
            last = None;
        } else {
            last = Some(class);
        }
        out.push(c);
    }
    out.into_iter().filter_map(char::from_u32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nfc_tables::{CHECK_HANGUL, CHECK_PAIRS, CHECK_REORDER, CHECK_SINGLE};

    struct Fnv(u64);

    impl Fnv {
        fn new() -> Self {
            Self(0xcbf29ce484222325)
        }

        fn add(&mut self, text: &str) {
            for &byte in text.as_bytes().iter().chain(std::iter::once(&0xFF)) {
                self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
    }

    fn string(code_points: &[u32]) -> String {
        code_points.iter().filter_map(|&c| char::from_u32(c)).collect()
    }

    #[test]
    fn every_scalar_value_matches_the_reference() {
        let mut hash = Fnv::new();
        for c in (0..0x11_0000u32).filter_map(char::from_u32) {
            hash.add(&nfc(c.encode_utf8(&mut [0; 4])));
        }
        assert_eq!(hash.0, CHECK_SINGLE);
    }

    #[test]
    fn decomposition_pairs_recompose_as_in_the_reference() {
        let mut hash = Fnv::new();
        for &(_, first, second, _) in DECOMPOSITIONS.iter() {
            let parts: &[u32] = if second == 0 { &[first] } else { &[first, second] };
            hash.add(&nfc(&string(parts)));
        }
        assert_eq!(hash.0, CHECK_PAIRS);
    }

    #[test]
    fn combining_marks_reorder_as_in_the_reference() {
        let marks: Vec<u32> = COMBINING.iter().map(|range| range.0).collect();
        let mut hash = Fnv::new();
        for (index, &first) in marks.iter().enumerate() {
            let second = marks[(index * 7 + 3) % marks.len()];
            for base in ['a', 'e', 'o', '\u{0391}', '\u{1100}', '\u{0b47}'] {
                hash.add(&nfc(&string(&[base as u32, first, second])));
                hash.add(&nfc(&string(&[base as u32, second, first])));
            }
        }
        assert_eq!(hash.0, CHECK_REORDER);
    }

    #[test]
    fn hangul_composes_algorithmically() {
        let mut hash = Fnv::new();
        for lead in 0..19 {
            for vowel in 0..21 {
                for trail in [0, 1, 27] {
                    let mut parts = vec![L_BASE + lead, V_BASE + vowel];
                    if trail != 0 {
                        parts.push(T_BASE + trail);
                    }
                    hash.add(&nfc(&string(&parts)));
                }
            }
        }
        assert_eq!(hash.0, CHECK_HANGUL);
    }

    #[test]
    fn known_forms() {
        assert_eq!(nfc("e\u{0301}"), "\u{00e9}");
        assert_eq!(nfc("\u{00e9}"), "\u{00e9}");
        assert_eq!(nfc("a\u{0323}\u{0302}"), "\u{1ead}");
        assert_eq!(nfc("a\u{0302}\u{0323}"), "\u{1ead}");
        assert_eq!(nfc("\u{212b}"), "\u{00c5}");
        assert!(matches!(nfc("plain ascii"), Cow::Borrowed(_)));
    }

    #[test]
    fn a_long_run_of_marks_is_sorted_not_inserted() {
        let text: String = "a".chars().chain((0..20_000).map(|i| if i % 2 == 0 { '\u{0301}' } else { '\u{0323}' })).collect();
        let result = nfc(&text);
        assert_eq!(result.chars().count(), 20_000);
    }
}
