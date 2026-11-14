//! Canonical declarations for anonymous schema and checked query rows.
//!
//! These symbols own real field scopes but are neither lexical source bindings nor
//! source inventory entries. Their computed types are retained by the Session.
use super::Core;
use super::kinds::{Kind, Modifiers, Visibility};
use super::model::{
    Declaration, Entity, FileId, Names, NamesRef, Origin, ScopeId, ScopeRole, Symbol, SymbolId,
};
use garns_syntax::Value;

pub(crate) struct AllocatedQueryRow {
    pub row: SymbolId,
    pub fields: Vec<SymbolId>,
}

impl<'a> Core<'a> {
    pub(crate) fn allocate_query_local(
        &mut self,
        owner: SymbolId,
        scope: ScopeId,
        syntax: &'a Value,
        name: &str,
    ) -> Option<SymbolId> {
        let Origin::Node { file, .. } = self.symbol(owner).origin else {
            return None;
        };
        let field = self.symbols.next_id();
        let members = self.new_scope(Some(scope), ScopeRole::Owned(field));
        self.symbols.push(Symbol {
            name: name.to_owned(),
            origin: Origin::Node { file, node: syntax },
            scope,
            visibility: Visibility::Private,
            formals: Vec::new(),
            entity: Entity::Declaration(Declaration {
                kind: Kind::Field,
                members,
                modifiers: Modifiers::NONE,
                declared_type: None,
                declaration_only: false,
            }),
        });
        Some(field)
    }

    pub(crate) fn allocate_query_row(
        &mut self,
        owner: SymbolId,
        scope: ScopeId,
        syntax: &'a Value,
        name: &str,
        fields: &[(&str, &'a Value)],
    ) -> Option<AllocatedQueryRow> {
        let Origin::Node { file, .. } = self.symbol(owner).origin else {
            return None;
        };
        self.allocate_synthetic_record(file, scope, syntax, name, fields, Kind::ProjectionRow)
    }

    pub(crate) fn allocate_structural_record(
        &mut self,
        owner: Option<SymbolId>,
        scope: ScopeId,
        syntax: &'a Value,
        fields: &[(&str, &'a Value)],
    ) -> Option<AllocatedQueryRow> {
        let structural = self.grammar.rule(syntax) == "structural_type";
        let empty_object = self.grammar.rule(syntax) == "object_literal"
            && crate::cst::nodes(syntax).next().is_none()
            && fields.is_empty();
        if !(structural || empty_object)
            || fields.iter().any(|(_, field)| {
                self.grammar.rule(field) != "field_decl"
                    || crate::cst::after_token(field, ":").is_none()
            })
        {
            return None;
        }
        let file = self.synthetic_source_file(owner, scope)?;
        self.allocate_synthetic_record(file, scope, syntax, "<structural>", fields, Kind::Record)
    }

    fn synthetic_source_file(&self, owner: Option<SymbolId>, mut scope: ScopeId) -> Option<FileId> {
        if let Some(Origin::Node { file, .. }) = owner.map(|owner| self.symbol(owner).origin) {
            return Some(file);
        }
        loop {
            match self.scope(scope).role {
                ScopeRole::File(file) => return Some(file),
                ScopeRole::Owned(owner) => {
                    if let Origin::Node { file, .. } = self.symbol(owner).origin {
                        return Some(file);
                    }
                }
                ScopeRole::Builtins => return None,
            }
            scope = self.scope(scope).parent?;
        }
    }

    fn allocate_synthetic_record(
        &mut self,
        file: FileId,
        scope: ScopeId,
        syntax: &'a Value,
        name: &str,
        fields: &[(&str, &'a Value)],
        kind: Kind,
    ) -> Option<AllocatedQueryRow> {
        let mut seen = std::collections::HashSet::new();
        if fields
            .iter()
            .any(|(name, _)| name.is_empty() || !seen.insert(*name))
        {
            return None;
        }
        let row = self.symbols.next_id();
        let members = self.new_scope(Some(scope), ScopeRole::Owned(row));
        self.symbols.push(Symbol {
            name: name.to_owned(),
            origin: Origin::Node { file, node: syntax },
            scope,
            visibility: Visibility::Private,
            formals: Vec::new(),
            entity: Entity::Declaration(Declaration {
                kind,
                members,
                modifiers: Modifiers::NONE,
                declared_type: None,
                declaration_only: false,
            }),
        });
        let mut names = Names::new();
        let mut allocated = Vec::new();
        for (name, syntax) in fields {
            let field_members =
                self.new_scope(Some(members), ScopeRole::Owned(self.symbols.next_id()));
            let field = self.symbols.push(Symbol {
                name: (*name).to_owned(),
                origin: Origin::Node { file, node: syntax },
                scope: members,
                visibility: Visibility::Public,
                formals: Vec::new(),
                entity: Entity::Declaration(Declaration {
                    kind: Kind::Field,
                    members: field_members,
                    modifiers: Modifiers::NONE,
                    declared_type: if kind == Kind::Record {
                        crate::cst::after_token(syntax, ":")
                    } else {
                        None
                    },
                    declaration_only: false,
                }),
            });
            names.insert(name, field);
            allocated.push(field);
        }
        self.scopes[members].names = NamesRef::Own(names);
        Some(AllocatedQueryRow {
            row,
            fields: allocated,
        })
    }
}
