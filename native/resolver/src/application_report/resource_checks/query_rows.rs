//! Checked anonymous row declarations and query-local field binders.
use super::*;
use crate::templates::Category;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn allocate_projection_row(
        &mut self,
        owner: SymbolId,
        scope: ScopeId,
        env: EnvironmentId,
        syntax: &'a Value,
        carrier: TermId,
        projection: &mut [ProjectionFact],
        origins: &[&'a Value],
        joined: bool,
    ) -> Option<TermId> {
        let key = (owner, env, syntax as *const Value as usize);
        if let Some(row) = self.query_row_cache.get(&key).copied() {
            let fact = self.query_rows.get(&row)?;
            if fact.fields.len() != projection.len() {
                self.resource_error(
                    owner,
                    syntax,
                    "E_INTERNAL",
                    "checked query row layout changed in the same binding context",
                );
                return None;
            }
            for (projection, field) in projection.iter_mut().zip(&fact.fields) {
                projection.declaration = Some(field.declaration);
            }
            return Some(row);
        }
        if projection.len() != origins.len() {
            self.resource_error(
                owner,
                syntax,
                "E_INTERNAL",
                "query row fields lack checked source origins",
            );
            return None;
        }
        let fields = projection
            .iter()
            .zip(origins)
            .map(|(field, syntax)| (field.field.as_str(), *syntax))
            .collect::<Vec<_>>();
        let name = if joined {
            "<collection projection>"
        } else {
            "[projection]"
        };
        let Some(allocated) = self
            .session
            .core
            .allocate_query_row(owner, scope, syntax, name, &fields)
        else {
            self.resource_error(
                owner,
                syntax,
                "E_INTERNAL",
                "query row allocation requires a unique checked field layout",
            );
            return None;
        };
        let row = self.session.store.intern(Term::Bound {
            symbol: allocated.row,
            environment: env,
            category: Category::Record,
        });
        let row_env = match self.session.declaration_body_context(row, syntax, scope) {
            Ok(Some((_, environment))) => environment,
            Ok(None) => {
                self.resource_error(
                    owner,
                    syntax,
                    "E_INTERNAL",
                    "query row has no selected body context",
                );
                return None;
            }
            Err(diagnostic) => {
                self.diagnostics.record(diagnostic);
                return None;
            }
        };
        self.session
            .register_synthetic_row_carrier(allocated.row, row_env, carrier);
        let mut checked = Vec::new();
        for (projection, symbol) in projection.iter_mut().zip(allocated.fields) {
            self.session
                .register_synthetic_field_type(symbol, row_env, projection.value_type);
            let declaration = self.session.store.intern(Term::Bound {
                symbol,
                environment: row_env,
                category: Category::Role,
            });
            projection.declaration = Some(declaration);
            checked.push(QueryFieldFact {
                declaration,
                symbol,
                value_type: projection.value_type,
                expression: projection.expression,
            });
        }
        self.query_rows.insert(
            row,
            QueryRowFact {
                row,
                carrier,
                symbol: allocated.row,
                environment: row_env,
                fields: checked,
            },
        );
        self.query_row_cache.insert(key, row);
        Some(row)
    }

    pub(super) fn retain_query_local(
        &mut self,
        owner: SymbolId,
        scope: ScopeId,
        env: EnvironmentId,
        syntax: &'a Value,
        name: &str,
        ty: TermId,
        binding: Option<TermId>,
        binder_root: usize,
    ) -> Option<LocalKey> {
        let key = LocalKey {
            owner,
            environment: env,
            syntax: syntax as *const Value as usize,
            name: name.to_owned(),
        };
        if self.query_locals.contains_key(&key) {
            return Some(key);
        }
        let symbol = self
            .session
            .core
            .allocate_query_local(owner, scope, syntax, name)?;
        self.session.register_synthetic_field_type(symbol, env, ty);
        let declaration = self.session.store.intern(Term::Bound {
            symbol,
            environment: env,
            category: Category::Role,
        });
        self.query_locals.insert(
            key.clone(),
            QueryLocalFact {
                declaration,
                value_type: ty,
                binding,
                binder_root,
            },
        );
        Some(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    #[test]
    fn checked_projection_rows_have_real_noninventory_fields_and_native_types() {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let source = "module M {record R {id:Text} source S of R {key(id)} query read() {select {from S as item show renamed=item.id}}}";
            let documents = vec![(
                "query-row.garns".to_owned(),
                parser
                    .parse(source)
                    .unwrap_or_else(|_| panic!("synthetic query row source must parse"))
                    .0,
            )];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            let owner = core
                .declared()
                .iter()
                .copied()
                .find(|symbol| core.symbol(*symbol).name == "M")
                .unwrap();
            let mut session = Session::new(core, 128).unwrap();
            let empty = session.store.empty_environment();
            let checked =
                crate::application_report::check_for_publication(&mut session, owner, empty);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            assert_eq!(checked.query_rows.len(), 1);
            let row = checked.query_rows.values().next().unwrap();
            assert_eq!(row.fields.len(), 1);
            assert_eq!(session.core.symbol(row.symbol).kind(),Kind::ProjectionRow);
            assert_eq!(session.core.symbol(row.fields[0].symbol).name, "renamed");
            assert!(!session.core.declared().contains(&row.symbol));
            assert!(!session.core.declared().contains(&row.fields[0].symbol));
            assert_eq!(
                session.synthetic_field_type(row.fields[0].symbol, row.environment),
                Some(row.fields[0].value_type)
            );
            let at = session.core.symbol(row.symbol).origin.node().unwrap();
            let scope = session.core.symbol(row.symbol).scope;
            let field = session
                .resolve_member_scheduled(row.row, "renamed", at, scope, empty)
                .unwrap();
            assert_eq!(field, row.fields[0].declaration);
            let query = checked.queries.values().next().unwrap();
            assert_eq!(query.result_row, row.row);
            assert_eq!(query.projection[0].declaration, Some(field));
            assert_eq!(query.locals.len(), 2);
            assert!(
                query
                    .locals
                    .iter()
                    .all(|key| checked.query_locals.contains_key(key))
            );
        }).unwrap();
    }
    #[test]
    fn ordinary_projection_labels_replace_in_order_and_aliases_shadow_outer_locals() {
        crate::stack::run(8192, || {
            for (query, expected) in [
                (
                    "query read() {select {from S as item show value=item.id,value=1}}",
                    "Integer",
                ),
                (
                    "query read(item:Text) {select {from S as item show value=item.id}}",
                    "Text",
                ),
                (
                    "query read() {select {from S as item show value=item}}",
                    "R",
                ),
            ] {
                let parser = Parser::embedded().unwrap();
                let source =
                    format!("module M {{record R {{id:Text}} source S of R {{key(id)}} {query}}}");
                let documents = vec![(
                    "query-bindings.garns".to_owned(),
                    parser
                        .parse(&source)
                        .unwrap_or_else(|_| panic!("synthetic projected query must parse"))
                        .0,
                )];
                let mut core = Core::new(&parser, &documents).unwrap();
                core.link_all();
                let owner = core
                    .declared()
                    .iter()
                    .copied()
                    .find(|symbol| core.symbol(*symbol).name == "M")
                    .unwrap();
                let mut session = Session::new(core, 128).unwrap();
                let empty = session.store.empty_environment();
                let checked =
                    crate::application_report::check_for_publication(&mut session, owner, empty);
                assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
                let row = checked.query_rows.values().next().unwrap();
                assert_eq!(row.fields.len(), 1);
                let mut state = State::new(&mut session);
                let (ty, _) = state.context(row.fields[0].value_type).unwrap();
                assert_eq!(state.session.core.symbol(ty).name, expected);
                assert_eq!(
                    state.session.core.symbol(row.fields[0].symbol).name,
                    "value"
                );
            }
        })
        .unwrap();
    }

    #[test]
    fn typed_join_projection_duplicates_never_publish_a_row() {
        crate::stack::run(8192,|| {
            let parser=Parser::embedded().unwrap();
            let source="module M {record R {id:Text} source S of R {key(id)} query read() {select {from S as left join S as right on left.id==right.id show value=left.id,value=right.id}}}";
            let documents=vec![("query-duplicate.garns".to_owned(),parser.parse(source).unwrap_or_else(|_|panic!("synthetic joined query must parse")).0)];
            let mut core=Core::new(&parser,&documents).unwrap();core.link_all();
            let owner=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="M").unwrap();
            let mut session=Session::new(core,128).unwrap();let empty=session.store.empty_environment();
            let checked=crate::application_report::check_for_publication(&mut session,owner,empty);
            assert!(checked.diagnostics.iter().any(|diagnostic|diagnostic.code=="E_COLLECTION_PROJECTION"),"{:?}",checked.diagnostics);
            assert!(checked.query_rows.is_empty());
        }).unwrap();
    }
}
