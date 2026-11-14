//! Source structural naming identity; scheduler arena IDs never enter digests.
use super::*;
use crate::templates::Term;

/// Compact observation DAG. These keys are session-local links only; the
/// application consumer hashes source structural facts, never these handles.
#[derive(Default)]
pub(super) struct Facts {
    lookup: HashMap<(TermId, Option<EnvironmentId>, Option<TermId>), String>,
    pub(super) nodes: BTreeMap<String, Json>,
}

impl State<'_, '_> {
    fn naming_uid(&self, symbol: SymbolId) -> String {
        let view = self.session.core.symbol(symbol);
        let offset = match view.origin.node() {
            Some(Value::Tree(node)) => node.span.map(|span| span.start.offset).unwrap_or(0),
            Some(Value::Token(token)) => token.span.start.offset,
            None => 0,
        };
        format!(
            "{}:{offset}:{}:{}",
            self.session.core.note(symbol).file,
            view.kind().as_str(),
            view.name
        )
    }

    pub(super) fn naming_instance(&self, env: EnvironmentId) -> Vec<String> {
        let Some(instance) = self.session.store.environment_instance(env) else {
            return vec![];
        };
        let creation = self.session.store.instance_key(instance).creation;
        let mut sites = self
            .session
            .store
            .creation_sites(creation)
            .map(|site| self.naming_uid(site))
            .collect::<Vec<_>>();
        sites.reverse();
        sites
    }

    /// `identity Type` declares the implicit key field. Its source owner/type
    /// has already passed native resource checking; there is no authored field
    /// declaration for the ordinary member scheduler to look up.
    pub(super) fn naming_synthetic_key(
        &mut self,
        target: TermId,
        env: EnvironmentId,
        identity: &Value,
        path: &[String],
        owner: &str,
        objects: &mut HashMap<String, Json>,
        paths: &mut BTreeMap<String, String>,
        facts: &mut Facts,
    ) {
        let parent = self.naming_portable(target, Some(env), None, facts);
        let offset = match identity {
            Value::Tree(node) => node.span.map(|span| span.start.offset).unwrap_or(0),
            Value::Token(token) => token.span.start.offset,
        };
        let symbol = self.context(target).unwrap().0;
        let mut field = facts.nodes[&parent].clone();
        field["declaration"] = json!(format!(
            "{}:{offset}:field:key",
            self.session.core.note(symbol).file
        ));
        field["name"] = json!("key");
        field["kind"] = json!("field");
        field["arguments"] = json!([]);
        field["role_owner"] = json!(parent);
        let fact = format!("implicit-key:{parent}");
        facts.nodes.insert(fact.clone(), field);
        let key = format!("field:{owner}:key");
        let text = path.join(".");
        paths.insert(text.clone(), key.clone());
        objects.insert(key.clone(), json!({"key":key,"path":text,"kind":"field","owner":owner,"selection":null,"portable_selection":fact}));
    }

    fn naming_argument_note(
        &self,
        formal: SymbolId,
        argument: crate::templates::uses::UseId,
    ) -> Option<Json> {
        let template = match self
            .session
            .core
            .scope(self.session.core.symbol(formal).scope)
            .role
        {
            crate::declarations::model::ScopeRole::Owned(owner) => {
                self.session.core.symbol(owner).name.as_str()
            }
            _ => return None,
        };
        let origin = self
            .session
            .uses
            .origin(self.session.uses.get(argument).site);
        Some(
            json!({"file":origin.file,"line":origin.line,"argument":format!("argument {template}.{}",self.session.core.symbol(formal).name)}),
        )
    }

    fn naming_prior_argument_notes(&self, argument: crate::templates::uses::UseId) -> Vec<Json> {
        let mut chain = Vec::new();
        let mut seen = HashSet::new();
        let mut current = self.session.uses.source_base(argument);
        while let Some(argument) = current {
            if !seen.insert(argument) {
                break;
            }
            chain.push(argument);
            current = self.session.uses.source_base(argument);
        }
        chain.reverse();
        let mut notes = Vec::new();
        for ancestor in chain {
            for event in self.session.source_application_events() {
                for &(formal, bound) in &event.bindings {
                    if bound == ancestor {
                        if let Some(note) = self.naming_argument_note(formal, bound) {
                            if !notes.contains(&note) {
                                notes.push(note);
                            }
                        }
                    }
                }
            }
        }
        notes
    }

    pub(super) fn naming_binding_notes(&self, component: TermId, formal: SymbolId) -> Vec<Json> {
        let Term::Component {
            instance,
            definition,
        } = *self
            .session
            .store
            .term(self.session.store.unalias(component))
        else {
            return Vec::new();
        };
        let key = self.session.store.instance_key(instance);
        let Some(creation) = self.session.store.creation_sites(key.creation).next() else {
            return Vec::new();
        };
        let Some(at) = self.session.core.symbol(creation).origin.node() else {
            return Vec::new();
        };
        let span = match at {
            Value::Tree(node) => node.span,
            Value::Token(token) => Some(token.span),
        };
        let Some(span) = span else {
            return Vec::new();
        };
        let file = self.session.core.note(creation).file;
        let mut notes = Vec::new();
        for event in self.session.source_application_events() {
            if event.application != Some(self.session.store.unalias(definition))
                || self.session.store.environment_instance(event.environment) != key.role_owner
            {
                continue;
            }
            let Some((source, scope)) = self.session.report_source_site(event.site) else {
                continue;
            };
            let offset = match source {
                Value::Tree(node) => node.span.map(|span| span.start.offset),
                Value::Token(token) => Some(token.span.start.offset),
            };
            if self.session.core.scope_file(scope) != file
                || !offset
                    .is_some_and(|offset| span.start.offset <= offset && offset < span.end.offset)
            {
                continue;
            }
            for &(bound, argument) in &event.bindings {
                if bound == formal {
                    for note in self
                        .naming_prior_argument_notes(argument)
                        .into_iter()
                        .chain(self.naming_argument_note(formal, argument))
                    {
                        if !notes.contains(&note) {
                            notes.push(note);
                        }
                    }
                }
            }
        }
        notes
    }

    pub(super) fn naming_portable(
        &mut self,
        term: TermId,
        inherited: Option<EnvironmentId>,
        owner: Option<TermId>,
        facts: &mut Facts,
    ) -> String {
        let term = self.session.store.unalias(term);
        let signature = (
            term,
            inherited,
            owner.map(|owner| self.session.store.unalias(owner)),
        );
        if let Some(id) = facts.lookup.get(&signature) {
            return id.clone();
        }
        let id = format!("naming-fact-{}", facts.nodes.len());
        facts.lookup.insert(signature, id.clone());
        facts.nodes.insert(id.clone(), Json::Null);
        let context = self.context(term);
        let Some((symbol, selected_env)) = context else {
            if let Some(value) = self.session.constant_value(term) {
                facts
                    .nodes
                    .insert(id.clone(), json!({"constant":constant(value)}));
                return id;
            }
            // Fail closed instead of hashing an allocation-dependent debug ID.
            facts.nodes.insert(id.clone(), json!({"unsupported":"selected naming argument has no structural declaration identity"}));
            return id;
        };
        let env = if selected_env == self.session.store.empty_environment() {
            inherited.unwrap_or(selected_env)
        } else {
            selected_env
        };
        let instance = self.naming_instance(inherited.unwrap_or(env));
        let surface = matches!(self.session.store.term(term), Term::Surface(_));
        let mut result = json!({"declaration":self.naming_uid(symbol),"name":self.session.core.symbol(symbol).name,
            "kind":self.session.core.symbol(symbol).kind().as_str(),"instance":instance,"surface":surface,"provenance":[]});
        let mut arguments = Vec::new();
        let mut source = term;
        loop {
            match *self.session.store.term(source) {
                Term::Component { definition, .. } => {
                    source = self.session.store.unalias(definition)
                }
                Term::Declared { reference, .. } => source = self.session.store.unalias(reference),
                Term::Surface(inner) => source = self.session.store.unalias(inner),
                Term::Application {
                    arguments: args, ..
                } => {
                    let actuals = self.session.store.elements(args).collect::<Vec<_>>();
                    for actual in actuals {
                        arguments.push(self.naming_portable(actual, None, None, facts));
                    }
                    break;
                }
                _ => {
                    break;
                }
            }
        }
        let mut formals = self
            .session
            .core
            .symbol(symbol)
            .formals
            .iter()
            .copied()
            .collect::<HashSet<_>>();
        let mut scope = Some(self.session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let view = self.session.core.scope(current);
            if let crate::declarations::model::ScopeRole::Owned(owner) = view.role {
                formals.extend(self.session.core.symbol(owner).formals.iter().copied());
            }
            scope = view.parent;
        }
        let mut bindings = serde_json::Map::new();
        for (formal, actual) in self
            .report_bindings(env)
            .into_iter()
            .filter(|(formal, _)| formals.contains(formal))
        {
            bindings.insert(
                self.naming_uid(formal),
                json!(self.naming_portable(actual, None, None, facts)),
            );
        }
        result["arguments"] = json!(arguments);
        result["bindings"] = Json::Object(bindings);
        result["role_owner"] = owner
            .map(|owner| json!(self.naming_portable(owner, None, None, facts)))
            .unwrap_or(Json::Null);
        facts.nodes.insert(id.clone(), result);
        id
    }
}

fn constant(value: &garns_values::Constant) -> Json {
    use garns_values::Constant;
    match value {
        Constant::Text(value) => json!({"kind":"string","value":value.as_str()}),
        Constant::Integer(value) => json!({"kind":"integer","value":format!("{value:x}")}),
        Constant::Boolean(value) => json!({"kind":"boolean","value":value}),
        Constant::List(value) => {
            json!({"kind":"list","element":{"lists":value.element().lists,"scalar":format!("{:?}",value.element().scalar)},"items":value.items().iter().map(constant).collect::<Vec<_>>()})
        }
    }
}
