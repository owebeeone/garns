//! A proof follows the paths visited by deduction. A shared structural pair
//! points at the first walk. Only a requested edge constructs a new path.
use super::*;
use crate::InputPath::*;

#[derive(Clone, Debug, Default)]
pub(super) struct Inputs {
    roots: Vec<Path>,
    nodes: Map<Path, Node>,
}

#[derive(Clone, Debug, Default)]
struct Node {
    first: Option<Path>,
    children: Vec<(InputPath, Path)>,
    facets: Vec<Facet>,
    deferred: Option<(TermId, TermId)>,
    capture: bool,
    repeated: bool,
}

impl Node {
    fn read(&mut self, facet: Facet) {
        if !self.facets.contains(&facet) {
            self.facets.push(facet);
        }
    }
}

impl Inputs {
    pub(super) fn add(&mut self, step: InputPath, path: Path) {
        // For instance, taking a complete slice of an existing slice can
        // produce the same canonical path. Keep its first incoming edge.
        if self.nodes.contains_key(&path) {
            return;
        }
        self.nodes.insert(path, Node::default());
        match step {
            Root(_) => self.roots.push(path),
            Binding(p, _)
            | Element(p, _)
            | Slice(p, _, _)
            | Argument(p, _)
            | Family(p)
            | Target(p)
            | Reference(p)
            | Surface(p) => {
                self.node(p).children.push((step, path));
            }
        }
    }

    fn node(&mut self, path: Path) -> &mut Node {
        self.nodes.get_mut(&path).expect("a recorded input")
    }

    pub(super) fn reuse(&mut self, path: Path, prior: Path) {
        let first = self.nodes[&prior].first.unwrap_or(prior);
        self.node(path).first = Some(first);
    }

    fn cursor(&self, path: Path, source: Path) -> MatchInput<'_> {
        MatchInput {
            graph: self,
            path,
            prototype: self.nodes[&source].first.unwrap_or(source),
        }
    }
}

impl MatchRecord {
    pub(super) fn finish_inputs(&mut self) {
        if !self.matched {
            *self.inputs = Inputs::default();
            self.first_walk_deferred.clear();
            self.replay = false;
            for &(path, _) in &self.first_walk_causes {
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    self.inputs.nodes.entry(path)
                {
                    slot.insert(Node::default());
                    self.inputs.roots.push(path);
                }
            }
        }
        for &(path, facet) in &self.first_walk_causes {
            self.inputs.node(path).read(facet);
        }
        for &(pattern, actual, path) in &self.first_walk_deferred {
            self.inputs.node(path).deferred = Some((pattern, actual));
        }
        for &(_, path) in &self.captures {
            self.inputs.node(path).capture = true;
        }
        // Every variable below a repeated pair participates in equality,
        // even if the first capture alone read no property. Visit each node
        // at most once, regardless of how many paths reach it.
        let mut pending: Vec<_> = self.inputs.nodes.values().filter_map(|n| n.first).collect();
        while let Some(path) = pending.pop() {
            let node = self.inputs.node(path);
            if !node.repeated {
                node.repeated = true;
                if node.capture {
                    node.read(Facet::Value);
                }
                pending.extend(node.children.iter().map(|&(_, child)| child));
            }
        }
    }

    /// All successful checks and replay sites, including shared descendants.
    /// On rejection only the decisive sites remain. Walk children in order.
    pub fn inputs(&self) -> impl Iterator<Item = MatchInput<'_>> {
        self.inputs.roots.iter().map(|&p| self.inputs.cursor(p, p))
    }
}

/// One occurrence in a compact decision. Use its path for projection. A
/// consumer may memoize by (prototype, caller use) or skip a closed subtree.
#[derive(Clone, Copy)]
pub struct MatchInput<'a> {
    graph: &'a Inputs,
    pub path: Path,
    pub prototype: Path,
}

impl<'a> MatchInput<'a> {
    pub fn facets(self) -> &'a [Facet] {
        &self.graph.nodes[&self.prototype].facets
    }

    pub fn deferred(self) -> Option<(TermId, TermId)> {
        self.graph.nodes[&self.prototype].deferred
    }

    pub fn child_count(self) -> usize {
        self.graph.nodes[&self.prototype].children.len()
    }

    pub fn child(self, db: &mut Db, index: usize) -> Option<Self> {
        let &(step, source) = self.graph.nodes[&self.prototype].children.get(index)?;
        let path = if self.path == self.prototype {
            source
        } else {
            // Replay the logical step, allowing Db to normalize slice offsets.
            db.path(match step {
                Root(symbol) => Root(symbol),
                Binding(_, symbol) => Binding(self.path, symbol),
                Element(_, i) => Element(self.path, i),
                Slice(_, a, b) => Slice(self.path, a, b),
                Argument(_, i) => Argument(self.path, i),
                Family(_) => Family(self.path),
                Target(_) => Target(self.path),
                Reference(_) => Reference(self.path),
                Surface(_) => Surface(self.path),
            })
        };
        Some(self.graph.cursor(path, source))
    }
}
