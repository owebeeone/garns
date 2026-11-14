//! Interned leaf slices and persistent AVL concatenations. Tail views share
//! backing arrays; concatenation shares children without a flattening fallback.
//! AVL joins keep both-end indexing and arbitrary ranges bounded by tree height.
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

use crate::intern::{Map, map};
use std::cell::Cell;

#[derive(Clone, Copy, Debug)]
pub struct PackWork {
    pub stored_elements: u64,
    pub hashed_elements: u64,
    pub hash_ranges: u64,
    pub comparisons: u64,
    pub traversed_elements: u64,
    pub arrays: u64,
    pub slices: u64,
    pub node_visits: u64,
    pub concat_nodes: u64,
    pub structural_storage: u64,
    pub power_steps: u64,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PackNode {
    Leaf { array: u32, start: u32, end: u32 },
    Concat { left: u32, right: u32 },
}
use PackNode::*;
#[derive(Clone, Copy)]
struct Slice {
    node: PackNode,
    length: u32,
    hash: (u64, u64),
    height: u32,
}
pub struct Packs {
    arrays: Vec<Array>,
    slices: Vec<Slice>,
    by_position: Map<(u32, u32, u32), u32>,
    joins: Map<(u32, u32), u32>,
    /// Physical nodes never canonicalize by content while joining. Their heights
    /// remain invariant; canonical identities are published only at API boundaries.
    structure: Map<PackNode, u32>,
    canonical: Map<u32, u32>,
    balanced_joins: Map<(u32, u32), u32>,
    node_ranges: Map<(u32, u32, u32), u32>,
    ranges: Map<(u32, u32, u32), u32>,
    node_visits: Cell<u64>,
    power_steps: u64,
    by_content: Map<(u32, u64, u64), Vec<u32>>,
    powers: Vec<(u64, u64)>,
    linear_powers: Vec<(u64, u64)>,
    /// Element comparisons performed while interning (a work counter).
    pub comparisons: u64,
    stored_elements: u64,
    hashed_elements: u64,
    hash_ranges: u64,
    pub(crate) traversed_elements: Cell<u64>,
}

impl Default for Packs {
    /// Same initialized linear and logarithmic power tables as `new`.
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
            joins: map(),
            structure: map(),
            canonical: map(),
            balanced_joins: map(),
            node_ranges: map(),
            ranges: map(),
            node_visits: Cell::new(0),
            power_steps: 0,
            by_content: map(),
            powers: vec![(BASE, PRIME_BASE)],
            linear_powers: vec![(1, 1)],
            comparisons: 0,
            stored_elements: 0,
            hashed_elements: 0,
            hash_ranges: 0,
            traversed_elements: Cell::new(0),
        }
    }

    /// (BASE^n modulo 2^64, PRIME_BASE^n modulo PRIME).
    fn power(&mut self, n: usize) -> (u64, u64) {
        if let Some(&power) = self.linear_powers.get(n) {
            self.power_steps += 1;
            return power;
        }
        let mut n = n;
        let mut result = (1u64, 1u64);
        let mut bit = 0;
        while n != 0 {
            self.power_steps += 1;
            if bit == self.powers.len() {
                let last = *self.powers.last().unwrap();
                self.powers
                    .push((last.0.wrapping_mul(last.0), mul_mod(last.1, last.1)));
            }
            if n & 1 != 0 {
                let p = self.powers[bit];
                result = (result.0.wrapping_mul(p.0), mul_mod(result.1, p.1));
            }
            n >>= 1;
            bit += 1;
        }
        result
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
        // Linear powers are paid for only by real leaf storage. Virtual DAG
        // lengths use the logarithmic table, never an enormous allocation.
        while self.linear_powers.len() <= elements.len() {
            self.power_steps += 1;
            let last = *self.linear_powers.last().unwrap();
            self.linear_powers
                .push((last.0.wrapping_mul(BASE), mul_mod(last.1, PRIME_BASE)));
        }
        self.stored_elements += elements.len() as u64;
        self.hashed_elements += elements.len() as u64;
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
        let end = u32::try_from(elements.len()).expect("pack capacity exhausted");
        let array = u32::try_from(self.arrays.len()).expect("array capacity exhausted");
        self.arrays.push(Array { elements, prefix });
        self.slice(array, 0, end)
    }

    /// Share a contiguous range. Leaves use prefix hashes; concatenations split
    /// along bounded tree paths. Equal-content candidates still undergo equality.
    pub fn sub(&mut self, pack: u32, start: u32, end: u32) -> u32 {
        assert!(start <= end && end <= self.len(pack));
        if start == 0 && end == self.len(pack) {
            return self.publish(pack);
        }
        if let Some(&id) = self.ranges.get(&(pack, start, end)) {
            return id;
        }
        let id = match self.node(pack) {
            Leaf {
                array, start: base, ..
            } => self.slice(array, base + start, base + end),
            Concat { .. } => {
                let node = self.sub_node(pack, start, end);
                self.publish(node)
            }
        };
        self.ranges.insert((pack, start, end), id);
        id
    }
    fn sub_node(&mut self, pack: u32, start: u32, end: u32) -> u32 {
        self.node_visits.set(self.node_visits.get() + 1);
        if start == 0 && end == self.len(pack) {
            return pack;
        }
        if let Some(&id) = self.node_ranges.get(&(pack, start, end)) {
            return id;
        }
        let id = match self.node(pack) {
            Leaf {
                array, start: base, ..
            } => {
                self.hash_ranges += 1;
                let hash = self.hash(array, base + start, base + end);
                self.physical_node(Slice {
                    node: Leaf {
                        array,
                        start: base + start,
                        end: base + end,
                    },
                    length: end - start,
                    hash,
                    height: 1,
                })
            }
            Concat { left, right } => {
                let split = self.len(left);
                if end <= split {
                    self.sub_node(left, start, end)
                } else if start >= split {
                    self.sub_node(right, start - split, end - split)
                } else {
                    let a = self.sub_node(left, start, split);
                    let b = self.sub_node(right, 0, end - split);
                    self.join_nodes(a, b)
                }
            }
        };
        self.node_ranges.insert((pack, start, end), id);
        id
    }
    /// Readonly representation nodes. Child IDs need not be published content
    /// identities; consumers fold them and never expose them as constructed packs.
    pub(crate) fn node(&self, pack: u32) -> PackNode {
        self.slices[pack as usize].node
    }
    pub fn concat(&mut self, left: u32, right: u32) -> u32 {
        self.node_visits.set(self.node_visits.get() + 1);
        if let Some(&id) = self.joins.get(&(left, right)) {
            return id;
        }
        let node = self.join_nodes(left, right);
        let id = self.publish(node);
        self.joins.insert((left, right), id);
        id
    }
    fn join_nodes(&mut self, left: u32, right: u32) -> u32 {
        self.node_visits.set(self.node_visits.get() + 1);
        if self.len(left) == 0 {
            return right;
        }
        if self.len(right) == 0 {
            return left;
        }
        if let Some(&id) = self.balanced_joins.get(&(left, right)) {
            return id;
        }
        let hl = self.height(left);
        let hr = self.height(right);
        let id = if hl > hr + 1 {
            let Concat { left: a, right: b } = self.node(left) else {
                unreachable!()
            };
            let b = self.join_nodes(b, right);
            self.balance(a, b)
        } else if hr > hl + 1 {
            let Concat { left: a, right: b } = self.node(right) else {
                unreachable!()
            };
            let a = self.join_nodes(left, a);
            self.balance(a, b)
        } else {
            self.branch(left, right)
        };
        self.balanced_joins.insert((left, right), id);
        id
    }
    fn height(&self, pack: u32) -> u32 {
        self.slices[pack as usize].height
    }
    fn balance(&mut self, left: u32, right: u32) -> u32 {
        if self.height(left) > self.height(right) + 1 {
            let Concat { left: a, right: b } = self.node(left) else {
                unreachable!()
            };
            if self.height(a) >= self.height(b) {
                let r = self.branch(b, right);
                self.branch(a, r)
            } else {
                let Concat { left: c, right: d } = self.node(b) else {
                    unreachable!()
                };
                let l = self.branch(a, c);
                let r = self.branch(d, right);
                self.branch(l, r)
            }
        } else if self.height(right) > self.height(left) + 1 {
            let Concat { left: a, right: b } = self.node(right) else {
                unreachable!()
            };
            if self.height(b) >= self.height(a) {
                let l = self.branch(left, a);
                self.branch(l, b)
            } else {
                let Concat { left: c, right: d } = self.node(a) else {
                    unreachable!()
                };
                let l = self.branch(left, c);
                let r = self.branch(d, b);
                self.branch(l, r)
            }
        } else {
            self.branch(left, right)
        }
    }
    fn branch(&mut self, left: u32, right: u32) -> u32 {
        self.node_visits.set(self.node_visits.get() + 1);
        assert!(
            self.height(left).abs_diff(self.height(right)) <= 1,
            "physical AVL join preserves child heights"
        );
        let a = self.slices[left as usize];
        let b = self.slices[right as usize];
        let length = a
            .length
            .checked_add(b.length)
            .expect("pack capacity exhausted");
        let power = self.power(b.length as usize);
        let hash = (
            a.hash.0.wrapping_mul(power.0).wrapping_add(b.hash.0),
            add_mod(mul_mod(a.hash.1, power.1), b.hash.1),
        );
        self.physical_node(Slice {
            node: Concat { left, right },
            length,
            hash,
            height: a.height.max(b.height) + 1,
        })
    }
    fn equivalent_nodes(&mut self, a: PackNode, b: PackNode, length: u32) -> bool {
        // Virtual ranges align arbitrary constructions. Shared spans skip their
        // entire contents; equal hashes alone never establish equality.
        let mut left = vec![(a, 0, length)];
        let mut right = vec![(b, 0, length)];
        while let (Some((a, sa, ea)), Some((b, sb, eb))) = (left.pop(), right.pop()) {
            self.node_visits.set(self.node_visits.get() + 1);
            let size = (ea - sa).min(eb - sb);
            if ea - sa > size {
                left.push((a, sa + size, ea));
            }
            if eb - sb > size {
                right.push((b, sb + size, eb));
            }
            let ea = sa + size;
            let eb = sb + size;
            match (a, b) {
                (
                    Leaf {
                        array: aa,
                        start: xa,
                        ..
                    },
                    Leaf {
                        array: ab,
                        start: xb,
                        ..
                    },
                ) => {
                    if aa == ab && xa + sa == xb + sb {
                        continue;
                    }
                    for index in 0..size {
                        self.comparisons += 1;
                        if self.arrays[aa as usize].elements[(xa + sa + index) as usize]
                            != self.arrays[ab as usize].elements[(xb + sb + index) as usize]
                        {
                            return false;
                        }
                    }
                }
                (
                    Concat {
                        left: al,
                        right: ar,
                    },
                    Concat {
                        left: bl,
                        right: br,
                    },
                ) if al == bl && ar == br && sa == sb => {}
                (
                    Concat {
                        left: al,
                        right: ar,
                    },
                    _,
                ) => {
                    self.push_range(&mut left, al, ar, sa, ea);
                    right.push((b, sb, eb));
                }
                (
                    _,
                    Concat {
                        left: bl,
                        right: br,
                    },
                ) => {
                    left.push((a, sa, ea));
                    self.push_range(&mut right, bl, br, sb, eb);
                }
            }
        }
        true
    }
    fn push_range(
        &self,
        stack: &mut Vec<(PackNode, u32, u32)>,
        left: u32,
        right: u32,
        start: u32,
        end: u32,
    ) {
        let split = self.len(left);
        if end > split {
            stack.push((self.node(right), start.saturating_sub(split), end - split));
        }
        if start < split {
            stack.push((self.node(left), start, end.min(split)));
        }
    }
    fn slice(&mut self, array: u32, start: u32, end: u32) -> u32 {
        if let Some(&id) = self.by_position.get(&(array, start, end)) {
            return id;
        }
        self.hash_ranges += 1;
        let hash = self.hash(array, start, end);
        let id = self.intern_node(Slice {
            node: Leaf { array, start, end },
            length: end - start,
            hash,
            height: 1,
        });
        self.by_position.insert((array, start, end), id);
        id
    }
    fn content_candidate(&mut self, slice: Slice) -> Option<u32> {
        let key = (slice.length, slice.hash.0, slice.hash.1);
        if let Some(candidates) = self.by_content.get(&key) {
            for candidate in candidates.clone() {
                if self.equivalent_nodes(slice.node, self.node(candidate), slice.length) {
                    return Some(candidate);
                }
            }
        }
        None
    }
    fn physical_node(&mut self, slice: Slice) -> u32 {
        if let Some(&id) = self.structure.get(&slice.node) {
            return id;
        }
        let id = u32::try_from(self.slices.len()).expect("pack arena exhausted");
        self.structure.insert(slice.node, id);
        self.slices.push(slice);
        id
    }
    fn publish(&mut self, node: u32) -> u32 {
        if let Some(&id) = self.canonical.get(&node) {
            return id;
        }
        let slice = self.slices[node as usize];
        let id = if let Some(id) = self.content_candidate(slice) {
            id
        } else {
            self.by_content
                .entry((slice.length, slice.hash.0, slice.hash.1))
                .or_default()
                .push(node);
            node
        };
        self.canonical.insert(node, id);
        id
    }
    fn intern_node(&mut self, slice: Slice) -> u32 {
        // Public leaves first check content so contiguous-only callers keep the
        // established unique-content arena/layout behavior.
        if let Some(id) = self.content_candidate(slice) {
            return id;
        }
        let id = self.physical_node(slice);
        self.by_content
            .entry((slice.length, slice.hash.0, slice.hash.1))
            .or_default()
            .push(id);
        self.canonical.insert(id, id);
        id
    }

    pub fn len(&self, pack: u32) -> u32 {
        self.slices[pack as usize].length
    }

    pub fn elements(&self, pack: u32) -> &[u32] {
        let Leaf { array, start, end } = self.node(pack) else {
            panic!("contiguous pack required");
        };
        &self.arrays[array as usize].elements[start as usize..end as usize]
    }

    pub fn element(&self, pack: u32, index: usize) -> Option<u32> {
        if index >= self.len(pack) as usize {
            return None;
        }
        let mut pack = pack;
        let mut index = index;
        loop {
            self.node_visits.set(self.node_visits.get() + 1);
            match self.node(pack) {
                Leaf { array, start, .. } => {
                    self.traversed_elements
                        .set(self.traversed_elements.get() + 1);
                    return self.arrays[array as usize]
                        .elements
                        .get(start as usize + index)
                        .copied();
                }
                Concat { left, right } => {
                    let split = self.len(left) as usize;
                    if index < split {
                        pack = left;
                    } else {
                        index -= split;
                        pack = right;
                    }
                }
            }
        }
    }
    pub fn iter(&self, pack: u32) -> PackIter<'_> {
        let span = (self.node(pack), 0, self.len(pack));
        PackIter {
            packs: self,
            front: vec![span],
            back: vec![span],
            remaining: self.len(pack) as usize,
        }
    }
    pub fn count(&self) -> usize {
        self.slices.len()
    }

    /// (array, start, end) of a pack, for handing the shared structure to Python.
    pub fn layout(&self, pack: u32) -> (u32, u32, u32) {
        let Leaf { array, start, end } = self.node(pack) else {
            panic!("contiguous pack required");
        };
        (array, start, end)
    }

    pub fn array_len(&self, array: u32) -> usize {
        self.arrays[array as usize].elements.len()
    }
    pub fn array_element(&self, array: u32, index: usize) -> u32 {
        self.traversed_elements
            .set(self.traversed_elements.get() + 1);
        self.arrays[array as usize].elements[index]
    }

    pub fn array(&self, array: u32) -> &[u32] {
        let elements = &self.arrays[array as usize].elements;
        self.traversed_elements
            .set(self.traversed_elements.get() + elements.len() as u64);
        elements
    }

    pub fn work(&self) -> PackWork {
        PackWork {
            stored_elements: self.stored_elements,
            hashed_elements: self.hashed_elements,
            hash_ranges: self.hash_ranges,
            comparisons: self.comparisons,
            traversed_elements: self.traversed_elements.get(),
            arrays: self.arrays.len() as u64,
            slices: self.slices.len() as u64,
            node_visits: self.node_visits.get(),
            concat_nodes: self.joins.len() as u64,
            structural_storage: (self.slices.len()
                + self.by_position.len()
                + self.joins.len()
                + self.structure.len()
                + self.canonical.len()
                + self.balanced_joins.len()
                + self.node_ranges.len()
                + self.ranges.len()
                + self.by_content.len()
                + self.powers.len()
                + self.linear_powers.len()) as u64,
            power_steps: self.power_steps,
        }
    }

    pub fn array_count(&self) -> usize {
        self.arrays.len()
    }
}

pub struct PackIter<'a> {
    packs: &'a Packs,
    front: Vec<(PackNode, u32, u32)>,
    back: Vec<(PackNode, u32, u32)>,
    remaining: usize,
}
impl PackIter<'_> {
    fn take(&mut self, reverse: bool) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let stack = if reverse {
            &mut self.back
        } else {
            &mut self.front
        };
        while let Some((node, start, end)) = stack.pop() {
            self.packs.node_visits.set(self.packs.node_visits.get() + 1);
            if start == end {
                continue;
            }
            match node {
                Leaf {
                    array, start: base, ..
                } => {
                    let index = if reverse { end - 1 } else { start };
                    if reverse {
                        stack.push((node, start, end - 1));
                    } else {
                        stack.push((node, start + 1, end));
                    }
                    self.remaining -= 1;
                    self.packs
                        .traversed_elements
                        .set(self.packs.traversed_elements.get() + 1);
                    return Some(
                        self.packs.arrays[array as usize].elements[(base + index) as usize],
                    );
                }
                Concat { left, right } => {
                    let mut spans = Vec::with_capacity(2);
                    self.packs.push_range(&mut spans, left, right, start, end);
                    if reverse {
                        spans.reverse();
                    }
                    stack.extend(spans);
                }
            }
        }
        None
    }
}
impl Iterator for PackIter<'_> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.take(false)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}
impl DoubleEndedIterator for PackIter<'_> {
    fn next_back(&mut self) -> Option<u32> {
        self.take(true)
    }
}
impl ExactSizeIterator for PackIter<'_> {}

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

    #[test]
    fn persistent_concatenation_preserves_shape_independent_identity_and_checked_bounds() {
        for prepend in [false, true] {
            let mut packs = Packs::new();
            let mut pack = packs.pack(vec![]);
            let mut expected = Vec::new();
            for i in 0..256 {
                let one = packs.pack(vec![i]);
                pack = if prepend {
                    expected.insert(0, i);
                    packs.concat(one, pack)
                } else {
                    expected.push(i);
                    packs.concat(pack, one)
                };
                assert!(packs.height(pack) <= 16);
                assert_eq!(packs.element(pack, 0), expected.first().copied());
                assert_eq!(
                    packs.element(pack, expected.len() - 1),
                    expected.last().copied()
                );
            }
            assert_eq!(packs.iter(pack).collect::<Vec<_>>(), expected);
            assert_eq!(
                packs.iter(pack).rev().collect::<Vec<_>>(),
                expected.iter().rev().copied().collect::<Vec<_>>()
            );
            let flat = packs.pack(expected.clone());
            assert_eq!(pack, flat);
            for start in 0..256 {
                let end = (start + 73).min(256);
                let part = packs.sub(pack, start as u32, end as u32);
                let fresh = packs.pack(expected[start..end].to_vec());
                assert_eq!(part, fresh);
            }
            for _ in 0..256 {
                let len = packs.len(pack);
                assert_eq!(packs.element(pack, 0), expected.first().copied());
                pack = packs.sub(pack, 1, len);
                expected.remove(0);
            }
            assert_eq!(packs.len(pack), 0);
            let work = packs.work();
            assert!(
                work.node_visits <= 16 * work.stored_elements + 64 * work.slices,
                "counted joins/equality/traversal: {work:?}"
            );
        }
        let mut packs = Packs::new();
        let mut virtual_pack = packs.pack(vec![7]);
        for _ in 0..31 {
            virtual_pack = packs.concat(virtual_pack, virtual_pack);
        }
        assert_eq!(packs.len(virtual_pack), 1u32 << 31);
        if let Ok(index) = usize::try_from(1u64 << 32) {
            assert_eq!(packs.element(virtual_pack, index), None);
        }
        assert_eq!(packs.element(virtual_pack, (1usize << 31) - 1), Some(7));
        assert!(packs.powers.len() <= 32);
        assert_eq!(packs.work().stored_elements, 1);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || packs.concat(virtual_pack, virtual_pack)
            ))
            .is_err()
        );
    }
    fn assert_physical_avl(packs: &Packs) {
        for slice in &packs.slices {
            if let super::Concat { left, right } = slice.node {
                assert!(
                    packs.height(left).abs_diff(packs.height(right)) <= 1,
                    "stored child heights differ: {} vs {}",
                    packs.height(left),
                    packs.height(right)
                );
                assert_eq!(
                    slice.height,
                    packs.height(left).max(packs.height(right)) + 1
                );
                assert_eq!(
                    slice.length,
                    packs.len(left).checked_add(packs.len(right)).unwrap()
                );
            }
        }
    }
    fn balanced(packs: &mut Packs, start: u32, len: u32) -> u32 {
        if len == 1 {
            return packs.pack(vec![start]);
        }
        let a = balanced(packs, start, len / 2);
        let b = balanced(packs, start + len / 2, len - len / 2);
        packs.concat(a, b)
    }
    #[test]
    fn canonical_flat_prefix_suffix_and_slice_histories_do_not_change_join_heights() {
        for mirror in [false, true] {
            for sliced in [false, true] {
                let mut p = Packs::new();
                let root = balanced(&mut p, u32::from(mirror), 64);
                let range = if mirror { 0..33 } else { 32..65 };
                let seed = if sliced {
                    let full = p.pack((0..100).collect());
                    p.sub(full, range.start, range.end)
                } else {
                    p.pack(range.collect())
                };
                assert_eq!(p.len(seed), 33);
                let one = p.pack(vec![if mirror { 0 } else { 64 }]);
                let result = if mirror {
                    p.concat(one, root)
                } else {
                    p.concat(root, one)
                };
                assert_eq!(
                    p.iter(result).collect::<Vec<_>>(),
                    (0..65).collect::<Vec<_>>()
                );
                assert_physical_avl(&p);
                let flat = p.pack((0..65).collect());
                assert_eq!(
                    result, flat,
                    "public identity is independent of representation"
                );
                assert_physical_avl(&p);
            }
        }
        // Vary earlier flat/sliced representatives before each append/prepend;
        // every stored node, including unpublished intermediate roots, is checked.
        for seed in 0..16u32 {
            for prepend in [false, true] {
                let mut p = Packs::new();
                let mut root = p.pack(vec![]);
                let mut expected = Vec::new();
                for i in 0..128u32 {
                    let start = (i.wrapping_mul(17) + seed) % (i + 1);
                    let end = (start + 1 + (seed % 11)).min(i + 2);
                    let _ = p.pack((start..end).collect());
                    let one = p.pack(vec![i]);
                    root = if prepend {
                        expected.insert(0, i);
                        p.concat(one, root)
                    } else {
                        expected.push(i);
                        p.concat(root, one)
                    };
                    assert_physical_avl(&p);
                    assert_eq!(p.element(root, 0), expected.first().copied());
                    assert_eq!(
                        p.element(root, expected.len() - 1),
                        expected.last().copied()
                    );
                }
                assert_eq!(p.iter(root).collect::<Vec<_>>(), expected);
                assert!(
                    p.work().node_visits < 100_000,
                    "join/traversal work remains bounded on seeded history"
                );
            }
        }
    }

    fn seeded_work(n: u32, mirror: bool) -> super::PackWork {
        let mut p = Packs::new();
        let root = balanced(&mut p, u32::from(mirror), n);
        let _flat = p.pack(if mirror {
            (0..n / 2 + 1).collect()
        } else {
            (n / 2..n + 1).collect()
        });
        let one = p.pack(vec![if mirror { 0 } else { n }]);
        let root = if mirror {
            p.concat(one, root)
        } else {
            p.concat(root, one)
        };
        for i in 0..=n {
            assert_eq!(p.element(root, i as usize), Some(i));
            let part = p.sub(root, i, n + 1);
            assert_eq!(p.element(part, 0), Some(i));
            assert_eq!(p.element(part, p.len(part) as usize - 1), Some(n));
        }
        assert_physical_avl(&p);
        p.work()
    }
    #[test]
    fn seeded_representation_work_is_bounded_without_copying_shared_ranges() {
        for mirror in [false, true] {
            let a = seeded_work(64, mirror);
            let b = seeded_work(256, mirror);
            eprintln!("seeded mirror={mirror}: {a:?} -> {b:?}");
            assert!(b.stored_elements * 10 <= a.stored_elements * 45);
            assert!(b.hashed_elements * 10 <= a.hashed_elements * 45);
            assert!(
                b.node_visits <= a.node_visits * 8,
                "AVL construction/range work is logarithmic rather than quadratic"
            );
            assert!(b.structural_storage <= a.structural_storage * 8);
            assert!(b.power_steps <= a.power_steps * 8);
        }
    }

    #[test]
    fn a_forced_dual_hash_candidate_still_compares_contents() {
        let mut packs = Packs::new();
        let original = packs.pack(vec![1, 2, 3]);
        let changed = packs.pack(vec![1, 2, 4]);
        let a = packs.slices[original as usize];
        let b = packs.slices[changed as usize];
        let candidate = packs.intern_node(super::Slice { hash: a.hash, ..b });
        assert_ne!(candidate, original);
        assert_eq!(packs.iter(candidate).collect::<Vec<_>>(), vec![1, 2, 4]);
        assert!(packs.comparisons >= 3);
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
