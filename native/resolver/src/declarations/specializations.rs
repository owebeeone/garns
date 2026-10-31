//! Declaration collection for specialization bodies, on demand in Phase 3. No fake
//! CST is constructed: the candidate keeps its authored specialization node.

use super::kinds::{Kind, Modifiers, Visibility};
use super::syntax::{Declaring, FormalView, member_nodes};
use super::{Core, model::*};
use crate::cst::{after_token, nodes};
use garns_syntax::Value;

impl<'a> Core<'a> {
    /// One scope-aware walk; declaration ownership is indexed once by node identity.
    pub(crate) fn specialization_sources(&self) -> Vec<(&'a Value, ScopeId, FileId)> {
        let owners: crate::intern::Map<usize, ScopeId> = self
            .declared
            .iter()
            .filter_map(|&id| {
                self.counters.specialization_nodes.bump();
                let symbol = &self.symbols[id];
                Some((
                    symbol.origin.node()? as *const Value as usize,
                    symbol.members()?,
                ))
            })
            .collect();
        let mut found = Vec::new();
        for (file, view) in self.files.iter() {
            found.extend(self.find_specializations(view.root, view.scope, file, &owners));
        }
        found
    }

    fn find_specializations(
        &self,
        root: &'a Value,
        scope: ScopeId,
        file: FileId,
        owners: &crate::intern::Map<usize, ScopeId>,
    ) -> Vec<(&'a Value, ScopeId, FileId)> {
        let mut found = Vec::new();
        let mut pending: Vec<_> = nodes(root).map(|node| (node, scope)).collect();
        pending.reverse();
        while let Some((node, scope)) = pending.pop() {
            self.counters.specialization_nodes.bump();
            if self.grammar.is(node, "specialization_decl") {
                found.push((node, scope, file));
                continue;
            }
            let next = owners
                .get(&(node as *const Value as usize))
                .copied()
                .unwrap_or(scope);
            let start = pending.len();
            pending.extend(nodes(node).map(|child| (child, next)));
            pending[start..].reverse();
        }
        found
    }

    pub(crate) fn collect_specialization(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        file: FileId,
        family: SymbolId,
    ) -> Result<(SymbolId, Vec<(&'a Value, ScopeId, FileId)>), Malformed> {
        let kind = self.symbols[family].kind();
        let id = self.symbols.next_id();
        let members = self.new_scope(Some(scope), ScopeRole::Owned(id));
        let declared_type = match kind {
            Kind::Type | Kind::Intent | Kind::ValueType | Kind::NameAlias => {
                after_token(node, "=").or_else(|| after_token(node, ":"))
            }
            _ => None,
        };
        self.symbols.push(Symbol {
            name: self.symbols[family].name.clone(),
            origin: Origin::Node { file, node },
            scope,
            visibility: Visibility::Private,
            formals: Vec::new(),
            entity: Entity::Declaration(Declaration {
                kind,
                members,
                modifiers: Modifiers::NONE,
                declared_type,
                declaration_only: false,
            }),
        });
        let formals = self
            .grammar
            .first(node, "template_parameters")
            .map(|header| FormalView::decode_header(self.grammar, header))
            .transpose()?
            .unwrap_or_default();
        let mut prefix = self.new_scope(Some(scope), ScopeRole::Owned(id));
        for view in formals {
            let formal = self.make_formal(&view, members, prefix, file);
            if self.names(members).contains(&view.name) {
                let _ = self.error(
                    "E_DUPLICATE",
                    format!("duplicate formal {}", view.name),
                    view.node,
                    members,
                    &[],
                );
            }
            self.symbols[id].formals.push(formal);
            self.bind(members, &view.name, formal);
            let next = self.new_scope(Some(prefix), ScopeRole::Owned(id));
            self.bind(next, &view.name, formal);
            prefix = next;
        }
        let context = Declaring {
            visibility: Visibility::Public,
            modifiers: Modifiers::NONE,
        };
        let first_child = self.declared.len();
        // Body-bearing forms are decoded by the same boundary as primaries. The
        // inline-body forms expose their declaration children directly.
        let mut children = member_nodes(self.grammar, node, "specialization_decl");
        if children.is_empty()
            && matches!(
                kind,
                Kind::World | Kind::Build | Kind::Deployment | Kind::Profile
            )
        {
            children = nodes(node)
                .filter(|child| {
                    !self.grammar.is(child, "template_parameters")
                        && !self.grammar.is(child, "type_ref")
                })
                .collect();
        }
        for child in children {
            self.collect(child, members, file, context)?;
        }
        // Only index declarations just collected for this body. Rebuilding an
        // index over every prior candidate would add a quadratic registration pass.
        let owners = self.declared[first_child..]
            .iter()
            .filter_map(|&symbol| {
                self.counters.specialization_nodes.bump();
                let symbol = &self.symbols[symbol];
                Some((
                    symbol.origin.node()? as *const Value as usize,
                    symbol.members()?,
                ))
            })
            .collect();
        let nested = self.find_specializations(node, members, file, &owners);
        Ok((id, nested))
    }
}
