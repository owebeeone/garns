//! Registering and linked lookups have distinct session identities. Carry
//! the declaration view down requests even when a producer rebuilds its
//! environment from the kernel's canonical binding ID.
use super::{Cx, Db, ScopeId, q};
use q::{AnyKey as Key, Environment as Env};

impl Db<'_> {
    pub(crate) fn scope_id(&self, scope: ScopeId) -> q::Scope {
        self.view_scope(scope, false)
    }
    fn view_scope(&self, scope: ScopeId, registering: bool) -> q::Scope {
        q::Scope(self.ids.borrow_mut().scopes.intern((scope, registering)).0)
    }
    pub(crate) fn scope(&self, id: q::Scope) -> ScopeId {
        self.ids.borrow().scopes.get(id.0).0
    }
    fn registering(&self, key: Key) -> bool {
        match key {
            Key::Registration(_) => true,
            Key::Member(m) => self.ids.borrow().scopes.get(m.scope.0).1,
            mut key => environment(&mut key).is_some_and(|e| matches!(e, Env::Registering(_))),
        }
    }
    fn in_view(&self, parent: Key, mut child: Key) -> Key {
        if self.registering(parent) {
            if let Key::Member(m) = &mut child {
                m.scope = self.view_scope(self.scope(m.scope), true);
            } else if let Some(e) = environment(&mut child)
                && let Env::Linked(id) = *e
            {
                *e = Env::Registering(id);
            }
        }
        child.under(parent.effects())
    }
}

fn environment(key: &mut Key) -> Option<&mut Env> {
    Some(match key {
        Key::Reference(k) => &mut k.environment,
        Key::Value(k) => &mut k.environment,
        Key::Apply(k) => &mut k.environment,
        Key::Creation(k) => &mut k.environment,
        Key::Description(k) => &mut k.environment,
        Key::Slot(k) => &mut k.environment,
        Key::Signature(k) => &mut k.family.environment,
        Key::Patterns(k) => &mut k.environment,
        Key::AliasBody(k) => &mut k.instance.declaration.environment,
        _ => return None,
    })
}

impl Cx<'_, '_> {
    pub(super) fn child(&self, key: Key) -> Key {
        self.db.in_view(self.task.owner_key(), key)
    }
    pub(crate) fn registering(&self) -> bool {
        self.db.registering(self.task.owner_key())
    }
}
