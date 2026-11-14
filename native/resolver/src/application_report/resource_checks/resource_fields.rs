//! Canonical and contextual fields are retained from scheduled member selections.
use super::*;

#[derive(Clone)]
pub(crate) struct ResourceFieldFact {
    pub declaration: TermId,
    pub declared_type: TermId,
}

pub(super) struct RelationFields {
    pub receiver: TermId,
    pub row: Vec<ResourceFieldFact>,
    pub own: Vec<ResourceFieldFact>,
    pub selected: Vec<TermId>,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn checked_relation_fields(
        &mut self,
        symbol: SymbolId,
        env: EnvironmentId,
        row: Option<TermId>,
        at: &'a Value,
    ) -> Option<RelationFields> {
        let view = self.session.core.symbol(symbol);
        let scope = view.scope;
        let own = view.members();
        let name = self.session.core.grammar().first(at, "name")?;
        let relation = self.resolve(name, scope, env)?;
        let mut row_fields = Vec::new();
        let mut own_fields = Vec::new();
        let mut names = Vec::new();
        if let Some(row) = row {
            let row = self.resource_shape_type(row, env);
            if let Some((record, _)) = self.context(row) {
                if let Some(members) = self.session.core.symbol(record).members() {
                    let fields = self
                        .session
                        .core
                        .names(members)
                        .iter()
                        .filter(|(_, field)| self.session.core.symbol(*field).kind() == Kind::Field)
                        .map(|(name, _)| name.to_owned())
                        .collect::<Vec<_>>();
                    for name in fields {
                        let answer = self
                            .session
                            .resolve_member_scheduled(row, &name, at, scope, env);
                        let selected = self.observe_resolution(at, scope, answer)?;
                        row_fields.push(self.canonical_resource_field(selected, env)?);
                        names.push(name);
                    }
                }
            }
        }
        if let Some(own) = own {
            let fields = self
                .session
                .core
                .names(own)
                .iter()
                .filter(|(_, field)| self.session.core.symbol(*field).kind() == Kind::Field)
                .map(|(name, _)| name.to_owned())
                .collect::<Vec<_>>();
            for name in fields {
                let answer = self
                    .session
                    .resolve_member_scheduled(relation, &name, at, scope, env);
                let selected = self.observe_resolution(at, scope, answer)?;
                own_fields.push(self.canonical_resource_field(selected, env)?);
                if !names.iter().any(|existing| existing == &name) {
                    names.push(name);
                }
            }
        }
        let mut selected = Vec::new();
        for name in names {
            let answer = self
                .session
                .resolve_member_scheduled(relation, &name, at, scope, env);
            selected.push(self.observe_resolution(at, scope, answer)?);
        }
        Some(RelationFields {
            receiver: relation,
            row: row_fields,
            own: own_fields,
            selected,
        })
    }

    fn canonical_resource_field(
        &mut self,
        term: TermId,
        env: EnvironmentId,
    ) -> Option<ResourceFieldFact> {
        let declaration = self
            .session
            .contextual_field(term)
            .map_or(term, |(referent, _)| referent);
        let declared_type = self.field_value_type(declaration, env)?;
        Some(ResourceFieldFact {
            declaration,
            declared_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::{Core, model::ScopeRole};
    use garns_syntax::Parser;

    #[test]
    fn rowless_resource_key_retains_canonical_type_and_contextual_owner() {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let source = "world App {extern resource R {identity Text}} create App as app";
            let documents = vec![(
                "rowless-key.garns".to_owned(),
                parser
                    .parse(source)
                    .unwrap_or_else(|_| panic!("synthetic rowless resource must parse"))
                    .0,
            )];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            let world = core
                .declared()
                .iter()
                .copied()
                .find(|symbol| core.symbol(*symbol).name == "App")
                .unwrap();
            let creation = core
                .declared()
                .iter()
                .copied()
                .find(|symbol| core.symbol(*symbol).name == "app")
                .unwrap();
            let at = core
                .grammar()
                .first(core.symbol(creation).origin.node().unwrap(), "name")
                .unwrap();
            let scope = core.symbol(creation).scope;
            let mut session = Session::new(core, 128).unwrap();
            let empty = session.store.empty_environment();
            let component = session.resolve_scheduled(at, scope, empty).unwrap();
            let environment = {
                let mut state = State::new(&mut session);
                state.context(component).unwrap().1
            };
            let checked =
                crate::application_report::check_for_publication(&mut session, world, environment);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let ((resource, _), fact) = checked
                .resources
                .iter()
                .find(|((symbol, _), _)| session.core.symbol(*symbol).name == "R")
                .unwrap();
            assert!(fact.row_type.is_none());
            assert!(fact.row_fields.is_empty());
            assert_eq!(fact.own_fields.len(), 1);
            assert_eq!(fact.selectable_fields.len(), 1);
            let (canonical, owner) = session.contextual_field(fact.selectable_fields[0]).unwrap();
            assert_eq!(canonical, fact.own_fields[0].declaration);
            let mut state = State::new(&mut session);
            let (field, _) = state.context(canonical).unwrap();
            assert_eq!(state.session.core.symbol(field).name, "key");
            assert_eq!(
                state
                    .session
                    .core
                    .scope(state.session.core.symbol(field).scope)
                    .role,
                ScopeRole::Owned(*resource)
            );
            assert_eq!(state.context(owner).unwrap().0, *resource);
            let (ty, _) = state.context(fact.own_fields[0].declared_type).unwrap();
            assert_eq!(state.session.core.symbol(ty).name, "Text");
            assert_eq!(
                state
                    .session
                    .core
                    .grammar()
                    .rule(state.session.core.symbol(field).origin.node().unwrap()),
                "identity_clause"
            );
        })
        .unwrap();
    }
    #[test]
    fn cross_owner_fields_keep_data_bindings_and_distinct_relation_owners() {
        crate::stack::run(8192,|| {
            let parser=Parser::embedded().unwrap();
            let source="module Data[type T] {public record Row {field:T}} create Data[Text] as data world App {source Items of data.Row {key(field)} view Copy of data.Row {key(field) select {from Items as item show field=item.field}} resource Rows of data.Row {identity(field) supplied}} create App as app";
            let documents=vec![("cross-owner-fields.garns".to_owned(),parser.parse(source).unwrap_or_else(|_|panic!("synthetic cross-owner source must parse")).0)];
            let mut core=Core::new(&parser,&documents).unwrap();core.link_all();
            let world=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="App").unwrap();
            let creation=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="app").unwrap();
            let data=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="Data").unwrap();
            let formal=core.symbol(data).formals[0];
            let at=core.grammar().first(core.symbol(creation).origin.node().unwrap(),"name").unwrap();
            let scope=core.symbol(creation).scope;
            let mut session=Session::new(core,128).unwrap();
            let empty=session.store.empty_environment();
            let component=session.resolve_scheduled(at,scope,empty).unwrap();
            let environment={let mut state=State::new(&mut session);state.context(component).unwrap().1};
            let checked=crate::application_report::check_for_publication(&mut session,world,environment);
            assert!(checked.diagnostics.is_empty(),"{:?}",checked.diagnostics);
            let rows=checked.resources.values().next().unwrap();
            let canonical=rows.row_fields[0].declaration;
            let mut selected=checked.relations.values().flat_map(|relation|relation.forwarded_fields.iter().copied()).collect::<Vec<_>>();
            selected.extend(rows.selectable_fields.iter().copied());
            assert_eq!(selected.len(),3);
            let mut owners=HashSet::new();
            for selected in selected {
                let (referent,owner)=session.contextual_field(selected).unwrap();
                assert_eq!(referent,canonical);
                owners.insert(owner);
                let mut state=State::new(&mut session);
                let (_,field_env)=state.context(referent).unwrap();
                let (_,owner_env)=state.context(owner).unwrap();
                let actual=state.session.store.binding(field_env,formal).unwrap();
                let (ty,_)=state.context(actual).unwrap();
                assert_eq!(state.session.core.symbol(ty).name,"Text");
                assert_ne!(state.session.store.environment_instance(field_env),state.session.store.environment_instance(owner_env));
                assert!(state.session.store.environment_instance(field_env).is_some());
                assert!(state.session.store.environment_instance(owner_env).is_some());
            }
            assert_eq!(owners.len(),3);
        }).unwrap();
    }
}
