//! A fixed-depth persistent index for lexical environments.
use crate::declarations::model::{Id, SymbolId};

/// Indexed lookup over interned environment layers (convergence review F2), shared by
/// semantic and use environments: a persistent lookup map per layer, as that review's
/// second approach proposes.
///
/// A layer with bindings starts as a leaf whose own bindings are searched directly.
/// When a binding layer first extends it, directly or through layers without bindings,
/// the leaf is mapped: its map is its base's map with its own bindings added by path
/// copying in a radix trie of fixed depth over symbol IDs. A leaf's base is always
/// mapped or absent, so a lookup searches at most one leaf and one map, whatever the
/// shape of the environment tree. Side branches of any length, under the newest layer
/// or behind it, never lengthen another layer's lookup, and nothing is ever moved.
///
/// Each binding of a mapped layer costs one entry and `LEVELS` node copies, so
/// construction and live state are linear. A map never changes once made, so an
/// environment ID keeps its meaning, and every answer is the parent walk's: the
/// nearest binding of the symbol on the layer's ancestor path. No layer copies an
/// earlier layer's bindings; maps share every node they do not change.
pub(super) struct LayerIndex<V> {
    places: Vec<Place>,
    /// Trie nodes, `FANOUT` slots each: node indices, or entry indices at the last level.
    nodes: Vec<[u32; FANOUT]>,
    /// The bindings of mapped layers: the bound value and the binding layer.
    entries: Vec<(V, u32)>,
}

#[derive(Clone, Copy)]
enum Place {
    /// A layer without bindings sees what its nearest binding ancestor sees.
    Through(Option<u32>),
    /// An unextended layer stores the trie root inherited from its ancestor.
    Leaf(u32),
    /// A binding layer and the root of its map.
    Mapped(u32),
}

const FANOUT: usize = 16;
const DIGIT_BITS: u32 = 4;
/// Enough four-bit digits for every 32-bit symbol ID, so no map ever grows deeper.
const LEVELS: usize = 8;
const EMPTY: u32 = u32::MAX;

/// Comparisons made by a binary search over `length` sorted items.
fn probes(length: usize) -> u64 {
    u64::from(usize::BITS - length.leading_zeros())
}

/// The trie slot of `symbol` at `level`, most significant digit first.
fn digit(symbol: SymbolId, level: usize) -> usize {
    let key = u32::try_from(symbol.index()).expect("symbol IDs fit in u32");
    ((key >> (DIGIT_BITS * (LEVELS - 1 - level) as u32)) & (FANOUT as u32 - 1)) as usize
}

impl<V: Copy> LayerIndex<V> {
    pub(super) fn new() -> Self {
        Self {
            places: Vec::new(),
            nodes: Vec::new(),
            entries: Vec::new(),
        }
    }

    /// Trie nodes and entries held: the current index state.
    pub(super) fn storage(&self) -> u64 {
        (self.nodes.len() + self.entries.len()) as u64
    }

    /// Indexes the layer just interned as `layer`; `local` gives an earlier layer's own
    /// bindings. Returns the work done, including mapping a leaf it extends.
    pub(super) fn add<'a>(
        &mut self,
        layer: u32,
        parent: Option<u32>,
        binds: bool,
        local: impl Fn(u32) -> &'a [(SymbolId, V)],
    ) -> u64
    where
        V: 'a,
    {
        assert_eq!(
            layer as usize,
            self.places.len(),
            "layers are indexed in interning order"
        );
        let base = parent.and_then(|parent| self.nearest(parent));
        if !binds {
            self.places.push(Place::Through(base));
            return 1;
        }
        let mut work = 1;
        let root = self.inherited_root(base, local, &mut work);
        self.places.push(Place::Leaf(root));
        work
    }

    fn inherited_root<'a>(
        &mut self,
        mut base: Option<u32>,
        local: impl Fn(u32) -> &'a [(SymbolId, V)],
        work: &mut u64,
    ) -> u32
    where
        V: 'a,
    {
        while let Some(layer) = base {
            match self.places[layer as usize] {
                Place::Through(next) => base = next,
                Place::Mapped(root) => return root,
                Place::Leaf(mut root) => {
                    let bindings = local(layer);
                    for &(symbol, value) in bindings {
                        let entry =
                            u32::try_from(self.entries.len()).expect("index entries fit in u32");
                        self.entries.push((value, layer));
                        root = self.insert(root, symbol, entry);
                    }
                    self.places[layer as usize] = Place::Mapped(root);
                    *work += 1 + bindings.len() as u64 * (1 + 2 * LEVELS as u64);
                    return root;
                }
            }
        }
        EMPTY
    }

    fn nearest(&self, layer: u32) -> Option<u32> {
        match self.places[layer as usize] {
            Place::Through(nearest) => nearest,
            Place::Leaf(_) | Place::Mapped(_) => Some(layer),
        }
    }

    /// The map `root` with `symbol` bound to `entry`, copying only the nodes on its path.
    fn insert(&mut self, root: u32, symbol: SymbolId, entry: u32) -> u32 {
        let mut path = [EMPTY; LEVELS];
        let mut node = root;
        for (level, step) in path.iter_mut().enumerate() {
            *step = node;
            if node != EMPTY {
                node = self.nodes[node as usize][digit(symbol, level)];
            }
        }
        let mut child = entry;
        for level in (0..LEVELS).rev() {
            let mut copy = if path[level] == EMPTY {
                [EMPTY; FANOUT]
            } else {
                self.nodes[path[level] as usize]
            };
            copy[digit(symbol, level)] = child;
            child = u32::try_from(self.nodes.len()).expect("index nodes fit in u32");
            self.nodes.push(copy);
        }
        child
    }

    /// The nearest binding of `symbol` visible from `layer`, with the layer that binds
    /// it, and the work done: layers searched, comparisons and trie nodes visited.
    pub(super) fn find<'a>(
        &self,
        layer: u32,
        symbol: SymbolId,
        local: impl Fn(u32) -> &'a [(SymbolId, V)],
    ) -> (Option<(V, u32)>, u64)
    where
        V: 'a,
    {
        let mut steps = 0;
        let mut at = layer;
        let mut place = self.places[at as usize];
        loop {
            match place {
                Place::Through(None) => return (None, steps),
                Place::Through(Some(next)) => {
                    at = next;
                    place = self.places[at as usize];
                }
                Place::Leaf(root) => {
                    let bindings = local(at);
                    steps += 1 + probes(bindings.len());
                    if let Ok(index) = bindings.binary_search_by_key(&symbol, |&(key, _)| key) {
                        return (Some((bindings[index].1, at)), steps);
                    }
                    if root == EMPTY {
                        return (None, steps);
                    }
                    place = Place::Mapped(root);
                }
                Place::Mapped(mut node) => {
                    steps += 1;
                    for level in 0..LEVELS {
                        if node == EMPTY {
                            break;
                        }
                        steps += 1;
                        node = self.nodes[node as usize][digit(symbol, level)];
                    }
                    return ((node != EMPTY).then(|| self.entries[node as usize]), steps);
                }
            }
        }
    }
}
