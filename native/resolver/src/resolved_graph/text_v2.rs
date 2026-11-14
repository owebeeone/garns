//! V2 augments the generated declaration records with explicit frozen context.
use super::components::Metadata;
use super::json_profile::bad;
use super::text::{Ids, emit_sequence};
use super::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) fn extend(
    data: &Data,
    metadata: &Metadata,
    declarations: &[String],
    values: &[String],
    packs: &[String],
    sources: &BTreeMap<String, String>,
    ids: &mut Ids,
    nodes: &mut BTreeMap<String, Value>,
) -> Result<(), Error> {
    metadata.validate(&data.nodes)?;
    let reference = |id: &str| json!({"node_id":id});
    let target = |target: Target| match target {
        Target::Declaration(index) => reference(&declarations[index]),
        Target::Value(index) => reference(&values[index]),
        Target::Pack(index) => reference(&packs[index]),
    };
    let mut view_ids = vec![String::new(); metadata.views.len()];
    for (index, view) in metadata.views.iter().enumerate() {
        if view.role == "surface_projection" {
            continue;
        }
        let bindings: Vec<_> = view
            .bindings
            .iter()
            .map(|(formal, actual)| json!([declarations[*formal], target(*actual)]))
            .collect();
        let owner = metadata.owners[view.facade].map(|owner| &declarations[owner]);
        view_ids[index] = ids.assign(
            "n",
            &json!([
                "garns.graph.identity",
                2,
                "component_view",
                view.role,
                view.component.map(|component| &declarations[component]),
                declarations[view.definition],
                if view.role == "definition" {
                    owner
                } else {
                    None
                },
                bindings
            ]),
        )?;
    }
    for (index, view) in metadata.views.iter().enumerate() {
        if view.role == "surface_projection" {
            let underlying = view
                .projection_of
                .ok_or_else(|| bad("projection has no underlying namespace"))?;
            view_ids[index] = ids.assign(
                "n",
                &json!([
                    "garns.graph.identity",
                    2,
                    "surface_projection",
                    view_ids[underlying]
                ]),
            )?;
        }
    }
    let mut edge_ids = Vec::new();
    let mut occurrences = BTreeMap::new();
    for edge in &metadata.edges {
        let key = json!([
            "garns.graph.identity",
            2,
            "component_edge",
            view_ids[edge.source_view],
            view_ids[edge.target_view],
            edge.role,
            edge.alias,
            edge.visibility,
            edge.binding_formal.map(|formal| &declarations[formal])
        ]);
        let ordinal = occurrences.entry(key.to_string()).or_insert(0usize);
        let id = ids.assign("n", &json!([key, *ordinal]))?;
        *ordinal += 1;
        let origin=edge.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
        let payload = json!({"source_view":reference(&view_ids[edge.source_view]),"target_view":reference(&view_ids[edge.target_view]),"role":edge.role,"alias":edge.alias,"visibility":edge.visibility,"origin":origin,"binding_formal":edge.binding_formal.map(|formal| reference(&declarations[formal]))});
        nodes.insert(
            id.clone(),
            json!({"tag":"component_edge","component_edge":payload}),
        );
        edge_ids.push(id);
    }
    let bindings = |entries: &[(usize, Target)],
                    ids: &mut Ids,
                    nodes: &mut BTreeMap<String, Value>|
     -> Result<String, Error> {
        let mut items = Vec::new();
        for &(formal, actual) in entries {
            let payload =
                json!({"formal":reference(&declarations[formal]),"actual":target(actual)});
            let id = ids.assign("n", &json!(["garns.graph.identity", 2, "binding", payload]))?;
            nodes.insert(id.clone(), json!({"tag":"binding","binding":payload}));
            items.push(reference(&id));
        }
        emit_sequence(ids, nodes, items)
    };
    for (index, view) in metadata.views.iter().enumerate() {
        let members = emit_sequence(
            ids,
            nodes,
            view.members
                .iter()
                .map(|&member| reference(&declarations[member]))
                .collect(),
        )?;
        let edges = emit_sequence(
            ids,
            nodes,
            view.edges
                .iter()
                .map(|&edge| reference(&edge_ids[edge]))
                .collect(),
        )?;
        let binding_sequence = bindings(&view.bindings, ids, nodes)?;
        let mut lexical_scopes = Vec::new();
        for scope in &view.lexical_scopes {
            let members = emit_sequence(
                ids,
                nodes,
                scope
                    .members
                    .iter()
                    .map(|&member| reference(&declarations[member]))
                    .collect(),
            )?;
            let scope_bindings = bindings(&scope.bindings, ids, nodes)?;
            lexical_scopes
                .push(json!({"members":reference(&members),"bindings":reference(&scope_bindings)}));
        }
        let payload = json!({"role":view.role,"component":view.component.map(|component| reference(&declarations[component])),"facade":reference(&declarations[view.facade]),"definition":reference(&declarations[view.definition]),"bindings":reference(&binding_sequence),"members":reference(&members),"edges":reference(&edges),"lexical_scopes":lexical_scopes,"projection_of":view.projection_of.map(|underlying|reference(&view_ids[underlying])),"projection_members":view.projection_members.iter().map(|member|json!({"name":member.name,"public_sources":member.public_sources.iter().map(|&source|reference(&declarations[source])).collect::<Vec<_>>()})).collect::<Vec<_>>(),"member_lookup_status":view.member_lookup_status});
        nodes.insert(
            view_ids[index].clone(),
            json!({"tag":"component_view","component_view":payload}),
        );
    }
    let mut lookup_ids = Vec::new();
    for lookup in &metadata.lookups {
        let candidates = emit_sequence(
            ids,
            nodes,
            lookup
                .candidates
                .iter()
                .map(|&candidate| reference(&declarations[candidate]))
                .collect(),
        )?;
        let payload = json!({"root_world":reference(&declarations[lookup.root_world]),"context_view":reference(&view_ids[lookup.context_view]),"mode":lookup.mode,"path":[lookup.name],"outcome":lookup.outcome,"selected_source":lookup.selected_source.map(|node| reference(&declarations[node])),"target":lookup.target.map(|node| reference(&declarations[node])),"continuation_view":lookup.continuation_view.map(|view| reference(&view_ids[view])),"candidates":reference(&candidates),"unavailable_reason":lookup.unavailable_reason});
        let id = ids.assign("n", &json!(["garns.graph.identity", 2, "lookup", payload]))?;
        nodes.insert(id.clone(), json!({"tag":"lookup","lookup":payload}));
        lookup_ids.push(id);
    }
    for (index, id) in declarations.iter().enumerate() {
        let declaration = nodes
            .get_mut(id)
            .and_then(|node| node.get_mut("declaration"))
            .ok_or_else(|| bad("missing declaration while writing component metadata"))?;
        let links = metadata
            .reference_links
            .get(index)
            .copied()
            .unwrap_or_default();
        declaration["semantic_reference"] = links
            .semantic_reference
            .map(|node| reference(&declarations[node]))
            .unwrap_or(Value::Null);
        declaration["referent"] = links
            .referent
            .map(|node| reference(&declarations[node]))
            .unwrap_or(Value::Null);
        declaration["role_owner"] = links
            .role_owner
            .map(|node| reference(&declarations[node]))
            .unwrap_or(Value::Null);
        declaration["owner"] = metadata.owners[index]
            .map(|owner| reference(&declarations[owner]))
            .unwrap_or(Value::Null);
        declaration["component_view"] = metadata.declaration_views[index]
            .map(|view| reference(&view_ids[view]))
            .unwrap_or(Value::Null);
    }
    for (&world, details) in &metadata.worlds {
        let lookups = emit_sequence(
            ids,
            nodes,
            details
                .lookups
                .iter()
                .map(|&lookup| reference(&lookup_ids[lookup]))
                .collect(),
        )?;
        let declaration = &mut nodes
            .get_mut(&declarations[world])
            .ok_or_else(|| bad("missing world declaration"))?["declaration"];
        declaration["world"]["primary_view"] = reference(&view_ids[details.primary_view]);
        declaration["world"]["lookups"] = reference(&lookups);
    }
    Ok(())
}
