use super::*;

impl Metadata {
    fn missing(&self, view: usize, mode: &str, name: &str) -> LookupFailure {
        if self.views[view].member_lookup_status == "pending" {
            return LookupFailure::new("E_GRAPH_UNSUPPORTED", name, true);
        }
        LookupFailure::new(
            if mode == "initial" {
                "E_NAME"
            } else {
                "E_MEMBER"
            },
            name,
            false,
        )
    }

    pub(super) fn lookup_index(
        &self,
        world: usize,
    ) -> Result<BTreeMap<(usize, &'static str, String), usize>, Error> {
        let world_metadata = self
            .worlds
            .get(&world)
            .ok_or_else(|| bad("missing world component metadata"))?;
        let mut result = BTreeMap::new();
        for &index in &world_metadata.lookups {
            let lookup = self
                .lookups
                .get(index)
                .ok_or_else(|| bad("dangling lookup record"))?;
            if lookup.root_world != world
                || result
                    .insert(
                        (lookup.context_view, lookup.mode, lookup.name.clone()),
                        index,
                    )
                    .is_some()
            {
                return Err(bad("duplicate or wrong-root lookup entry"));
            }
        }
        Ok(result)
    }

    pub(in crate::resolved_graph) fn find(
        &self,
        nodes: &[Node],
        world: usize,
        parts: &[String],
    ) -> Result<Option<usize>, LookupFailure> {
        if parts.is_empty() {
            return Ok(None);
        }
        let Some(metadata) = self.worlds.get(&world) else {
            return Ok(None);
        };
        let index = self.lookup_cache.get_or_init(|| {
            self.lookups
                .iter()
                .enumerate()
                .map(|(index, lookup)| {
                    (
                        (
                            lookup.root_world,
                            lookup.context_view,
                            lookup.mode,
                            lookup.name.clone(),
                        ),
                        index,
                    )
                })
                .collect()
        });
        let mut context = Some((metadata.primary_view, "initial"));
        let mut selected = None;
        for (offset, part) in parts.iter().enumerate() {
            if let Some((view, mode)) = context {
                let Some(&entry) = index.get(&(world, view, mode, part.clone())) else {
                    return Err(self.missing(view, mode, part));
                };
                let lookup = &self.lookups[entry];
                match lookup.outcome {
                    "found" => {
                        selected = lookup.target;
                        context = lookup.continuation_view.map(|view| (view, "member"));
                    }
                    "absent" => {
                        return Err(LookupFailure::new(
                            if mode == "initial" {
                                "E_NAME"
                            } else {
                                "E_MEMBER"
                            },
                            part,
                            false,
                        ));
                    }
                    "inaccessible" => return Err(LookupFailure::new("E_VISIBILITY", part, false)),
                    "ambiguous" => return Err(LookupFailure::new("E_AMBIGUOUS", part, false)),
                    "unavailable" => {
                        return Err(LookupFailure::new(
                            if lookup.unavailable_reason == Some("pending") {
                                "E_GRAPH_PENDING"
                            } else {
                                "E_GRAPH_UNSUPPORTED"
                            },
                            part,
                            true,
                        ));
                    }
                    _ => return Err(LookupFailure::new("E_GRAPH_FORMAT", part, false)),
                }
            } else {
                let mut node = self.canonical_reference(
                    selected.ok_or_else(|| LookupFailure::new("E_MEMBER", part, false))?,
                );
                let mut seen = BTreeSet::new();
                loop {
                    if !seen.insert(node) {
                        return Err(LookupFailure::new("E_MEMBER", part, false));
                    }
                    if self.namespace_view(node).is_some() {
                        break;
                    }
                    match &nodes[node].view {
                        View::CheckedType {
                            fields, base_type, ..
                        } if fields.is_empty() => node = *base_type,
                        View::Alias { target } => node = *target,
                        View::Field { declared_type } => node = *declared_type,
                        View::Resource {
                            row_type: Some(row),
                            ..
                        } => node = *row,
                        _ => break,
                    }
                }
                if let Some(view) = self.namespace_view(node) {
                    let Some(&entry) = index.get(&(world, view, "member", part.clone())) else {
                        return Err(self.missing(view, "member", part));
                    };
                    let lookup = &self.lookups[entry];
                    match lookup.outcome {
                        "found" => {
                            selected = lookup.target;
                            context = lookup.continuation_view.map(|view| (view, "member"));
                        }
                        "absent" => return Err(LookupFailure::new("E_MEMBER", part, false)),
                        "inaccessible" => {
                            return Err(LookupFailure::new("E_VISIBILITY", part, false));
                        }
                        "ambiguous" => return Err(LookupFailure::new("E_AMBIGUOUS", part, false)),
                        "unavailable" => {
                            return Err(LookupFailure::new(
                                if lookup.unavailable_reason == Some("pending") {
                                    "E_GRAPH_PENDING"
                                } else {
                                    "E_GRAPH_UNSUPPORTED"
                                },
                                part,
                                true,
                            ));
                        }
                        _ => return Err(LookupFailure::new("E_GRAPH_FORMAT", part, false)),
                    }
                } else {
                    let Some(fields) = field_members(nodes, node) else {
                        return Err(LookupFailure::new("E_MEMBER", part, false));
                    };
                    selected = fields
                        .iter()
                        .copied()
                        .find(|&field| nodes[field].name == *part);
                    if selected.is_none() {
                        return Err(LookupFailure::new("E_MEMBER", part, false));
                    }
                    context = None;
                }
            }
            if offset + 1 == parts.len() {
                return Ok(selected);
            }
        }
        Ok(selected)
    }
}
