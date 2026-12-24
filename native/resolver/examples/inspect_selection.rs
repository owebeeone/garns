//! Repository-only inventory probe. Never linked into the application API.
//! All handles are local to one batch. Use the selected receiver for lookup,
//! including when a member name originated in a base.
use garns_engine::db::Db;
use garns_kernel::{EnvironmentId, Term, TermId};
use garns_resolver::{
    cst::after_token,
    declarations::{
        Core,
        kinds::Kind,
        model::{Id, SymbolId},
    },
    resolved_graph::ApplicationDocuments,
};
use garns_syntax::Parser;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs, io,
};
type Result<T> = std::result::Result<T, String>;
const LIMIT: usize = 100_000;

struct Inspection<'a> {
    db: Option<Db<'a>>,
}
impl<'a> Inspection<'a> {
    fn db(&self) -> &Db<'a> {
        self.db.as_ref().unwrap()
    }
    fn binding(&mut self, t: TermId) -> Result<(SymbolId, EnvironmentId)> {
        let db = self.db();
        let t = db.unalias(t);
        match db.node(t) {
            Term::Component {
                definition,
                instance,
            } => {
                let (s, e) = self.binding(definition)?;
                Ok((s, self.db().store().component_environment(e, s, instance)))
            }
            Term::Declared {
                target,
                transparent: true,
                ..
            } => self.binding(target),
            Term::Bound {
                symbol,
                environment,
                ..
            } => Ok((symbol, environment)),
            Term::Nominal { symbol, .. } => Ok((symbol, db.empty())),
            Term::Application { .. } => {
                let frame = self.db.take().unwrap().suspend();
                let pair = frame.published_application(t);
                self.db = Some(frame.resume());
                pair.ok_or_else(|| format!("unselected application {t:?}"))
            }
            other => Err(format!("unbound receiver {other:?}")),
        }
    }
    fn member(&mut self, t: TermId, name: &str) -> Result<TermId> {
        let (s, e) = self.binding(t)?;
        let db = self.db();
        let sym = db.symbol(s);
        let site = db.site(
            sym.origin.node().ok_or("missing origin")?,
            sym.members().ok_or("no scope")?,
        );
        db.member_in(t, site, e, name)
            .map(|v| db.unalias(v))
            .map_err(|d| format!("{}.{}: {d:?}", sym.name, name))
    }
    fn names(&mut self, t: TermId, fields: bool) -> Result<BTreeSet<String>> {
        let mut names = BTreeSet::new();
        let mut pending = vec![t];
        let mut seen = HashSet::new();
        while let Some(v) = pending.pop() {
            let (s, e) = self.binding(v)?;
            if !seen.insert((s, e)) {
                continue;
            }
            if seen.len() > LIMIT {
                return Err("inheritance bound exceeded".into());
            }
            let db = self.db();
            let sym = db.symbol(s);
            let scope = sym.members().ok_or("missing declaration scope")?;
            for (name, id) in db.core.names(scope).iter() {
                let kind = db.symbol(id).kind();
                let wanted = if fields {
                    kind == Kind::Field
                } else {
                    matches!(
                        kind,
                        Kind::Instance | Kind::Shared | Kind::Target | Kind::Source | Kind::View
                    )
                };
                if wanted {
                    names.insert(name.to_owned());
                }
            }
            let node = sym.origin.node().ok_or("no declaration")?;
            for clause in db.g().named(node, "base_spec") {
                // Named bases are actual components. Resolve the qualifier on the
                // derived receiver instead of flattening its members into this scope.
                if let Some(alias) = db
                    .g()
                    .first(clause, "name")
                    .and_then(garns_resolver::cst::first_text)
                {
                    names.insert(alias.to_owned());
                    continue;
                }
                let at = db.g().first(clause, "type_ref").ok_or("invalid base")?;
                pending.push(
                    db.resolve_in(db.site(at, scope), e)
                        .map_err(|d| format!("base {d:?}"))?,
                );
            }
        }
        Ok(names)
    }
    fn resource(&mut self, t: TermId) -> Result<Value> {
        let (s, e) = self.binding(t)?;
        let db = self.db();
        let sym = db.symbol(s);
        if !matches!(sym.kind(), Kind::Target | Kind::Source | Kind::View) {
            return Err(format!("not resource {}", sym.name));
        }
        let instance = db
            .store()
            .environment_instance(e)
            .ok_or_else(|| format!("no owner {}", sym.name))?;
        Ok(
            json!({"declaration":s.index(),"owner":format!("{instance:?}"),"name":sym.name,"file":db.core.scope_file(sym.scope)}),
        )
    }
    fn reachable(&mut self, root: TermId) -> Result<Vec<Value>> {
        let mut pending = vec![root];
        let mut seen = HashSet::new();
        let mut result = vec![];
        while let Some(t) = pending.pop() {
            if !seen.insert(t) {
                continue;
            }
            if seen.len() > LIMIT {
                return Err("world selection bound exceeded".into());
            }
            let (id, env) = self.binding(t)?;
            if matches!(self.db().symbol(id).kind(), Kind::World | Kind::Module) {
                // Unnamed sharing clauses introduce no local symbol.
                let db = self.db();
                let x = db.symbol(id);
                let node = x.origin.node().unwrap();
                if let Some(body) = db.g().first(node, "module_body") {
                    for clause in db.g().named(body, "shared_inherit") {
                        if db.g().first(clause, "name").is_none() {
                            let path = db.g().first(clause, "path").ok_or("missing shared path")?;
                            let next = db
                                .resolve_in(db.site(path, x.members().unwrap()), env)
                                .map_err(|e| format!("shared edge {e:?}"))?;
                            pending.push(db.unalias(next));
                        }
                    }
                }
                for name in self.names(t, false)? {
                    pending.push(self.member(t, &name)?);
                }
            } else {
                result.push(self.resource(t)?);
            }
        }
        Ok(result)
    }
    fn references(&mut self, t: TermId) -> Result<Vec<Value>> {
        let mut result = vec![];
        let (s, e) = self.binding(t)?;
        let db = self.db();
        let sym = db.symbol(s);
        let Some(shape) = db.g().first(sym.origin.node().unwrap(), "type_ref") else {
            return Ok(result);
        };
        let row = db
            .resolve_in(db.site(shape, sym.scope), e)
            .map_err(|d| format!("{} row {d:?}", sym.name))?;
        self.field_references(row, &mut result)?;
        if self.db().symbol(s).kind() == Kind::Target {
            self.field_references(t, &mut result)?;
        }
        Ok(result)
    }
    fn field_references(&mut self, receiver: TermId, result: &mut Vec<Value>) -> Result<()> {
        for field in self.names(receiver, true)? {
            let f = self.member(receiver, &field)?;
            let (id, env) = self.binding(f)?;
            let db = self.db();
            let x = db.symbol(id);
            let at = x
                .declaration()
                .and_then(|a| a.declared_type)
                .ok_or_else(|| format!("missing type {field}"))?;
            let ty = db
                .resolve_in(db.site(at, x.scope), env)
                .map_err(|d| format!("{field}: {d:?}"))?;
            let relationship = db.g().is(
                x.origin.node().ok_or("missing field origin")?,
                "relationship_decl",
            );
            let mut todo = vec![ty];
            let mut targets = HashSet::new();
            let mut seen = HashSet::new();
            while let Some(v) = todo.pop() {
                let db = self.db();
                let v = db.unalias(v);
                if !seen.insert(v) {
                    continue;
                }
                match db.node(v) {
                    Term::Application {
                        family, arguments, ..
                    } => {
                        let args = {
                            let store = db.store();
                            (0..store.len(arguments))
                                .map(|i| store.element(arguments, i).unwrap())
                                .collect::<Vec<_>>()
                        };
                        let identity = db.core.intrinsic("identity");
                        if matches!(db.node(family),
                            Term::Family { symbol, .. } | Term::Nominal { symbol, .. }
                            if Some(symbol) == identity)
                        {
                            let [target] = args.as_slice() else {
                                return Err("bad identity".into());
                            };
                            targets.insert(db.unalias(*target));
                            continue;
                        }
                        todo.extend(args);
                    }
                    Term::Declared { target, .. } => todo.push(target),
                    Term::Bound { symbol, .. }
                        if relationship && db.symbol(symbol).kind() == Kind::Target =>
                    {
                        targets.insert(v);
                    }
                    _ => {}
                }
            }
            if relationship && targets.is_empty() {
                return Err(format!("unresolved relationship {field}"));
            }
            let mut references = BTreeMap::new();
            for target in targets {
                let resource = self.resource(target)?;
                let key = (
                    resource["declaration"].as_u64().unwrap(),
                    resource["owner"].as_str().unwrap().to_owned(),
                );
                references.insert(key, resource);
            }
            for target in references.into_values() {
                result.push(json!({"field":field,"target":target}));
            }
        }
        Ok(())
    }
}
#[derive(serde::Deserialize)]
struct Request {
    files: Vec<String>,
    paths: Vec<String>,
}
fn inspect(req: Request) -> Result<Value> {
    let parser = Parser::embedded().map_err(|e| e.to_string())?;
    let files = req
        .files
        .into_iter()
        .map(|path| {
            fs::read_to_string(&path)
                .map(|src| (path, src))
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut report = ApplicationDocuments::parse(&parser, &files)
        .map_err(|e| format!("{e:?}"))?
        .check(false, 128)
        .map_err(|e| format!("{e:?}"))?;
    report
        .as_object_mut()
        .ok_or("missing report")?
        .retain(|key, _| {
            matches!(
                key.as_str(),
                "passed" | "complete" | "diagnostics" | "dependent_obligations"
            )
        });
    if report["passed"] != true {
        return Ok(json!({"report":report}));
    }
    let docs = files
        .iter()
        .map(|(path, src)| {
            parser
                .parse(src)
                .map(|(tree, _)| (path.clone(), tree))
                .map_err(|_| path.clone())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut core = Core::new(&parser, &docs).map_err(|e| format!("{e:?}"))?;
    core.link_all();
    // Synthetic lookup nodes stay outside the authored Core. Their spans start
    // past every authored file so that no site can alias an authored query.
    let mut probes = " ".repeat(files.iter().map(|(_, s)| s.len()).max().unwrap_or(0) + 1);
    probes.push_str("module Lookup {");
    let requested: HashSet<_> = req
        .paths
        .iter()
        .filter_map(|p| p.split('.').next())
        .collect();
    let mut scopes = vec![];
    let mut containers = vec![];
    for (_, scope) in core.file_scopes() {
        containers.push((String::new(), scope));
        for (name, id) in core.names(scope).iter() {
            let symbol = core.symbol(id);
            if symbol.scope == scope
                && matches!(symbol.kind(), Kind::Build | Kind::Deployment)
                && symbol.formals.is_empty()
            {
                containers.push((
                    format!("{name}."),
                    symbol.members().ok_or("missing container scope")?,
                ));
            }
        }
    }
    for (prefix, scope) in containers {
        for (name, id) in core.names(scope).iter() {
            let kind = core.symbol(id).kind();
            if kind == Kind::Instance || (kind == Kind::NameAlias && requested.contains(name)) {
                probes.push_str(&format!(" type Lookup{} = {name}\n", scopes.len()));
                scopes.push((format!("{prefix}{name}"), scope, kind));
            }
        }
    }
    probes.push('}');
    let probe_docs = vec![(
        "/lookup.garns".to_owned(),
        parser.parse(&probes).map_err(|_| "lookup syntax")?.0,
    )];
    let probe = Core::new(&parser, &probe_docs).map_err(|e| format!("{e:?}"))?;
    let mut audit = Inspection {
        db: Some(Db::library(core, 128)?),
    };
    if !audit.db().validate_headers().is_empty() {
        return Err("invalid headers".into());
    }
    let mut roots = BTreeMap::new();
    let mut worlds = BTreeMap::new();
    let mut pending = vec![];
    let mut nodes = probe.symbols().filter(|(_, x)| x.kind() == Kind::Type);
    for (name, scope, kind) in scopes {
        let at = after_token(
            nodes
                .next()
                .ok_or("missing lookup")?
                .1
                .origin
                .node()
                .unwrap(),
            "=",
        )
        .unwrap();
        let db = audit.db();
        let t = db
            .resolve(db.site(at, scope))
            .map_err(|e| format!("root {name}: {e:?}"))?;
        pending.push((name, t, kind));
    }
    // A selected generic build or deployment supplies its own bindings.
    // Resolve each local creation on that instance, never on the open template.
    while let Some((name, t, kind)) = pending.pop() {
        if roots.len() > LIMIT {
            return Err("container selection bound exceeded".into());
        }
        let (s, _) = audit.binding(t)?;
        if roots
            .get(&name)
            .is_some_and(|set: &BTreeSet<TermId>| set.contains(&t))
        {
            continue;
        }
        let symbol = audit.db().symbol(s);
        if matches!(symbol.kind(), Kind::Build | Kind::Deployment) {
            let scope = symbol.members().ok_or("no selected scope")?;
            let children: Vec<_> = audit
                .db()
                .core
                .names(scope)
                .iter()
                .filter(|(_, id)| audit.db().symbol(*id).kind() == Kind::Instance)
                .map(|(n, _)| n.to_owned())
                .collect();
            for child in children {
                pending.push((
                    format!("{name}.{child}"),
                    audit.member(t, &child)?,
                    Kind::Instance,
                ));
            }
        }
        if kind == Kind::Instance && audit.db().symbol(s).kind() == Kind::World {
            if worlds.insert(name.clone(), audit.reachable(t)?).is_some() {
                return Err(format!("ambiguous world {name}"));
            }
        }
        roots.entry(name).or_insert_with(BTreeSet::new).insert(t);
    }
    let mut results = vec![];
    for path in req.paths {
        let mut choices = HashSet::new();
        for (prefix, candidates) in &roots {
            if path == *prefix {
                for &root in candidates {
                    let (symbol, _) = audit.binding(root)?;
                    if matches!(
                        audit.db().symbol(symbol).kind(),
                        Kind::Target | Kind::Source | Kind::View
                    ) {
                        choices.insert(audit.db().unalias(root));
                    }
                }
                continue;
            }
            let Some(tail) = path
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_prefix('.'))
            else {
                continue;
            };
            let steps = tail.split('.');
            for &root in candidates {
                if let Ok(t) = steps.clone().try_fold(root, |v, n| audit.member(v, n)) {
                    choices.insert(t);
                }
            }
        }
        let evidence = if choices.len() == 1 {
            let t = choices.into_iter().next().unwrap();
            let resource = audit.resource(t)?;
            json!({"resource":resource,"references":audit.references(t)?})
        } else {
            Value::Null
        };
        results.push(json!({"path":path,"evidence":evidence}));
    }
    Ok(json!({"report":report,"worlds":worlds,"results":results}))
}
fn main() -> Result<()> {
    let req = serde_json::from_reader(io::stdin()).map_err(|e| e.to_string())?;
    let out = garns_resolver::stack::run(8192, || inspect(req))??;
    serde_json::to_writer(io::stdout(), &out).map_err(|e| e.to_string())
}
