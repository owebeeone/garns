//! Materialize the values facade from resolved, typed terms.
use super::{Db, Scalar};
use garns_kernel::{Term, TermId, intern::Map};
use garns_values::{Constant, ConstantType, Scalar as Kind};

/// Borrowable product values for one session. Typed children and type
/// descriptors are shared across entries as well as within a single entry.
#[derive(Default)]
pub struct Constants {
    values: Map<TermId, Constant>,
    types: Map<TermId, ConstantType>,
}

impl Constants {
    pub fn get(&self, term: TermId) -> Option<&Constant> {
        self.values.get(&term)
    }

    pub fn publish(&mut self, db: &Db<'_>) {
        for id in db.take_constants() {
            if !self.values.contains_key(&id) {
                // Formation can also intern an untyped intermediate list.
                // Only a typed result has a product representation.
                db.materialize(id, &mut self.values, &mut self.types);
            }
        }
    }
}

impl Db<'_> {
    /// Shared list children are converted once, in dependency order. The empty
    /// payload is shared across types, so identities here are typed term IDs.
    fn materialize(
        &self,
        term: TermId,
        values: &mut Map<TermId, Constant>,
        types: &mut Map<TermId, ConstantType>,
    ) -> Option<()> {
        let mut pending = vec![(term, false)];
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
                    let Term::Constant { ty, .. } = self.node(id) else { return None };
                    self.list_identity(ty, types)?.element()?;
                    pending.push((id, true));
                    pending.extend(items.into_iter().map(|item| (item, false)));
                    continue;
                }
                Scalar::List(items) => {
                    let Term::Constant { ty, .. } = self.node(self.unalias(id)) else {
                        return None;
                    };
                    let element = self.list_identity(ty, types)?.element()?;
                    let items = items.iter().map(|item| values.get(item).cloned()).collect::<Option<_>>()?;
                    Constant::list(element, items).ok()?
                }
            };
            values.insert(id, value);
        }
        Some(())
    }

    // Empty runtime collections can have entity elements. A list used in
    // template identity must also have a representable constant descriptor.
    pub(crate) fn publishable_argument(&self, term: TermId) -> bool {
        let Term::Constant { ty, .. } = self.node(self.unalias(term)) else {
            return true;
        };
        self.list_identity(ty, &mut Map::default()).is_some()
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
