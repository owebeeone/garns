//! Project completed observations only. Never ask the scheduler for another answer.
use super::*;

#[derive(Default)]
pub(in crate::resolved_graph::build::library) struct Results {
    reads: Vec<Json>,
    index: BTreeMap<String, usize>,
    views: BTreeMap<String, Vec<String>>,
    pub(in crate::resolved_graph::build::library) external: Vec<Json>,
    relations: Vec<Json>,
    applications: BTreeSet<String>,
}

fn key(row: &Json) -> String {
    row["reference_id"].as_str().unwrap().to_owned()
}

impl Library<'_> {
    pub(in crate::resolved_graph::build::library) fn start_read(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) {
        let read = self.selection(id, env);
        let concrete = self.concrete(id, env);
        if !self.results.index.contains_key(&key(&read)) {
            self.results
                .index
                .insert(key(&read), self.results.reads.len());
            self.results.reads.push(json!({"read":read,"direct_dependencies":[],"asserted_dependencies":[],"fully_instantiated":concrete}));
        }
    }

    pub(super) fn concrete(&self, id: SymbolId, env: EnvironmentId) -> bool {
        let mut owner = id;
        let mut concrete = true;
        loop {
            let symbol = self.session.core.symbol(owner);
            for &formal in &symbol.formals {
                concrete &= self
                    .session
                    .store
                    .binding(env, formal)
                    .is_some_and(|t| !self.session.store.contains_dependent(t));
            }
            let ScopeRole::Owned(parent) = self.session.core.scope(symbol.scope).role else {
                break;
            };
            owner = parent;
        }
        concrete
    }

    pub(in crate::resolved_graph::build::library) fn dependency(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        (dep, bound): (SymbolId, EnvironmentId),
        role: &str,
    ) {
        let kind = self.session.core.symbol(dep).kind();
        if !matches!(kind, Kind::View | Kind::Source | Kind::Target)
            && !(kind == Kind::Host && role == "provider")
        {
            return;
        }
        let read = self.selection(id, env);
        let Some(&idx) = self.results.index.get(&key(&read)) else {
            return;
        };
        if role == "selection"
            && matches!(kind, Kind::Source | Kind::View)
            && self.session.core.symbol(id).kind() == Kind::Question
            && self.concrete(id, env)
        {
            self.check_live_bound(id);
        }
        let relation = self.selection(dep, bound);
        let field = if role == "depends" {
            "asserted_dependencies"
        } else {
            "direct_dependencies"
        };
        let list = self.results.reads[idx][field].as_array_mut().unwrap();
        if !list.contains(&relation) {
            list.push(relation);
        }
    }

    pub(super) fn view_input(&mut self, origin: &Json, dep: SymbolId, bound: EnvironmentId) {
        let target = key(&self.selection(dep, bound));
        let inputs = self.results.views.entry(key(origin)).or_default();
        if !inputs.contains(&target) {
            inputs.push(target);
        }
    }

    pub(in crate::resolved_graph::build::library) fn checked_relation(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        t: TermId,
    ) {
        let relation = self.selection(id, env);
        let row_type = self.references.term(t);
        let keys = self.relation_keys(self.session.core.symbol(id).origin.node().unwrap());
        self.results
            .relations
            .push(json!({"relation":relation,"row_type":row_type,"keys":keys}));
    }

    fn declaration_site(&self, id: SymbolId) -> Json {
        let note = self.session.core.note(id);
        let s = self.session.core.symbol(id);
        json!({"id":id.index(),"file":note.file,"line":note.line,"column":note.column,"name":s.name,"kind":s.kind().as_str()})
    }

    pub(in crate::resolved_graph::build::library) fn receivers(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &Value,
    ) {
        let mut todo = vec![site];
        while let Some(part) = todo.pop() {
            if let Some(t) = self.session.published_receiver(part, env)
                && let Some((owner, bound)) = self.session.published_application(t)
            {
                let (line, column) = position(part);
                self.application_result(t,owner,bound,json!({"file":self.session.core.note(id).file,"line":line,"column":column,"owner":id.index(),"role":"receiver"}));
            }
            if let Some((app, _)) = self.session.published_concept(part, env)
                && let Some((owner, bound)) = self.session.published_application(app)
            {
                let (line, column) = position(part);
                self.application_result(app,owner,bound,json!({"file":self.session.core.note(id).file,"line":line,"column":column,"owner":id.index(),"role":"concept"}));
            }
            todo.extend(nodes(part));
        }
    }

    fn actuals(&mut self, id: SymbolId, env: EnvironmentId) -> Vec<Json> {
        self.session.core.symbol(id).formals.clone().iter().filter_map(|&formal|{
            let t=self.session.store.binding(env,formal)?;
            let mut value=self.describe(t,0,&mut HashSet::new());
            if let Some(c)=self.session.constant_value(t) {
                value["constant"]=constant(c);
            }
            let reference=self.references.term(t);
            Some(json!({"formal":formal.index(),"name":self.session.core.symbol(formal).name,"value":value,"selection":reference}))
        }).collect()
    }

    pub(in crate::resolved_graph::build::library) fn application_result(
        &mut self,
        t: TermId,
        owner: SymbolId,
        bound: EnvironmentId,
        mut row: Json,
    ) {
        let app = match *self.session.store.term(t) {
            Term::Component {
                definition,
                instance,
            } => {
                // Both consumers can reach the same creation through different paths.
                let creation = self.session.store.instance_key(instance).creation;
                if let Some(site) = self.session.store.creation_sites(creation).next() {
                    let note = self.session.core.note(site);
                    row = json!({"file":note.file,"line":note.line,"column":note.column,"owner":site.index(),"role":"create"});
                }
                definition
            }
            _ => t,
        };
        let Term::Application { family, .. } = *self.session.store.term(app) else {
            return;
        };
        let Term::Family { symbol, .. } =
            *self.session.store.term(self.session.store.unalias(family))
        else {
            return;
        };
        // Receivers and components can both hide a selected argument.
        // The iterative walk owns all descendants, including nested packs.
        if row["role"] != "argument"
            && let Term::Application { arguments, .. } = *self.session.store.term(app)
        {
            let mut todo: Vec<_> = self.session.store.elements(arguments).rev().collect();
            let mut seen = HashSet::new();
            while let Some(term) = todo.pop() {
                let term = self.session.store.unalias(term);
                if !seen.insert(term) {
                    continue;
                }
                match *self.session.store.term(term) {
                    Term::Pack(pack) => todo.extend(self.session.store.elements(pack).rev()),
                    Term::Application { arguments, .. } => {
                        todo.extend(self.session.store.elements(arguments).rev());
                        if let Some((nested, frame)) = self.session.published_application(term) {
                            let mut nested_site = row.clone();
                            nested_site["role"] = json!("argument");
                            self.application_result(term, nested, frame, nested_site);
                        }
                    }
                    _ => {}
                }
            }
        }
        let primary = self
            .session
            .published_application_environment(app)
            .unwrap_or(bound);
        row["family"] = self.declaration_site(symbol);
        row["selected"] = self.declaration_site(owner);
        row["primary_bindings"] = Json::Array(self.actuals(symbol, primary));
        row["bindings"] = Json::Array(self.actuals(owner, bound));
        row["result"] = self.selection(owner, bound);
        if self.results.applications.insert(row.to_string()) {
            self.applications.push(row);
        }
    }

    pub(in crate::resolved_graph::build::library) fn finish_report(&mut self, report: &mut Json) {
        report["schema"] = json!("garns.frontend.v2");
        if !self.selected {
            report["relation_checks"] = Json::Array(std::mem::take(&mut self.results.relations));
            report["external_bindings"] = Json::Array(std::mem::take(&mut self.results.external));
        }
        report["template_applications"] = Json::Array(std::mem::take(&mut self.applications));
        let mut reads = std::mem::take(&mut self.results.reads);
        for read in &mut reads {
            let mut seen = BTreeSet::new();
            let mut todo: VecDeque<_> = read["direct_dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .map(key)
                .collect();
            let mut closure = vec![];
            while let Some(handle) = todo.pop_front() {
                if !seen.insert(handle.clone()) {
                    continue;
                }
                if let Some(inputs) = self.results.views.get(&handle) {
                    todo.extend(inputs.iter().cloned());
                }
                if let Some(&(id, env)) = self.references.selections.borrow().get(&handle) {
                    if !self.concrete(id, env) {
                        read["fully_instantiated"] = json!(false);
                    }
                }
                closure.push(json!({"reference_id":handle}));
            }
            if closure.is_empty() {
                read["fully_instantiated"] = json!(false);
            }
            read["dependency_closure"] = Json::Array(closure);
        }
        report["read_dependencies"] = Json::Array(reads);
        self.publish_references(report);
    }
}
