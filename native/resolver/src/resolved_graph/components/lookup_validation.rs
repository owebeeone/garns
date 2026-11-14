use super::*;

impl Metadata {
    pub(super) fn validate_lookups(&self, nodes: &[Node]) -> Result<(), Error> {
        let declaration = |index: usize| -> Result<(), Error> {
            if index >= nodes.len() {
                return Err(bad("dangling lookup declaration"));
            }
            Ok(())
        };
        let view_ref = |index: usize| -> Result<(), Error> {
            if index >= self.views.len() {
                return Err(bad("dangling lookup component view"));
            }
            Ok(())
        };
        for lookup in &self.lookups {
            declaration(lookup.root_world)?;
            view_ref(lookup.context_view)?;
            for target in [lookup.selected_source, lookup.target]
                .into_iter()
                .flatten()
                .chain(lookup.candidates.iter().copied())
            {
                declaration(target)?;
            }
            if let Some(view) = lookup.continuation_view {
                view_ref(view)?;
            }
            if lookup.name.is_empty() || !matches!(lookup.mode, "initial" | "member") {
                return Err(bad("invalid lookup name/mode"));
            }
            let unique: BTreeSet<_> = lookup.candidates.iter().copied().collect();
            if unique.len() != lookup.candidates.len() {
                return Err(bad("duplicate lookup candidate"));
            }
            self.validate_lookup_projection(lookup)?;
            match lookup.outcome {
                "found" => {
                    let source = lookup
                        .selected_source
                        .ok_or_else(|| bad("found lookup lacks selected source"))?;
                    let target = lookup
                        .target
                        .ok_or_else(|| bad("found lookup lacks target"))?;
                    if !lookup.candidates.is_empty()
                        || lookup.unavailable_reason.is_some()
                        || self.namespace_view(target) != lookup.continuation_view
                        || !self.dereferences(
                            nodes,
                            lookup.context_view,
                            lookup.mode,
                            source,
                            target,
                        )
                    {
                        return Err(bad("found lookup destination/continuation is inconsistent"));
                    }
                }
                "inaccessible" | "ambiguous" => {
                    if lookup.selected_source.is_some()
                        || lookup.target.is_some()
                        || lookup.continuation_view.is_some()
                        || lookup.unavailable_reason.is_some()
                        || lookup.candidates.len()
                            < if lookup.outcome == "ambiguous"
                                && !(lookup.candidates.len() == 1
                                    && nodes[lookup.candidates[0]].kind == Kind::Parameter
                                    && matches!(nodes[lookup.candidates[0]].view, View::Base)
                                    && self.distinct_formal_bindings(
                                        lookup.context_view,
                                        lookup.mode,
                                        lookup.candidates[0],
                                    ))
                            {
                                2
                            } else {
                                1
                            }
                    {
                        return Err(bad("invalid negative lookup payload"));
                    }
                }
                "absent" => {
                    if lookup.selected_source.is_some()
                        || lookup.target.is_some()
                        || lookup.continuation_view.is_some()
                        || !lookup.candidates.is_empty()
                        || lookup.unavailable_reason.is_some()
                    {
                        return Err(bad("invalid absent lookup payload"));
                    }
                }
                "unavailable" => {
                    if lookup.selected_source.is_some()
                        || lookup.target.is_some()
                        || lookup.continuation_view.is_some()
                        || !lookup.candidates.is_empty()
                        || !matches!(lookup.unavailable_reason, Some("pending" | "unsupported"))
                    {
                        return Err(bad("invalid unavailable lookup payload"));
                    }
                }
                _ => return Err(bad("unknown lookup outcome")),
            }
        }
        let mut used_lookups = BTreeSet::new();
        for (&world, metadata) in &self.worlds {
            declaration(world)?;
            view_ref(metadata.primary_view)?;
            let primary = &self.views[metadata.primary_view];
            let View::World { declarations } = &nodes[world].view else {
                return Err(bad("world metadata selects non-world declaration"));
            };
            if primary.role != "created_primary"
                || primary.component != Some(world)
                || self.inventory(nodes, metadata.primary_view)? != *declarations
            {
                return Err(bad(
                    "world inventory differs from exact component/data closure",
                ));
            }
            let index = self.lookup_index(world)?;
            let mut pending = vec![(metadata.primary_view, "initial")];
            let mut exposed = BTreeSet::new();
            let mut expected_keys = BTreeSet::new();
            while let Some((view, mode)) = pending.pop() {
                if !exposed.insert((view, mode)) {
                    continue;
                }
                for (name, candidates) in self.domain(nodes, view, mode) {
                    let key = (view, mode, name);
                    expected_keys.insert(key.clone());
                    let &row = index
                        .get(&key)
                        .ok_or_else(|| bad("missing required immediate lookup entry"))?;
                    used_lookups.insert(row);
                    let lookup = &self.lookups[row];
                    for source in lookup
                        .selected_source
                        .iter()
                        .chain(lookup.candidates.iter())
                    {
                        if !candidates.contains(source) {
                            return Err(bad(
                                "lookup source/candidate is outside immediate namespace domain",
                            ));
                        }
                    }
                    if let Some(target) = lookup.target {
                        pending.extend(
                            self.suffix_views(nodes, target)
                                .into_iter()
                                .map(|view| (view, "member")),
                        );
                    }
                }
            }
            if index.keys().cloned().collect::<BTreeSet<_>>() != expected_keys {
                return Err(bad("extra or unexposed contextual lookup entry"));
            }
        }
        if used_lookups.len() != self.lookups.len() {
            return Err(bad("unreferenced lookup record"));
        }
        for (index, node) in nodes.iter().enumerate() {
            if matches!(node.view, View::World { .. }) && !self.worlds.contains_key(&index) {
                return Err(bad("world lacks component metadata"));
            }
        }
        Ok(())
    }
}
