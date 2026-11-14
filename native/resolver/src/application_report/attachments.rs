//! Copy compact successful producer facts; ownership paths stay persistent in Session.
use super::*;
use crate::templates::InstanceId;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn retain_target_scopes_for_environment(&mut self, environment: EnvironmentId) {
        if let Some(instance) = self.session.store.environment_instance(environment) {
            self.retain_target_scopes_for_instance(instance);
        }
    }

    pub(super) fn retain_target_scopes_for_term(&mut self, term: TermId) {
        if let Some((_, _, instance)) = self
            .session
            .component_view_context(self.session.store.unalias(term))
        {
            self.retain_target_scopes_for_instance(instance);
        }
    }

    fn retain_target_scopes_for_instance(&mut self, instance: InstanceId) {
        let mut next = Some(instance);
        while let Some(instance) = next {
            if let Some(attachment) = self.session.creation_attachment(instance).copied() {
                self.target_scope_facts
                    .entry(instance)
                    .or_insert(attachment);
            }
            next = self.session.store.instance_key(instance).role_owner;
        }
    }
}
