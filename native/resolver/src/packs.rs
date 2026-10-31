//! Packs as interned slices of shared element arrays (plan R1, variadic D6).
//!
//! Peeling `Count[H, Rest...]` binds `Rest` to the tail of the actual pack. Copying the
//! tail at every level would make a chain over n elements cost O(n^2). Instead a pack is
//! a slice (base array, start, end) and a tail is a new slice of the same base: O(1).
//!
//! Identity stays structural: two packs with equal elements are the same pack, whatever
//! array they were cut from. Each slice's content hashes are computed in O(1) from the
//! base's prefix hashes. A full element comparison happens only when a slice with the
//! same length and hashes is already known, which (barring a hash collision) means the
//! same pack is being produced again.
//!
//! Two polynomial hashes with fixed bases (plan R5) key the content: one modulo 2^64 and
//! one modulo the prime 2^61 - 1. Collisions of the first can be built on purpose: for
//! every odd base, the Thue-Morse word of length 1,024 over two terms and its complement
//! hash equally, and so do all 2^m packs made of m such blocks. Keyed on that hash alone,
//! interning them compared each pack with every earlier one, a quadratic cost the depth
//! limit does not bound (Gate 0 review, Safety P3-6). The second hash tells them apart,
//! so distinct packs are not compared (plan R1).

use crate::intern::{map, Map};

const BASE: u64 = 0x9E37_79B9_7F4A_7C15; // odd multiplier for the polynomial hash modulo 2^64
/// Modulus of the second polynomial hash, the Mersenne prime 2^61 - 1.
const PRIME: u64 = (1 << 61) - 1;
/// Base of the second hash: a fixed primitive root modulo `PRIME`. Its order, `PRIME - 1`,
/// is twice an odd number, so `PRIME_BASE^(2^n)` is never 1 and a Thue-Morse word and its
/// complement never hash equally here.
const PRIME_BASE: u64 = 0x1851_F42D_4C95_7F2F;

/// `a * b` modulo `PRIME`, for `a, b < PRIME`.
fn mul_mod(a: u64, b: u64) -> u64 {
    let product = u128::from(a) * u128::from(b);
    let folded = ((product as u64) & PRIME) + ((product >> 61) as u64);
    let folded = (folded & PRIME) + (folded >> 61);
    if folded >= PRIME {
        folded - PRIME
    } else {
        folded
    }
}

/// `a + b` modulo `PRIME`, for `a, b < PRIME`.
fn add_mod(a: u64, b: u64) -> u64 {
    let sum = a + b;
    if sum >= PRIME { sum - PRIME } else { sum }
}

/// `a - b` modulo `PRIME`, for `a, b < PRIME`.
fn sub_mod(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + PRIME - b }
}

struct Array {
    elements: Vec<u32>,
    prefix: Vec<(u64, u64)>, // prefix[i] = both hashes of elements[..i]
}

#[derive(Clone, Copy)]
struct Slice {
    array: u32,
    start: u32,
    end: u32,
}

pub struct Packs {
    arrays: Vec<Array>,
    slices: Vec<Slice>,
    by_position: Map<(u32, u32, u32), u32>,
    by_content: Map<(u32, u64, u64), Vec<u32>>,
    powers: Vec<(u64, u64)>,
    /// Element comparisons performed while interning (a work counter).
    pub comparisons: u64,
}

impl Default for Packs {
    /// Same as `new`: the power table must start at `[(1, 1)]` for `power` to extend it.
    fn default() -> Self {
        Self::new()
    }
}

impl Packs {
    pub fn new() -> Self {
        Self {
            arrays: Vec::new(),
            slices: Vec::new(),
            by_position: map(),
            by_content: map(),
            powers: vec![(1, 1)],
            comparisons: 0,
        }
    }

    /// (BASE^n modulo 2^64, PRIME_BASE^n modulo PRIME).
    fn power(&mut self, n: usize) -> (u64, u64) {
        while self.powers.len() <= n {
            let (last, last_prime) = *self.powers.last().unwrap();
            let next = (last.wrapping_mul(BASE), mul_mod(last_prime, PRIME_BASE));
            self.powers.push(next);
        }
        self.powers[n]
    }

    /// Both content hashes of elements `start..end` of `array`.
    fn hash(&mut self, array: u32, start: u32, end: u32) -> (u64, u64) {
        let length = (end - start) as usize;
        let (power, power_prime) = self.power(length);
        let prefix = &self.arrays[array as usize].prefix;
        let (end_hash, end_prime) = prefix[end as usize];
        let (start_hash, start_prime) = prefix[start as usize];
        (
            end_hash.wrapping_sub(start_hash.wrapping_mul(power)),
            sub_mod(end_prime, mul_mod(start_prime, power_prime)),
        )
    }

    /// A pack with exactly these elements (term IDs).
    pub fn pack(&mut self, elements: Vec<u32>) -> u32 {
        let mut prefix = Vec::with_capacity(elements.len() + 1);
        prefix.push((0u64, 0u64));
        for &element in &elements {
            let (last, last_prime) = *prefix.last().unwrap();
            let value = u64::from(element) + 1;
            prefix.push((
                last.wrapping_mul(BASE).wrapping_add(value),
                add_mod(mul_mod(last_prime, PRIME_BASE), value),
            ));
        }
        let end = elements.len() as u32;
        let array = self.arrays.len() as u32;
        self.arrays.push(Array { elements, prefix });
        self.slice(array, 0, end)
    }

    /// The pack holding elements `start..end` of pack `pack`. O(1) unless an equal pack
    /// already exists from another array.
    pub fn sub(&mut self, pack: u32, start: u32, end: u32) -> u32 {
        let base = self.slices[pack as usize];
        self.slice(base.array, base.start + start, base.start + end)
    }

    fn slice(&mut self, array: u32, start: u32, end: u32) -> u32 {
        if let Some(&id) = self.by_position.get(&(array, start, end)) {
            return id;
        }
        let (hash, prime_hash) = self.hash(array, start, end);
        let key = (end - start, hash, prime_hash);
        if let Some(candidates) = self.by_content.get(&key) {
            for &candidate in candidates.clone().iter() {
                let other = self.slices[candidate as usize];
                self.comparisons += u64::from(end - start);
                let left = &self.arrays[array as usize].elements[start as usize..end as usize];
                let right = &self.arrays[other.array as usize].elements
                    [other.start as usize..other.end as usize];
                if left == right {
                    self.by_position.insert((array, start, end), candidate);
                    return candidate;
                }
            }
        }
        let id = self.slices.len() as u32;
        self.slices.push(Slice { array, start, end });
        self.by_position.insert((array, start, end), id);
        self.by_content.entry(key).or_default().push(id);
        id
    }

    pub fn len(&self, pack: u32) -> u32 {
        let slice = self.slices[pack as usize];
        slice.end - slice.start
    }

    pub fn elements(&self, pack: u32) -> &[u32] {
        let slice = self.slices[pack as usize];
        &self.arrays[slice.array as usize].elements[slice.start as usize..slice.end as usize]
    }

    pub fn count(&self) -> usize {
        self.slices.len()
    }

    /// (array, start, end) of a pack, for handing the shared structure to Python.
    pub fn layout(&self, pack: u32) -> (u32, u32, u32) {
        let slice = self.slices[pack as usize];
        (slice.array, slice.start, slice.end)
    }

    pub fn array(&self, array: u32) -> &[u32] {
        &self.arrays[array as usize].elements
    }

    pub fn array_count(&self) -> usize {
        self.arrays.len()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::Packs;

    #[test]
    fn equal_elements_are_the_same_pack_whatever_their_array() {
        let mut packs = Packs::new();
        let whole = packs.pack(vec![1, 2, 3, 4]);
        let tail = packs.sub(whole, 1, 4);
        let fresh = packs.pack(vec![2, 3, 4]);
        assert_eq!(tail, fresh);
        assert_ne!(whole, fresh);
        assert_eq!(packs.elements(tail), &[2, 3, 4]);
        let empty_a = packs.sub(whole, 4, 4);
        let empty_b = packs.pack(vec![]);
        assert_eq!(empty_a, empty_b);
    }

    #[test]
    fn peeling_a_long_pack_never_compares_elements() {
        let mut packs = Packs::new();
        let mut current = packs.pack((0..10_000).collect());
        for _ in 0..10_000 {
            let length = packs.len(current);
            current = packs.sub(current, 1, length);
        }
        assert_eq!(packs.len(current), 0);
        assert_eq!(packs.comparisons, 0);
    }

    #[test]
    fn a_default_constructed_table_packs_like_a_new_one() {
        let mut packs = Packs::default();
        let whole = packs.pack(vec![7, 8, 9]);
        let tail = packs.sub(whole, 1, 3);
        assert_eq!(packs.elements(tail), &[8, 9]);
    }

    /// The Thue-Morse word t_10 over term IDs 3 and 5 (3 where the index has an even
    /// number of one bits), or its complement.
    fn thue_morse(complement: bool) -> Vec<u32> {
        (0..1024u32)
            .map(|index| {
                if (index.count_ones() % 2 == 1) == complement {
                    3
                } else {
                    5
                }
            })
            .collect()
    }

    #[test]
    fn thue_morse_collisions_stay_linear() {
        // Gate 0 review, Safety P3-6: t_10 and its complement hash equally modulo 2^64,
        // so all 2^BLOCKS packs of BLOCKS such blocks between a fixed prefix and suffix
        // do too. Keyed on that hash alone, interning them compared each pack with every
        // earlier one, and finding them again compared each with up to all of them: on the
        // order of count^2 * length element comparisons.
        const BLOCKS: u32 = 6;
        let blocks = [thue_morse(false), thue_morse(true)];
        let variant = |mask: u32| -> Vec<u32> {
            let mut elements = vec![7, 11];
            for block in 0..BLOCKS {
                elements.extend_from_slice(&blocks[((mask >> block) & 1) as usize]);
            }
            elements.push(13);
            elements
        };
        let count = 1u32 << BLOCKS;
        let length = variant(0).len() as u32;
        let mut packs = Packs::new();

        // Distinct packs: interned without comparing an element.
        let ids: Vec<u32> = (0..count).map(|mask| packs.pack(variant(mask))).collect();
        let mut first_hashes = BTreeSet::new();
        let mut second_hashes = BTreeSet::new();
        for &id in &ids {
            let (array, start, end) = packs.layout(id);
            let (hash, prime_hash) = packs.hash(array, start, end);
            first_hashes.insert(hash);
            second_hashes.insert(prime_hash);
        }
        assert_eq!(first_hashes.len(), 1, "the packs collide modulo 2^64");
        assert_eq!(second_hashes.len(), count as usize);
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), count as usize);
        assert_eq!(packs.comparisons, 0);

        // The same packs cut from one shared array are found again with one full
        // comparison each: linear in the total length.
        let joined = packs.pack((0..count).flat_map(&variant).collect());
        for mask in 0..count {
            let start = mask * length;
            assert_eq!(packs.sub(joined, start, start + length), ids[mask as usize]);
        }
        assert_eq!(packs.comparisons, u64::from(count) * u64::from(length));
    }
}
