//! Packs as interned slices of shared element arrays (plan R1, variadic D6).
//!
//! Peeling `Count[H, Rest...]` binds `Rest` to the tail of the actual pack. Copying the
//! tail at every level would make a chain over n elements cost O(n^2). Instead a pack is
//! a slice (base array, start, end) and a tail is a new slice of the same base: O(1).
//!
//! Identity stays structural: two packs with equal elements are the same pack, whatever
//! array they were cut from. Each slice's content hash is computed in O(1) from the
//! base's prefix hashes. A full element comparison happens only when a slice with the
//! same length and hash is already known, which (barring a hash collision) means the
//! same pack is being produced again.

use crate::intern::{map, Map};

const BASE: u64 = 0x9E37_79B9_7F4A_7C15; // odd multiplier for the polynomial hash

struct Array {
    elements: Vec<u32>,
    prefix: Vec<u64>, // prefix[i] = hash of elements[..i]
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
    by_content: Map<(u32, u64), Vec<u32>>,
    powers: Vec<u64>,
    /// Element comparisons performed while interning (a work counter).
    pub comparisons: u64,
}

impl Default for Packs {
    /// Same as `new`: the power table must start at `[1]` for `power` to extend it.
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
            powers: vec![1],
            comparisons: 0,
        }
    }

    fn power(&mut self, n: usize) -> u64 {
        while self.powers.len() <= n {
            let last = *self.powers.last().unwrap();
            self.powers.push(last.wrapping_mul(BASE));
        }
        self.powers[n]
    }

    fn hash(&mut self, array: u32, start: u32, end: u32) -> u64 {
        let length = (end - start) as usize;
        let power = self.power(length);
        let prefix = &self.arrays[array as usize].prefix;
        prefix[end as usize].wrapping_sub(prefix[start as usize].wrapping_mul(power))
    }

    /// A pack with exactly these elements (term IDs).
    pub fn pack(&mut self, elements: Vec<u32>) -> u32 {
        let mut prefix = Vec::with_capacity(elements.len() + 1);
        prefix.push(0u64);
        for &element in &elements {
            let last = *prefix.last().unwrap();
            prefix.push(last.wrapping_mul(BASE).wrapping_add(u64::from(element) + 1));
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
        let hash = self.hash(array, start, end);
        let key = (end - start, hash);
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
}
