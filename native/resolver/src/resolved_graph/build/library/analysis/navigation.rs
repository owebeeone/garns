//! Resolve single-path query projections in the requester's lexical context.
//! Publication order and the set of previously checked worlds play no role.
use super::*;
use crate::declarations::model::ScopeId;
use crate::declarations::references::{Step, spine};

type Selected = (SymbolId, EnvironmentId);

pub(super) struct Candidate {
    pub(super) source: Selected,
    field: SymbolId,
}

impl<'a> Library<'a> {
    pub(super) fn resource_record(&mut self, (id, env): Selected) -> Option<Selected> {
        let sym = self.session.core.symbol(id);
        let ty = sym.declaration()?.declared_type?;
        let term = self.session.resolve_scheduled(ty, sym.scope, env).ok()?;
        self.row(term, env)
    }

    pub(in crate::resolved_graph::build::library) fn endpoint(
        &self,
        mut term: TermId,
        env: EnvironmentId,
        mut identity: bool,
    ) -> Option<Selected> {
        loop {
            term = self.session.store.unalias(term);
            let Term::Application {
                family, arguments, ..
            } = *self.session.store.term(term)
            else {
                break;
            };
            let (family, _) = self.row(family, env)?;
            if Some(family) == self.session.core.intrinsic("identity") {
                identity = true;
            } else if Some(family) != self.session.core.intrinsic("optional") {
                break;
            }
            term = self.session.store.elements(arguments).next()?;
        }
        let (id, bound) = self.row(term, env)?;
        let target = self.session.core.symbol(id);
        (identity && target.kind() == Kind::Target && !target.is_keyless_resource())
            .then_some((id, bound))
    }

    fn provider_members(
        &mut self,
        at: ScopeId,
        frame: EnvironmentId,
        lexical: bool,
    ) -> (Vec<(SymbolId, bool)>, Vec<TermId>) {
        let mut shared = Vec::new();
        // Inherited names are looked up through the derived receiver.
        // The scheduler supplies the captured base environment and checks
        // overrides and protected access against the actual requester.
        let mut names = self
            .session
            .core
            .names(at)
            .iter()
            .map(|(_, s)| (s, false))
            .collect::<Vec<_>>();
        let mut bases = vec![(at, frame)];
        let mut visited = HashSet::new();
        while let Some((members, bound)) = bases.pop() {
            let ScopeRole::Owned(owner) = self.session.core.scope(members).role else {
                continue;
            };
            let definition = self.session.core.symbol(owner);
            if !matches!(definition.kind(), Kind::Module | Kind::World) || !visited.insert(owner) {
                continue;
            }
            let Some(node) = definition.origin.node() else {
                continue;
            };
            let g = self.session.core.grammar();
            // An unnamed shared clause has no entry in the name table.
            // Authorize the edge at the caller, resolve it in its authoring
            // frame and keep the shared creation's own identity.
            let body = g.first(node, "module_body").unwrap_or(node);
            for clause in g.named(body, "shared_inherit") {
                if g.first(clause, "name").is_some() {
                    continue;
                }
                let visible = match g.first(clause, "visibility").and_then(first_text) {
                    Some("public") => true,
                    Some("protected") => lexical,
                    _ => lexical && members == at,
                };
                if visible
                    && let Some(path) = g.first(clause, "path")
                    && let Ok(value) = self.session.resolve_scheduled(path, members, bound)
                {
                    shared.push(value);
                }
            }
            for spec in g.named(node, "base_spec") {
                let Some(base) = g.first(spec, "type_ref") else {
                    continue;
                };
                let Ok(t) = self.session.resolve_scheduled(base, members, bound) else {
                    continue;
                };
                let t = self.session.store.unalias(t);
                let Some((parent, outer)) = context(&mut self.session, t) else {
                    continue;
                };
                let Some(scope) = self.session.core.symbol(parent).members() else {
                    continue;
                };
                bases.push((scope, outer));
                names.extend(
                    self.session
                        .core
                        .names(scope)
                        .iter()
                        .map(|(_, s)| (s, true)),
                );
            }
        }
        (names, shared)
    }

    // Walk visible selections, never all module definitions. Package member
    // tables contain exports only. Use the scheduler for component access.
    fn visible_resources(
        &mut self,
        scope: ScopeId,
        env: EnvironmentId,
        site: &'a Value,
        contract: Option<(ScopeId, TermId)>,
    ) -> Vec<Selected> {
        let mut todo = VecDeque::new();
        let mut cursor = Some(scope);
        if let Some((members, surface)) = contract {
            // Inspect only exported providers of the formal. Other creations
            // of the same module in the caller are distinct instances.
            todo.push_back((members, self.session.store.empty_environment(), Some(surface), 0usize));
            cursor = None;
        }
        while let Some(at) = cursor {
            cursor = self.session.core.scope(at).parent;
            todo.push_back((at, env, None, 0usize));
        }
        let mut seen = HashSet::new();
        let mut results = vec![];
        while let Some((at, frame, receiver, depth)) = todo.pop_front() {
            if !seen.insert((at, frame)) || depth > self.limit {
                continue;
            }
            let (names, mut selections) = self.provider_members(at, frame, receiver.is_none());
            for (child, inherited) in names {
                let s = self.session.core.symbol(child);
                match s.kind() {
                    Kind::Package => {
                        if let Some(exports) = s.members() {
                            todo.push_back((
                                exports,
                                self.session.store.empty_environment(),
                                None,
                                depth,
                            ));
                        }
                        continue;
                    }
                    Kind::Target
                    | Kind::Instance
                    | Kind::NameAlias
                    | Kind::Shared
                    | Kind::Parameter => {}
                    _ => continue,
                }
                let value = if let Some(parent) = receiver {
                    let name = s.name.clone();
                    self.session
                        .executable_member(parent, site, scope, env, &name)
                        .ok()
                } else if inherited {
                    let name = s.name.clone();
                    let Some(instance) = self.session.store.environment_instance(frame) else {
                        if s.kind() == Kind::Target {
                            results.push((child, self.session.store.empty_environment()));
                        }
                        continue;
                    };
                    let Some(definition) = self.session.published_component(instance) else {
                        continue;
                    };
                    let parent = self.session.store.intern(Term::Component {
                        instance,
                        definition,
                    });
                    self.session
                        .executable_member(parent, site, scope, env, &name)
                        .ok()
                } else if s.kind() == Kind::Target {
                    let bound = self.session.declaration_environment(child, frame);
                    results.push((child, bound));
                    continue;
                } else if s.kind() == Kind::Parameter {
                    self.session.store.binding(frame, child)
                } else {
                    let Some(node) = s.origin.node() else {
                        continue;
                    };
                    let g = self.session.core.grammar();
                    let expr = if s.kind() == Kind::Instance {
                        g.first(node, "name")
                    } else {
                        after_token(node, "=").or_else(|| g.first(node, "path"))
                    };
                    let Some(expr) = expr else { continue };
                    self.session.resolve_scheduled(expr, s.scope, frame).ok()
                };
                selections.extend(value);
            }
            for value in selections {
                let value = self.session.store.unalias(value);
                if let Term::Component { .. } = self.session.store.term(value) {
                    if let Some((owner, bound)) = context(&mut self.session, value)
                        && self.session.core.symbol(owner).kind() == Kind::Module
                        && let Some(members) = self.session.core.symbol(owner).members()
                    {
                        todo.push_back((members, bound, Some(value), depth + 1));
                    }
                } else if let Some((source, bound)) = self.row(value, frame)
                    && self.session.core.symbol(source).kind() == Kind::Target
                {
                    results.push((source, bound));
                }
            }
        }
        results
    }

    pub(super) fn inverse_matches(
        &mut self,
        target: Selected,
        name: &str,
        scope: ScopeId,
        env: EnvironmentId,
        site: &'a Value,
        contract: Option<(ScopeId, TermId)>,
    ) -> Vec<Candidate> {
        let mut matches = Vec::new();
        let mut seen = HashSet::new();
        for source in self.visible_resources(scope, env, site, contract) {
            if self.session.core.symbol(source.0).is_keyless_resource() || !seen.insert(source) {
                continue;
            }
            let Some((record, frame)) = self.resource_record(source) else {
                continue;
            };
            let Some(members) = self.session.core.symbol(record).members() else {
                continue;
            };
            let fields: Vec<_> = self
                .session
                .core
                .names(members)
                .iter()
                .map(|(_, id)| id)
                .collect();
            for field in fields {
                let s = self.session.core.symbol(field);
                if s.kind() != Kind::Field {
                    continue;
                }
                let Some(node) = s.origin.node() else {
                    continue;
                };
                let g = self.session.core.grammar();
                let block = g.first(node, "field_block").unwrap_or(node);
                if !g.named(block, "field_modifier").any(|m| {
                    first_text(m) == Some("inverse")
                        && descendant_tokens(m)
                            .skip(1)
                            .map(|t| t.text.as_str())
                            .eq([name])
                }) {
                    continue;
                }
                let Some(ty) = s.declaration().and_then(|d| d.declared_type) else {
                    continue;
                };
                let Ok(term) = self.session.resolve_scheduled(ty, s.scope, frame) else {
                    continue;
                };
                if self.endpoint(term, frame, g.is(node, "relationship_decl")) == Some(target) {
                    matches.push(Candidate { source, field });
                }
            }
        }
        matches
    }

    pub(in crate::resolved_graph::build::library) fn navigation(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        scope: ScopeId,
        site: &'a Value,
    ) -> bool {
        let g = self.session.core.grammar();
        let Ok(Some(path)) = spine(g, site) else {
            return false;
        };
        let Some((Step::Member { at, name }, prefix)) = path.steps.split_last() else {
            return false;
        };
        let Some(root) = path.name else { return false };
        let param = self
            .session
            .core
            .symbol(id)
            .origin
            .node()
            .and_then(|n| g.first(n, "parameters"))
            .and_then(|p| {
                g.named(p, "parameter")
                    .find(|p| first_text(p) == Some(root))
            });
        let mut contract = None;
        let target = if let Some(p) = param {
            if !prefix.is_empty() {
                return false;
            }
            let Some(ty) = after_token(p, ":") else {
                return false;
            };
            let Ok(term) =
                self.session
                    .resolve_scheduled(ty, self.session.core.symbol(id).scope, env)
            else {
                return false;
            };
            if !self.selected
                && self.session.store.contains_dependent(term)
                && let Some(member) = self.query_identity_target(term)
            {
                // A symbolic read can be proved from its component contract.
                // Concrete visits repeat normal lookup in the actual frame.
                if let Some((_, target, module, surface)) = self.query_contract_relation(member, env)
                    && self.session.core.symbol(target.0).kind() == Kind::Target
                    && !self.session.core.symbol(target.0).is_keyless_resource()
                    && let Some(members) = self.session.core.symbol(module).members()
                {
                    contract = Some((members, surface));
                    Some(target)
                } else {
                    let note = self.session.core.note(id);
                    self.obligation(
                        id, site, "selection", Some((*name).into()), &json!({"file":note.file}),
                    );
                    return true;
                }
            } else {
                self.endpoint(term, env, false)
            }
        } else {
            let Ok(mut term) = self.session.resolve_scheduled(path.root, scope, env) else {
                return false;
            };
            for part in prefix {
                let Step::Member { at, name } = part else {
                    return false;
                };
                let Ok(next) = self.session.executable_member(term, at, scope, env, name) else {
                    return false;
                };
                term = next;
            }
            self.row(term, env)
                .filter(|(s, _)| self.session.core.symbol(*s).kind() == Kind::Target)
        };
        let Some(target) = target else { return false };
        // A typed identity can be the endpoint of incoming fields
        // even when the resource has no row of its own.
        let direct = self
            .resource_record(target)
            .and_then(|(record, _)| self.session.core.symbol(record).members())
            .and_then(|m| self.session.core.names(m).get(name))
            .filter(|&s| self.session.core.symbol(s).kind() == Kind::Field);
        let (source, field, inverse) = if let Some(field) = direct {
            (target, field, false)
        } else {
            let matches = self.inverse_matches(target, name, scope, env, at, contract);
            match matches.as_slice() {
                [] => {
                    self.fail(
                        id,
                        at,
                        "E_MEMBER",
                        &format!("resource has no member {name}"),
                    );
                    return true;
                }
                [one] => (one.source, one.field, true),
                _ => {
                    let (line, column) = position(at);
                    let mut related = vec![];
                    for item in matches {
                        let mut note = self.session.core.note(item.field);
                        note.declaration = format!(
                            "{}.{}",
                            self.session.core.symbol(item.source.0).name,
                            note.declaration
                        );
                        related.push(note);
                        for creator in self.sites(item.source.1) {
                            related.push(self.session.core.note(creator));
                        }
                    }
                    related.reverse();
                    self.record(
                        id,
                        Diagnostic {
                            code: "E_INVERSE_AMBIGUOUS",
                            message: format!("multiple declared inverse ends named {name}"),
                            file: self.session.core.note(id).file,
                            line,
                            column,
                            related,
                            source_node: None,
                            cycle_origin: None,
                        },
                    );
                    return true;
                }
            }
        };
        self.dependency(id,env,source,"selection");
        if self.selected {
            let mut at = site;
            while !g.is(at, "path") && nodes(at).count() == 1 {
                at = nodes(at).next().unwrap();
            }
            let key = (id, env, std::ptr::from_ref(at) as usize);
            self.retained.references.insert(key, source);
            self.retained.projections.insert(key, (field, inverse));
            let term = self.session.store.intern(Term::Bound {
                symbol: source.0,
                environment: source.1,
                category: Category::Target,
            });
            // Direct fields read the receiver. An inverse reads its named suffix.
            let use_site = if inverse {
                super::references::access_position(at)
            } else if let Some(Step::Member { at, .. }) = prefix.last() {
                position(at)
            } else {
                position(path.root)
            };
            self.observations
                .push(("selection".to_owned(), term, use_site));
        }
        true
    }
}
