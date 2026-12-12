//! Materialize the values facade from resolved, typed terms.
use super::{Db, Scalar};
use garns_kernel::{
    Term, TermId,
    intern::{Map, map},
};
use garns_values::{Constant, ConstantType, Scalar as Kind};

impl Db<'_> {
    /// Shared list children are converted once, in dependency order. The empty
    /// payload is shared across types, so identities here are typed term IDs.
    pub fn owned_constant(&self, term: TermId) -> Option<Constant> {
        let root = self.unalias(term);
        let mut values: Map<TermId, Constant> = map();
        let mut types = map();
        let mut pending = vec![(root, false)];
        while let Some((id, ready)) = pending.pop() {
            if values.contains_key(&id) {
                continue;
            }
            let value = match self.scalar(id)? {
                Scalar::Int(n) => Constant::integer(n),
                Scalar::Wide(n) => n,
                Scalar::Bool(b) => Constant::Boolean(b),
                Scalar::Text(text) => Constant::text(&text).ok()?,
                Scalar::List(items) if !ready && !items.is_empty() => {
                    pending.push((id, true));
                    pending.extend(items.into_iter().map(|item| (item, false)));
                    continue;
                }
                Scalar::List(items) => {
                    let Term::Constant { ty, .. } = self.node(self.unalias(id)) else {
                        return None;
                    };
                    let element = self.list_identity(ty, &mut types)?.element()?;
                    let items = items.iter().map(|item| values.get(item).cloned()).collect::<Option<_>>()?;
                    Constant::list(element, items).ok()?
                }
            };
            if id == root {
                return Some(value);
            }
            values.insert(id, value);
        }
        None
    }

    // Cache inner list types as well, so a deeply nested value takes one
    // traversal of the applied list types even when an inner list is empty.
    fn list_identity(&self, mut ty: TermId, types: &mut Map<TermId, ConstantType>) -> Option<ConstantType> {
        let mut layers = Vec::new();
        let mut identity = loop {
            ty = self.unalias(ty);
            if let Some(&known) = types.get(&ty) {
                break known;
            }
            match self.node(ty) {
                Term::Declared { transparent: true, target, .. } => ty = target,
                Term::Application { family, arguments, .. } if self.store().len(arguments) == 1 => {
                    let Term::Family { symbol, .. } = self.node(family) else {
                        return None;
                    };
                    if self.core.intrinsic("list") != Some(symbol) {
                        return None;
                    }
                    layers.push(ty);
                    ty = self.store().element(arguments, 0)?;
                }
                Term::Nominal { symbol, .. } => {
                    let kinds =
                        [("Integer", Kind::Integer), ("Boolean", Kind::Boolean), ("Text", Kind::Text)];
                    let (_, kind) =
                        kinds.into_iter().find(|(name, _)| self.core.intrinsic(name) == Some(symbol))?;
                    break ConstantType::of(kind);
                }
                _ => return None,
            }
        };
        for layer in layers.into_iter().rev() {
            identity = identity.list();
            types.insert(layer, identity);
        }
        Some(identity)
    }
}
