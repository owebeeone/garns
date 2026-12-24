//! Public query entry points and execution on the shared runtime.
use super::{Db, Detail, Diagnostic, EnvironmentId, FaultKind, Stop, SymbolId, TermId, q};

impl Db<'_> {
    pub fn resolve(&self, site: q::Site) -> Result<TermId, (FaultKind, q::Site)> {
        // Direct library inspection uses the supplied scope for lookup and
        // visibility only. Authored declaration checks use resolve_in.
        let site = if self.checks_library() { self.world_site(site, true) } else { site };
        self.resolve_in(site, self.empty()).map_err(|(kind, at, _)| (kind, at))
    }
    /// Check registrations even when the library has no executable references.
    pub fn validate_headers(&self) -> Vec<Diagnostic> {
        let Some(header) = self.headers.first() else {
            return Vec::new();
        };
        let site = self.site(header.location.at, header.location.scope);
        let key = q::Registration { family: None };
        let Some(answer) = self.run_query(key) else {
            return vec![(FaultKind::Internal, site, Detail::Plain)];
        };
        answer
            .diagnostics
            .iter()
            .map(|reasons| {
                let (kind, at, detail) = self.diagnostic(&reasons.conditions()[0].fault);
                (kind, if at.0 == 0 { site } else { at }, detail)
            })
            .collect()
    }

    pub fn field_default(&self, site: q::Site, env: EnvironmentId, ty: TermId) -> Result<TermId, Diagnostic> {
        self.execute(site, q::Reference {
            site,
            environment: self.env(env),
            mode: q::ReferenceMode::FieldDefault(self.term(ty)),
            effects: false,
        })
    }

    pub fn default_argument(&self, site: q::Site, env: EnvironmentId, formal: SymbolId) -> Result<TermId, Diagnostic> {
        self.execute(site, q::Reference {
            site,
            environment: self.env(env),
            mode: q::ReferenceMode::DefaultArgument(self.sym(formal)),
            effects: false,
        })
    }

    pub fn condition_in(&self, site: q::Site, env: EnvironmentId) -> Result<TermId, Diagnostic> {
        self.execute(
            site,
            q::Reference {
                site,
                environment: self.env(env),
                mode: q::ReferenceMode::Condition,
                effects: false,
            },
        )
    }
    pub fn resolve_in(&self, site: q::Site, environment: EnvironmentId) -> Result<TermId, Diagnostic> {
        let key = q::Reference {
            site,
            environment: self.env(environment),
            mode: q::ReferenceMode::Entry,
            effects: true,
        };
        self.execute(site, key)
    }
    /// Direct executable members obey the same visibility and cache identity
    /// as a member in a type or value reference.
    pub fn member_in(
        &self,
        receiver: TermId,
        site: q::Site,
        env: EnvironmentId,
        name: &str,
    ) -> Result<TermId, Diagnostic> {
        self.member_with_alias(receiver, site, env, name)
            .map(|(term, _)| term)
    }

    // Path aliases forward a value without wrapping the returned term.
    // Keep their declaration alongside the same fully qualified member key.
    pub(crate) fn retain_member_alias(&self, key: q::Member, alias: SymbolId) {
        if self.checks_library() {
            self.ids.borrow_mut().member_aliases.insert(key, alias);
        }
    }
    pub(crate) fn member_alias(&self, key: q::Member) -> Option<SymbolId> {
        self.ids.borrow().member_aliases.get(&key).copied()
    }
    pub fn member_with_alias(
        &self,
        receiver: TermId,
        site: q::Site,
        env: EnvironmentId,
        name: &str,
    ) -> Result<(TermId, Option<SymbolId>), Diagnostic> {
        let key = q::Member {
            receiver: self.term(self.unalias(receiver)),
            name: self.name(name),
            scope: self.scope_id(self.loc(site).scope),
            requester: self.env(env),
            inherited_from: None,
            probe: false,
            effects: true,
        };
        let term = self.execute(site, key)?;
        Ok((term, self.member_alias(key)))
    }
    pub fn apply_in(
        &self,
        receiver: TermId,
        site: q::Site,
        environment: EnvironmentId,
    ) -> Result<TermId, Diagnostic> {
        let key = q::Apply {
            receiver: self.term(self.unalias(receiver)),
            site,
            environment: self.env(environment),
            formed: None,
            effects: true,
        };
        self.execute(site, key)
    }
    fn execute<Q: q::Query<Outcome = q::Outcome<q::Term>>>(
        &self,
        site: q::Site,
        key: Q,
    ) -> Result<TermId, Diagnostic> {
        let answer = self.run_query(key).ok_or((FaultKind::Internal, site, Detail::Plain))?;
        match self.decode(&answer) {
            Ok(f) => Ok(f.term),
            Err(Stop::Pending(_)) => Err((FaultKind::SchedulerUnsupported, site, Detail::Plain)),
            Err(Stop::Failed(f)) => {
                let (kind, at, detail) = self.diagnostic(&f.reported);
                Err((kind, if at.0 == 0 { site } else { at }, detail))
            }
        }
    }
}
