//! Root inventory comes from the linked Rust core, not a Python semantic pass.
use super::{Error, RootRequest};
use crate::declarations::Core;
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Entity, ScopeRole};

pub(super) fn library_roots(core: &Core<'_>) -> Result<Vec<RootRequest>, Error> {
    let mut roots = Vec::new();
    for &symbol in core.declared() {
        let view = core.symbol(symbol);
        if matches!(&view.entity, Entity::Package { .. }) {
            continue;
        }
        let mut selector = vec![view.name.clone()];
        let mut scope = view.scope;
        loop {
            match core.scope(scope).role {
                ScopeRole::File(_) => {
                    roots.push(RootRequest {
                        file: core.scope_file(scope).to_owned(),
                        selector: selector.into_iter().rev().collect(),
                    });
                    break;
                }
                ScopeRole::Owned(owner) => {
                    // Fields are validated by their containing record. Other
                    // unsupported owners are themselves included and rejected
                    // by publication; never invent independent child roots.
                    if core.symbol(owner).kind() != Kind::Module {
                        break;
                    }
                    selector.push(core.symbol(owner).name.clone());
                    scope = core.symbol(owner).scope;
                }
                ScopeRole::Builtins => {
                    break;
                }
            }
        }
    }
    Ok(roots)
}
