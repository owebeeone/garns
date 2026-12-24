//! World membership authorizes local records. Other rows need a concrete
//! application, an explicit child creation or a separate module provider.
use super::*;

pub(super) fn contains(parent: &Node, child: &Node) -> bool {
    let (Some(a), Some(b)) = (&parent.origin, &child.origin) else {
        return false;
    };
    a.file == b.file
        && (a.line, a.column) < (b.line, b.column)
        && matches!((a.end_line.zip(a.end_column), b.end_line.zip(b.end_column)),
            (Some(end),Some(last)) if last <= end)
}

pub(super) struct Providers<'a> {
    nodes: &'a [Node],
    worlds: &'a [Option<usize>],
    detached: BTreeSet<usize>,
    applications: BTreeMap<usize, usize>,
    children: BTreeMap<(Option<usize>, &'a [String]), usize>,
}

impl<'a> Providers<'a> {
    pub(super) fn new(nodes: &'a [Node], worlds: &'a [Option<usize>]) -> Result<Self, Error> {
        let mut providers = BTreeMap::<_, Vec<_>>::new();
        let mut lexical = BTreeMap::<_, Vec<_>>::new();
        let mut children = BTreeMap::new();
        for (id, node) in nodes.iter().enumerate() {
            if node.kind == Kind::Instance
                && let View::Alias { target } = node.view
            {
                children.insert((worlds[id], node.path.as_slice()), target);
            }
            if node.kind == Kind::Module && matches!(node.view, View::Base) {
                lexical.entry(node.path.as_slice()).or_default().push(node);
            }
            if matches!(node.kind, Kind::Module | Kind::World)
                && matches!(node.view, View::Base | View::World { .. })
                && let Some((_, prefix)) = node.path.split_last()
                && !prefix.is_empty()
            {
                providers.entry(prefix).or_default().push(id);
            }
        }
        let mut detached = BTreeSet::new();
        let mut applications = BTreeMap::new();
        for (id, row) in nodes.iter().enumerate() {
            if row.kind != Kind::Record || !matches!(row.view, View::Type { .. }) {
                continue;
            }
            let Some((name, prefix)) = row.path.split_last() else {
                return Err(bad("missing record path"));
            };
            // Record formals have lexical names, while the row has an
            // instance path. Use source containment to distinguish outer
            // bindings even if an enclosing name is repeated.
            let mut outer = Context::default();
            let mut actuals = Vec::new();
            for &(formal, actual) in &row.context.bindings {
                let param = &nodes[formal];
                if param.path.iter().rev().nth(1) == Some(name) && contains(row, param) {
                    let at = param.origin.as_ref().unwrap();
                    actuals.push(((at.line, at.column), actual));
                } else {
                    outer.bindings.push((formal, actual));
                }
            }
            actuals.sort_by_key(|(position, _)| *position);
            if actuals
                .iter()
                .map(|(_, actual)| actual)
                .ne(row.context.arguments.iter())
                || (!actuals.is_empty() && worlds[id].is_some())
            {
                return Err(bad("record application bindings disagree with arguments"));
            }
            if worlds[id].is_some() {
                continue;
            }
            if lexical
                .get(prefix)
                .is_some_and(|modules| modules.iter().any(|m| contains(m, row)))
            {
                detached.insert(id);
                continue;
            }
            let matching =
                providers
                    .get(prefix)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&provider| {
                        contains(&nodes[provider], row)
                            && same_bindings(&outer, &nodes[provider].context)
                    });
            for provider in matching {
                if nodes[provider].kind == Kind::Module {
                    detached.insert(id);
                } else if !actuals.is_empty() && applications.insert(id, provider).is_some() {
                    return Err(bad("ambiguous record application provider"));
                }
            }
            if !actuals.is_empty() && !detached.contains(&id) && !applications.contains_key(&id) {
                return Err(bad("record application has no matching provider"));
            }
        }
        Ok(Self {
            nodes,
            worlds,
            detached,
            applications,
            children,
        })
    }

    pub(super) fn permits(&self, reader: usize, row: usize) -> bool {
        if self.detached.contains(&row) {
            return true;
        }
        // A generic row may store a record supplied explicitly by its
        // caller. Match the bound declaration, never just its spelling.
        if self.nodes[reader].context.arguments.contains(&Target::Declaration(row))
            && self.nodes[reader].context.bindings.iter().any(|&(formal, actual)| {
                actual == Target::Declaration(row) && contains(&self.nodes[reader], &self.nodes[formal])
            })
        {
            return true;
        }
        let world = |id: usize| self.worlds[id].or_else(|| self.applications.get(&id).copied());
        let source = world(reader);
        if world(row) != source {
            return false;
        }
        let (Some((_, prefix)), Some((_, provider))) = (
            self.nodes[reader].path.split_last(),
            self.nodes[row].path.split_last(),
        ) else {
            return false;
        };
        if provider == prefix {
            return self.applications.contains_key(&row) || self.applications.contains_key(&reader);
        }
        // A sibling created from the same module is not a child provider.
        provider.starts_with(prefix)
            && self
                .children
                .get(&(source, provider))
                .is_some_and(|&target| {
                    contains(&self.nodes[target], &self.nodes[row])
                        && same_bindings(&self.nodes[target].context, &self.nodes[row].context)
                })
    }
}
