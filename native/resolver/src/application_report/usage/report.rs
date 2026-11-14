use super::*;

fn relation(kind: Kind) -> bool {
    matches!(kind, Kind::Source | Kind::View | Kind::Target)
}

fn entry_point(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Query | Kind::Question | Kind::Operation | Kind::Recipe | Kind::Workflow
    )
}

fn data_type(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Record
            | Kind::Primitive
            | Kind::Type
            | Kind::Intent
            | Kind::Enum
            | Kind::ValueType
            | Kind::Format
    )
}

impl Usage {
    fn reachable(&self, roots: impl IntoIterator<Item = Key>) -> HashSet<Key> {
        let mut pending = roots.into_iter().collect::<Vec<_>>();
        let mut reached = HashSet::new();
        while let Some(source) = pending.pop() {
            if let Some(edges) = self.edges.get(&source) {
                for target in edges.keys() {
                    if reached.insert(target.clone()) {
                        pending.push(target.clone());
                    }
                }
            }
        }
        reached
    }
}

impl State<'_, '_> {
    fn usage_selection(
        &mut self,
        key: &Key,
        term: TermId,
        environment: EnvironmentId,
        slot: Option<TermId>,
    ) -> Json {
        if let Some(slot) = slot {
            return self.describe_context_method(term, slot);
        }
        if self.usage_context(term) != Some((key.symbol, environment)) {
            self.describe_occurrence(term, key.symbol, environment)
        } else {
            self.describe(term)
        }
    }

    fn usage_bindings(&mut self, key: &Key) -> Vec<Json> {
        let mut bindings = Vec::new();
        for &(formal, term) in &key.bindings {
            let symbol = self.session.core.symbol(formal);
            let owner = match self.session.core.scope(symbol.scope).role {
                ScopeRole::Owned(owner) => self.session.core.symbol(owner).name.clone(),
                ScopeRole::File(_) | ScopeRole::Builtins => String::new(),
            };
            let parameter = if owner.is_empty() {
                symbol.name.clone()
            } else {
                format!("{owner}.{}", symbol.name)
            };
            let selection = self.describe(term);
            let label = self.usage_label(term);
            bindings.push(json!({"parameter":parameter,"label":label,"selection":selection}));
        }
        bindings
    }

    /// Coverage errors live in reference_groups and do not make semantic
    /// checking incomplete. Incomplete semantic checking publishes no claims.
    pub(in crate::application_report) fn usage_report(&mut self, valid: bool) -> Json {
        if !valid {
            return json!({"coverage_status":"blocked_by_incomplete_analysis","coverage_complete":false,
                "reference_groups":[],"reference_inventory":[],"reference_edges":[]});
        }
        self.usage_context_inventory();
        let targets = self
            .usage
            .inventory
            .values()
            .flat_map(|entry| entry.targets.iter().cloned())
            .collect::<BTreeSet<_>>();
        let mut accessed = HashMap::new();
        let mut wired = HashMap::new();
        for target in targets {
            let roots = self
                .usage
                .order
                .iter()
                .filter(|key| {
                    entry_point(self.session.core.symbol(key.symbol).kind())
                        && self.usage.inventory[*key].targets.contains(&target)
                })
                .cloned();
            let reached = self.usage.reachable(roots);
            let callbacks = self
                .usage
                .order
                .iter()
                .filter(|key| {
                    self.usage.inventory[*key].targets.contains(&target)
                        && (self.usage.callbacks.contains(*key)
                            || self.session.core.symbol(key.symbol).kind() == Kind::Field
                                && self.usage.edges.contains_key(*key)
                            || matches!(
                                self.session.core.symbol(key.symbol).kind(),
                                Kind::Type | Kind::Intent
                            ) && self.usage.type_uses.get(*key).is_some_and(|sources| {
                                sources.iter().any(|source| {
                                    self.usage
                                        .inventory
                                        .get(source)
                                        .is_some_and(|entry| entry.targets.contains(&target))
                                })
                            }))
                })
                .cloned();
            let mut connected = self.usage.reachable(callbacks);
            connected.extend(reached.iter().cloned());
            accessed.insert(target.clone(), reached);
            wired.insert(target, connected);
        }
        let mut groups: Vec<Json> = Vec::new();
        let mut group_ids = HashMap::new();
        let mut inventory = Vec::new();
        let keys = self.usage.order.clone();
        for key in &keys {
            let entry = &self.usage.inventory[key];
            let term = entry.term;
            let environment = entry.environment;
            let slot = entry.slot;
            let targets = entry.targets.clone();
            let kind = self.session.core.symbol(key.symbol).kind();
            if relation(kind) {
                let used = targets
                    .iter()
                    .filter(|target| accessed[*target].contains(key))
                    .cloned()
                    .collect::<Vec<_>>();
                inventory.push(json!({"selection":self.usage_selection(key,term,environment,slot),"targets":targets,"accessed":used.len()==targets.len(),"accessed_targets":used}));
            }
            let (code, message, severity) = if relation(kind) {
                (
                    "E_REFERENCE_RELATION",
                    "relation has no query or mutation access",
                    "error",
                )
            } else if (matches!(kind, Kind::Host | Kind::Task)
                && !self.usage.context_slots.contains(key))
                || kind == Kind::Method && key.role_owner.is_some()
            {
                let at = self.session.core.symbol(key.symbol).origin.node();
                let required_value = at.is_some_and(|at| {
                    crate::cst::descendant_tokens(at)
                        .take(2)
                        .map(|token| token.text.as_str())
                        .eq(["requires", "value"])
                });
                if required_value {
                    continue;
                }
                (
                    "E_REFERENCE_FUNCTION",
                    "required callable slot has no executable use",
                    "error",
                )
            } else if data_type(kind) {
                (
                    "W_REFERENCE_TYPE",
                    "named data type has no incoming type reference",
                    "warning",
                )
            } else {
                continue;
            };
            let missing = targets
                .iter()
                .filter(|target| {
                    if relation(kind) {
                        !accessed[*target].contains(key)
                    } else if data_type(kind) {
                        !self.usage.type_uses.get(key).is_some_and(|sources| {
                            sources.iter().any(|source| {
                                self.usage
                                    .inventory
                                    .get(source)
                                    .is_some_and(|entry| entry.targets.contains(*target))
                            })
                        })
                    } else {
                        !wired[*target].contains(key)
                    }
                })
                .cloned()
                .collect::<Vec<_>>();
            if missing.is_empty() {
                continue;
            }
            let group = if let Some(&index) = group_ids.get(&(code, key.symbol)) {
                index
            } else {
                let note = self.session.core.note(key.symbol);
                let name = self.session.core.symbol(key.symbol).name.clone();
                let location = json!({"file":note.file,"line":note.line,"column":note.column,"end_line":null,"end_column":null});
                let diagnostic = json!({"schema":"garns.diagnostic.v1","severity":severity,"code":code,
                    "message":format!("{message}: {name}"),"location":location,"related":[],"candidates":[],"provenance":null,"source":null});
                let index = groups.len();
                groups.push(json!({"diagnostic":diagnostic,"occurrences":[]}));
                group_ids.insert((code, key.symbol), index);
                index
            };
            let selection = self.usage_selection(key, term, environment, slot);
            let bindings = self.usage_bindings(key);
            let signature = self.usage_signature_in(term, Some(environment));
            let instance = selection["instance"]
                .as_array()
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(Json::as_str)
                        .collect::<Vec<_>>()
                        .join("/")
                })
                .unwrap_or_default();
            let bound = bindings
                .iter()
                .map(|binding| {
                    format!(
                        "{}={}",
                        binding["parameter"].as_str().unwrap_or(""),
                        binding["label"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let context = slot
                .and_then(|slot| self.usage_context(slot))
                .map(|(symbol, _)| {
                    format!("context slot {}; ", self.session.core.symbol(symbol).name)
                })
                .unwrap_or_default();
            let signature_note = signature
                .as_ref()
                .and_then(|signature| signature["label"].as_str())
                .map(|label| format!("{label}; "))
                .unwrap_or_default();
            let message = format!(
                "{context}{signature_note}selected instance {instance}{}; targets {}",
                if bound.is_empty() {
                    String::new()
                } else {
                    format!("; {bound}")
                },
                missing.join(", ")
            );
            let location = groups[group]["diagnostic"]["location"].clone();
            groups[group]["diagnostic"]["related"]
                .as_array_mut()
                .unwrap()
                .push(json!({"location":location,"message":message}));
            groups[group]["occurrences"].as_array_mut().unwrap().push(json!({"selection":selection,"targets":missing,"bindings":bindings,"signature":signature}));
        }
        let mut edges = Vec::new();
        for source in keys {
            let origin = self.usage.inventory[&source].term;
            let origin_slot = self.usage.inventory[&source].slot;
            let origin_environment = self.usage.inventory[&source].environment;
            let observed = self
                .usage
                .edges
                .get(&source)
                .map(|edges| {
                    edges
                        .iter()
                        .map(|(key, edge)| {
                            (key.clone(), edge.term, edge.slot, edge.location.clone())
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            for (target, term, slot, location) in observed {
                let origin = self.usage_selection(&source, origin, origin_environment, origin_slot);
                let selection = if let Some(slot) = slot {
                    self.describe_context_method(term, slot)
                } else {
                    self.describe(term)
                };
                let environment = self
                    .usage
                    .inventory
                    .get(&target)
                    .map(|entry| entry.environment);
                edges.push(json!({"origin":origin,"target":selection,
                    "bindings":self.usage_bindings(&target),"signature":self.usage_signature_in(term,environment),"location":location}));
            }
        }
        edges.sort_by_key(|edge| {
            (
                edge["location"]["file"].as_str().unwrap_or("").to_owned(),
                edge["location"]["line"].as_u64(),
                edge["location"]["column"].as_u64(),
                edge["target"]["reference_id"]
                    .as_str()
                    .unwrap_or("")
                    .to_owned(),
            )
        });
        let complete = !groups
            .iter()
            .any(|group| group["diagnostic"]["severity"] == "error");
        json!({"coverage_status":"checked","coverage_complete":complete,"reference_groups":groups,
            "reference_inventory":inventory,"reference_edges":edges})
    }
}
