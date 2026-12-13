//! Interners: equal structure gets the same small integer ID (hash-consing), so identity
//! comparison and hashing are one integer operation (plan R1).
//!
//! Hashing uses a fixed-key SipHash (`DefaultHasher::new()`), so nothing depends on a
//! random seed (plan R5). Iteration order of these maps never reaches output.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash};

pub type Map<K, V> = HashMap<K, V, BuildHasherDefault<DefaultHasher>>;

pub fn map<K, V>() -> Map<K, V> {
    HashMap::with_hasher(BuildHasherDefault::default())
}

pub struct Interner<T: Eq + Hash + Clone> {
    ids: Map<T, u32>,
    items: Vec<T>,
}

impl<T: Eq + Hash + Clone> Default for Interner<T> {
    fn default() -> Self {
        Self { ids: map(), items: Vec::new() }
    }
}

impl<T: Eq + Hash + Clone> Interner<T> {
    /// The ID of `item`, interning it on first sight. Returns (id, newly interned).
    pub fn intern(&mut self, item: T) -> (u32, bool) {
        if let Some(&id) = self.ids.get(&item) {
            return (id, false);
        }
        let id = self.items.len() as u32;
        self.items.push(item.clone());
        self.ids.insert(item, id);
        (id, true)
    }

    pub fn get(&self, id: u32) -> &T {
        &self.items[id as usize]
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
