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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FailureCause {
    Ordinary(EvidenceId),
    Zip(super::zip_failures::ZipUseId),
}

#[derive(Clone)]
pub(super) struct UseFailure {
    pub diagnostic: Diagnostic,
    pub cause: FailureCause,
}

impl<'a> Session<'a> {
    pub(super) fn use_site(&mut self, node: &Value, scope: ScopeId) -> uses::SiteId {
        let (line, column) = position(node);
        let (span, container) = match node {
            Value::Token(token) => (Some(token.span.into()), Some(token.span.into())),
            Value::Tree(tree) => (tree.span.map(Into::into), tree.container.map(Into::into)),
        };
        self.uses.site_with_source(
            Site {
                file: self.core.scope_file(scope).to_owned(),
                line,
                column,
            },
            uses::SourceOrigin {
                scope,
                span,
                container,
            },
        )
    }
}
