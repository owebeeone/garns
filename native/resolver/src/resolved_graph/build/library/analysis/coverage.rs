use super::*;

#[derive(Default)]
pub(super) struct Coverage {
    relations: Vec<Json>,
    targets: BTreeMap<String, BTreeSet<String>>,
    access: BTreeMap<String, BTreeSet<String>>,
    edges: Vec<Json>,
    emitted: BTreeMap<(String, String), (usize, (usize, usize))>,
    functions: BTreeMap<String, (Json, BTreeSet<String>)>,
    owners: BTreeMap<String, Json>,
    unused: BTreeMap<String, (Json, BTreeSet<String>)>,
}
impl Coverage {
    fn edge(&mut self, access: &Access, selection: &Json, signature: &Json) {
        let source = access.origin["reference_id"].as_str().unwrap();
        let pair = (source.to_owned(), access.target.clone());
        let (line, column) = access.position;
        let location = json!({"file":access.origin["file"],"line":line,"column":column,"end_line":null,"end_column":null});
        // Handler and default-expression work stacks may encounter later uses first.
        if let Some((index, earliest)) = self.emitted.get_mut(&pair) {
            if access.position < *earliest {
                self.edges[*index]["location"] = location;
                *earliest = access.position;
            }
        } else {
            self.emitted
                .insert(pair, (self.edges.len(), access.position));
            self.edges.push(json!({"origin":access.origin,"target":selection,"signature":signature,"location":location}));
        }
    }
    pub(super) fn add(&mut self, target: &str, walk: &Walk) {
        self.owners.extend(walk.calls.owners.clone());
        for (k, slot) in &walk.calls.slots {
            if !walk.calls.roots.contains(k) {
                self.functions
                    .entry(k.clone())
                    .or_insert_with(|| (slot.clone(), BTreeSet::new()))
                    .1
                    .insert(target.to_owned());
            }
        }
        for access in &walk.calls.edges {
            if let Some(slot) = walk.calls.slots.get(&access.target) {
                self.edge(access, &slot["selection"], &slot["signature"]);
            }
        }
        for ty in &walk.types {
            if !walk
                .used_types
                .contains(&(ty["declaration"].as_u64().unwrap() as usize))
            {
                self.unused
                    .entry(ty["reference_id"].as_str().unwrap().to_owned())
                    .or_insert_with(|| (ty.clone(), BTreeSet::new()))
                    .1
                    .insert(target.to_owned());
            }
        }
        for relation in &walk.relations {
            let key = relation["relation"]["reference_id"].as_str().unwrap();
            let targets = self.targets.entry(key.to_owned()).or_default();
            if targets.is_empty() {
                self.relations.push(relation.clone());
            }
            targets.insert(target.to_owned());
        }
        for read in &walk.reads {
            let key = &read.target;
            self.access
                .entry(key.clone())
                .or_default()
                .insert(target.to_owned());
            if let Some(relation) = walk
                .relations
                .iter()
                .find(|r| r["relation"]["reference_id"] == *key)
            {
                self.edge(read, &relation["relation"], &Json::Null);
            }
        }
        loop {
            let mut changed = false;
            for (view, dep) in &walk.calls.views {
                if self.access.get(view).is_some_and(|a| a.contains(target)) {
                    changed |= self
                        .access
                        .entry(dep.clone())
                        .or_default()
                        .insert(target.to_owned());
                }
            }
            if !changed {
                break;
            }
        }
    }
    pub(super) fn report(self, valid: bool) -> Json {
        if !valid {
            return json!({"relation_checks":[],"reference_inventory":[],"reference_edges":[],"coverage_status":"blocked_by_incomplete_analysis","coverage_complete":false,"reference_groups":[]});
        }
        let mut inventory = vec![];
        let mut groups = BTreeMap::new();
        for check in &self.relations {
            let s = &check["relation"];
            let key = s["reference_id"].as_str().unwrap();
            let targets = &self.targets[key];
            let access = self.access.get(key).cloned().unwrap_or_default();
            let missing: Vec<_> = targets.difference(&access).collect();
            inventory.push(json!({"selection":s,"targets":targets,"accessed":missing.is_empty(),"accessed_targets":access}));
            if valid && !missing.is_empty() {
                let group=groups.entry(s["declaration"].as_u64().unwrap()).or_insert_with(||json!({"diagnostic":{"code":"E_REFERENCE_RELATION","severity":"error","message":format!("relation has no query or mutation access: {}",s["name"].as_str().unwrap()),"location":{"file":s["file"],"line":s["line"],"column":s["column"]},"related":[]},"occurrences":[]}));
                group["occurrences"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"selection":s,"targets":missing}));
            }
        }
        for (mut slot, targets) in self.functions.into_values() {
            let s = &slot["selection"];
            let group=groups.entry(s["declaration"].as_u64().unwrap()).or_insert_with(||json!({"diagnostic":{"code":"E_REFERENCE_FUNCTION","severity":"error","message":format!("required callable slot has no executable use: {}",s["name"].as_str().unwrap()),"location":{"file":s["file"],"line":s["line"],"column":s["column"]},"related":[]},"occurrences":[]}));
            let path = s["path"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("/");
            let bindings = slot["bindings"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    format!(
                        "{}={}",
                        v["parameter"].as_str().unwrap(),
                        v["label"].as_str().unwrap()
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let label = slot["signature"]["label"].as_str().unwrap();
            let location = group["diagnostic"]["location"].clone();
            group["diagnostic"]["related"]
                .as_array_mut()
                .unwrap()
                .push(json!({"location":location,"message":format!("{label} selected instance {path} {bindings}")}));
            slot["targets"] = json!(targets);
            group["occurrences"].as_array_mut().unwrap().push(slot);
        }
        let complete = groups.is_empty();
        for (ty, targets) in self.unused.into_values() {
            let group=groups.entry(ty["declaration"].as_u64().unwrap()).or_insert_with(||json!({"diagnostic":{"code":"W_REFERENCE_TYPE","severity":"warning","message":format!("named data type has no incoming type reference: {}",ty["name"].as_str().unwrap()),"location":{"file":ty["file"],"line":ty["line"],"column":ty["column"]},"related":[]},"occurrences":[]}));
            group["occurrences"]
                .as_array_mut()
                .unwrap()
                .push(json!({"selection":ty,"targets":targets}));
        }
        json!({"relation_references":self.owners,"relation_checks":self.relations,"reference_inventory":inventory,"reference_edges":self.edges,"coverage_status":if valid{"checked"}else{"blocked_by_semantic_errors"},"coverage_complete":valid&&complete,"reference_groups":groups.into_values().collect::<Vec<_>>()})
    }
}
