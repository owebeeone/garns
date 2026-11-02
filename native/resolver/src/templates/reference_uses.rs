//! Caller contexts, causal failures and authored use sites. Reference execution
//! is owned by the source scheduler, not by a synchronous lookup host.
use super::uses::{EvidenceId, Site, Token, UseEnvironmentId};
use super::*;
use crate::cst::position;
use crate::declarations::model::{Diagnostic, ScopeId};
use garns_syntax::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct UseContext {
    pub token: Token,
    pub environment: UseEnvironmentId,
}

#[derive(Clone)]
pub(super) struct UseFailure {
    pub diagnostic: Diagnostic,
    pub evidence: EvidenceId,
}

impl<'a> Session<'a> {
    pub(super) fn use_site(&mut self, node: &Value, scope: ScopeId) -> uses::SiteId {
        let (line, column) = position(node);
        self.uses.site(Site {
            file: self.core.scope_file(scope).to_owned(),
            line,
            column,
        })
    }
}
