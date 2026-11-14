//! Namespace completeness is retained by the actual composition producer.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NamespaceDependencyKind {
    ReceiverShape,
    InheritedTarget,
    SharedTarget,
}
#[derive(Clone, Debug)]
pub(crate) struct NamespaceDependency {
    pub target: TermId,
    pub argument: uses::UseId,
    pub site: u32,
    pub kind: NamespaceDependencyKind,
    pub alias: Option<String>,
    pub visibility: crate::declarations::kinds::Visibility,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum NamespaceStatus<'s> {
    Complete,
    Pending(&'s [NamespaceDependency]),
}
impl Session<'_> {
    pub(crate) fn source_surface_dependency_eligible(
        &self,
        dependency: &NamespaceDependency,
    ) -> bool {
        dependency.kind != NamespaceDependencyKind::SharedTarget
            || dependency.visibility == crate::declarations::kinds::Visibility::Public
    }
    /// None means the same-scheduler composition producer has not completed.
    /// A pending namespace retains known edges, without inventing a target for
    /// an abstract inherited/shared provider.
    pub(crate) fn namespace_status(&self, receiver: TermId) -> Option<NamespaceStatus<'_>> {
        self.composition_edges.get(&(receiver, true))?;
        let dependencies = self.namespace_dependencies.get(&(receiver, true));
        Some(match dependencies {
            Some(dependencies) if !dependencies.is_empty() => {
                NamespaceStatus::Pending(dependencies)
            }
            _ => NamespaceStatus::Complete,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    #[test]
    fn abstract_shared_namespaces_retain_real_pending_targets_and_known_members() {
        crate::stack::run(8192, || {
            let parser=Parser::embedded().unwrap();
            let (root,_)=parser.parse("module Child[component C]{public alias Own=Text public shared inherit C} module Test{alias Selected=Child}").unwrap_or_else(|_|panic!("synthetic namespace source"));
            let documents=vec![("/synthetic/namespace.garns".to_owned(),root)];
            let mut core=Core::new(&parser,&documents).unwrap();core.link_all();
            assert!(core.diagnostics().is_empty());
            let file=core.file_scopes().next().unwrap().1;
            let child=core.lookup("Child",file).unwrap();
            let test=core.lookup("Test",file).unwrap();
            let alias=core.names(core.symbol(test).members().unwrap()).get("Selected").unwrap();
            let node=core.symbol(alias).origin.node().unwrap();
            let at=crate::cst::after_token(node,"=").unwrap();
            let scope=core.symbol(alias).members().unwrap();
            let mut session=Session::new(core,4096).unwrap();
            let empty=session.store.empty_environment();
            let receiver=session.resolve_scheduled(at,scope,empty).unwrap();
            let view=session.core.symbol(child);let (at,scope)=(view.origin.node().unwrap(),view.scope);
            assert!(session.namespace_status(receiver).is_none());
            session.composition_scheduled(receiver,at,scope).unwrap();
            let NamespaceStatus::Pending(dependencies)=session.namespace_status(receiver).unwrap() else {panic!("expected retained pending target");};
            assert_eq!(dependencies.len(),1);
            assert_eq!(dependencies[0].kind,NamespaceDependencyKind::SharedTarget);
            assert!(matches!(session.store.term(dependencies[0].target),Term::Variable{..}));
            assert_eq!(session.completed_composition_edges(receiver).unwrap().len(),0);
            let own=session.resolve_member_scheduled(receiver,"Own",at,scope,empty).unwrap();
            assert!(!session.store.contains_dependent(own));
            let unknown=session.resolve_member_scheduled(receiver,"Unknown",at,scope,empty).unwrap();
            assert!(matches!(session.store.term(unknown),Term::Member{..}));
            assert_eq!(session.store.counters.instances,0);
            assert!(session.source_application_events().next().is_none());
        }).unwrap();
    }
}
