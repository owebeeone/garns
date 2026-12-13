//! Immutable membership for the definitions on each instance path.
//! Branch zero is empty. The leaf is present precisely when its branch
//! is nonzero. Each insertion shares every unaffected branch.
use super::{Db, EnvironmentId, FaultKind, Interner, Map, SymbolId, k, q};
use k::{InstanceId, InstanceKey};

#[derive(Default)]
pub(super) struct Lineages {
    owners: Interner<(SymbolId, EnvironmentId)>,
    branches: Interner<[u32; 2]>,
    roots: Map<InstanceId, Path>,
}

struct Path {
    root: u32,
    // Different lexical environments can create the same semantic instance.
    // Only the runtime knows which requests have a stable publication.
    requests: Vec<q::Creation>,
}

impl Lineages {
    pub(super) fn requests(&self, id: InstanceId) -> impl Iterator<Item = q::Creation> {
        self.roots.get(&id).into_iter().flat_map(|path| path.requests.iter().rev().copied())
    }

    fn extend(&mut self, key: InstanceKey) -> Result<u32, FaultKind> {
        let owner = self.owners.intern((key.declaration, key.environment)).0;
        let mut node = match key.role_owner {
            Some(id) => self.roots.get(&id).ok_or(FaultKind::Internal)?.root,
            None => 0,
        };
        let mut trail = [[0; 2]; u32::BITS as usize];
        for (level, slots) in trail.iter_mut().enumerate() {
            if node == 0 {
                break;
            }
            *slots = *self.branches.get(node - 1);
            node = slots[((owner >> level) & 1) as usize];
        }
        if node != 0 {
            return Err(FaultKind::InstanceCycle);
        }
        node = 1;
        for (level, mut slots) in trail.into_iter().enumerate().rev() {
            slots[((owner >> level) & 1) as usize] = node;
            node = self.branches.intern(slots).0.checked_add(1).ok_or(FaultKind::Internal)?;
        }
        Ok(node)
    }
}

impl Db<'_> {
    pub(crate) fn new_instance(
        &self,
        key: InstanceKey,
        request: Option<q::Creation>,
    ) -> Result<InstanceId, FaultKind> {
        let paths = &mut self.ids.borrow_mut().lineages;
        let root = paths.extend(key)?;
        let instance = self.store().instance(key);
        let path = paths.roots.entry(instance).or_insert_with(|| Path { root, requests: Vec::new() });
        if let Some(request) = request
            && path.requests.last() != Some(&request)
        {
            path.requests.push(request);
        }
        Ok(instance)
    }
}
