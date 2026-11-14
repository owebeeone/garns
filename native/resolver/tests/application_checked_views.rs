//! Existing consumer facets published from reusable same-session checked facts.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;

fn publish(source: &str) -> ResolvedGraph {
    let parser = Parser::embedded().unwrap();
    resolve_application_program(
        &parser,
        &[("main.garns".into(), source.into())],
        "main.garns",
        128,
    )
    .unwrap()
}

#[test]
fn concept_conditions_retain_checked_boolean_values_without_alias_targets() {
    let graph = publish(
        "world App {concept Yes=evaluate(true) concept No=evaluate(false)} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        for (name, expected) in [("Yes", true), ("No", false)] {
            let concept = world.find(&[name.into()]).unwrap();
            assert!(concept.condition().is_some());
            assert_eq!(
                concept.constant_value().unwrap().constant(),
                &garns_resolver::resolved_graph::Constant::Boolean(expected)
            );
            assert!(concept.alias_target().is_none());
            assert!(concept.alias_value().is_none());
        }
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn concept_application_exposes_actual_bound_declarations_including_defaults() {
    let graph = publish(
        "world App {concept C[value N:Integer=1]=evaluate(N>0) concept Explicit=evaluate(C[2]) concept Default=evaluate(C)} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        for (name, expected) in [("Explicit", 2), ("Default", 1)] {
            let root = world.find(&[name.into()]).unwrap();
            let mut pending = vec![root.condition().unwrap()];
            let mut applications = Vec::new();
            while let Some(expression) = pending.pop() {
                if expression.concept().is_some() {
                    applications.push(expression.clone());
                }
                assert!(expression.callee().is_none());
                pending.extend(expression.children());
            }
            assert_eq!(applications.len(), 1);
            let application = &applications[0];
            assert_eq!(application.view(), "concept_application");
            assert_eq!(application.result_type().unwrap().name(), "Boolean");
            let concept = application.concept().unwrap();
            assert_eq!(concept.name(), "C");
            let arguments = application.concept_arguments().collect::<Vec<_>>();
            assert_eq!(arguments.len(), 1);
            assert_eq!(arguments[0].name(), "<constant>");
            assert_eq!(arguments[0].kind().as_str(), "value");
            assert_eq!(
                arguments[0].constant_value().unwrap().constant(),
                &garns_resolver::resolved_graph::Constant::Integer(expected.into())
            );
            assert_eq!(
                concept
                    .arguments()
                    .next()
                    .unwrap()
                    .declaration()
                    .unwrap()
                    .identity(),
                arguments[0].identity()
            );
        }
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn concept_argument_values_share_identity_while_application_occurrences_stay_distinct() {
    let graph = publish(
        "world App {concept C[value N:Integer=1]=evaluate(N>0) concept Repeated=evaluate(C[1]) and evaluate(C[1]) and evaluate(C)} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let root = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Repeated".into()])
            .unwrap();
        let mut pending = vec![root.condition().unwrap()];
        let mut applications = Vec::new();
        while let Some(expression) = pending.pop() {
            if expression.concept().is_some() {
                applications.push(expression.clone());
            }
            pending.extend(expression.children());
        }
        assert_eq!(applications.len(), 3);
        let argument = applications[0]
            .concept_arguments()
            .next()
            .unwrap()
            .identity();
        let concept = applications[0].concept().unwrap().identity();
        for application in &applications {
            assert_eq!(
                application.concept_arguments().next().unwrap().identity(),
                argument
            );
            assert_eq!(application.concept().unwrap().identity(), concept);
        }
        assert_ne!(applications[0].identity(), applications[1].identity());
        assert_ne!(applications[1].identity(), applications[2].identity());
        assert_ne!(applications[0].identity(), applications[2].identity());
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn opaque_primitive_keeps_nominal_identity_without_a_fabricated_carrier() {
    let graph = publish(
        "world App {primitive Timestamp {} record Row {stamp:Timestamp}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let primitive = world.find(&["Timestamp".into()]).unwrap();
        assert_eq!(primitive.kind().as_str(), "primitive");
        assert!(primitive.base_type().is_none());
        assert_eq!(primitive.fields().unwrap().len(), 0);
        assert_eq!(primitive.requires().unwrap().len(), 0);
        let field = world.find(&["Row".into(), "stamp".into()]).unwrap();
        assert_eq!(
            field.declared_type().unwrap().identity(),
            primitive.identity()
        );
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn primitive_authored_base_is_the_checked_carrier_without_erasing_nominal_identity() {
    let graph = publish(
        "world App {primitive Count {base Integer;} record Row {count:Count}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let nominal = world.find(&["Count".into()]).unwrap();
        assert_eq!(nominal.kind().as_str(), "primitive");
        let carrier = nominal.base_type().unwrap();
        assert_eq!(carrier.name(), "Integer");
        assert_ne!(carrier.identity(), nominal.identity());
        let field = world.find(&["Row".into(), "count".into()]).unwrap();
        assert_eq!(
            field.declared_type().unwrap().identity(),
            nominal.identity()
        );
        assert_eq!(nominal.fields().unwrap().len(), 0);
        assert_eq!(nominal.requires().unwrap().len(), 0);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn checked_condition_name_retains_the_actual_bound_constant_declaration() {
    let graph = publish(
        "world App[value N:Integer] {concept Positive=evaluate(N>0)} create App[1] as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let concept = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Positive".into()])
            .unwrap();
        let mut pending = vec![concept.condition().unwrap()];
        let mut names = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                names.push(reference);
            }
            pending.extend(expression.children());
        }
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].name(), "<constant>");
        assert_eq!(names[0].kind().as_str(), "value");
        assert_eq!(
            names[0].constant_value().unwrap().constant(),
            &garns_resolver::resolved_graph::Constant::Integer(1.into())
        );
        assert!(names[0].alias_target().is_none());
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn checked_constant_occurrences_are_distinct_and_ignore_source_coordinate_shifts() {
    fn references(source: &str) -> std::collections::BTreeMap<String, serde_json::Value> {
        let graph = publish(source);
        let document: serde_json::Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
        document["nodes"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, node)| node["tag"] == "declaration" && node["name"] == "<constant>")
            .map(|(id, node)| (id.clone(), node["origin"].clone()))
            .collect()
    }
    let original = references(
        "world App[value N:Integer] {concept Positive=evaluate(N>N-1)} create App[1] as app build mainBuild {world app}",
    );
    let shifted = references(
        "module Unrelated {}\n\nworld App[value N:Integer] {concept Positive=\n\nevaluate(N>N-1)} create App[1] as app build mainBuild {world app}",
    );
    assert_eq!(original.len(), 2);
    assert_eq!(
        original.keys().collect::<Vec<_>>(),
        shifted.keys().collect::<Vec<_>>()
    );
    for id in original.keys() {
        assert_ne!(original[id], shifted[id]);
    }
}

#[test]
fn enum_type_and_variants_keep_their_authored_categories() {
    let graph = publish(
        "world App {enum State {Open,Closed} record Row {state:State}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let enumeration = world.find(&["State".into()]).unwrap();
        assert_eq!(enumeration.kind().as_str(), "enum");
        assert!(enumeration.base_type().is_none());
        assert_eq!(enumeration.fields().unwrap().len(), 0);
        for name in ["Open", "Closed"] {
            let variant = world
                .lookup_path(&["State".into(), name.into()])
                .unwrap()
                .unwrap();
            assert_eq!(variant.kind().as_str(), "enum_variant");
            assert!(variant.constant_value().is_none());
        }
        assert_eq!(
            world
                .find(&["Row".into(), "state".into()])
                .unwrap()
                .declared_type()
                .unwrap()
                .identity(),
            enumeration.identity()
        );
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn checked_type_carriers_and_validation_owner_survive_import() {
    let graph = publish(
        "world App {type Positive=Integer requires $ >= 0 intent Label:Text requires $ != \"\"} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        for (name, carrier) in [("Positive", "Integer"), ("Label", "Text")] {
            let nominal = world.find(&[name.into()]).unwrap();
            assert_eq!(nominal.name(), name);
            assert_eq!(nominal.base_type().unwrap().name(), carrier);
            assert_eq!(nominal.fields().unwrap().len(), 0);
            let roots = nominal.requires().unwrap().collect::<Vec<_>>();
            assert_eq!(roots.len(), 1);
            let mut pending = roots;
            let mut inputs = 0;
            while let Some(expression) = pending.pop() {
                if let Some(owner) = expression.validation_owner() {
                    assert_eq!(owner.identity(), nominal.identity());
                    inputs += 1;
                }
                pending.extend(expression.children());
            }
            assert_eq!(inputs, 1);
        }
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn resource_constraints_attachment_and_shared_row_fields_survive_import() {
    let graph = publish(
        "module Metadata {} world App {record Row {id:Integer} resource Items of Row target_name Metadata {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let row = world.find(&["Row".into()]).unwrap();
        let resource = world.find(&["Items".into()]).unwrap();
        assert_eq!(resource.row_type().unwrap().identity(), row.identity());
        let fields = resource.resource_fields().unwrap().collect::<Vec<_>>();
        assert_eq!(
            fields[0].identity(),
            row.fields().unwrap().next().unwrap().identity()
        );
        assert_eq!(resource.identity_paths().unwrap(), &[vec!["id".to_owned()]]);
        let constraints = resource.constraints().unwrap().collect::<Vec<_>>();
        assert_eq!(constraints.len(), 1);
        assert_eq!(constraints[0].kind(), "unique_clause");
        assert_eq!(constraints[0].origin().unwrap().file, "main.garns");
        let attachment = resource.target_name().unwrap();
        assert_eq!(attachment.module().name(), "Metadata");
        assert_eq!(
            attachment.module().identity(),
            world.find(&["Metadata".into()]).unwrap().identity()
        );
        assert_eq!(attachment.owner_path(), resource.path());
        assert!(attachment.origin().is_some());
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn nominal_resource_row_keeps_identity_and_uses_carrier_fields() {
    let graph = publish(
        "world App {record Row {id:Integer} type Alias=Row resource Items of Alias {identity(id) supplied}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let alias = world.find(&["Alias".into()]).unwrap();
        let row = world.find(&["Row".into()]).unwrap();
        let resource = world.find(&["Items".into()]).unwrap();
        assert_eq!(resource.row_type().unwrap().identity(), alias.identity());
        assert_eq!(alias.base_type().unwrap().identity(), row.identity());
        assert_eq!(
            resource
                .resource_fields()
                .unwrap()
                .next()
                .unwrap()
                .identity(),
            row.fields().unwrap().next().unwrap().identity()
        );
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn parameter_defaults_keep_checked_expression_and_parameter_links() {
    let graph = publish(
        "world App {predicate p(x:Integer default 1,y:Integer default x)=x+y>0} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let callable = graph.worlds().next().unwrap().find(&["p".into()]).unwrap();
        let parameters = callable.parameters().unwrap().collect::<Vec<_>>();
        let first = parameters[0].default_expression().unwrap();
        let second = parameters[1].default_expression().unwrap();
        assert_ne!(first.identity(), second.identity());
        assert_ne!(first.identity(), callable.body().unwrap().identity());
        let mut pending = vec![second];
        let mut shared = false;
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                if reference.name() == "x" {
                    assert_eq!(reference.identity(), parameters[0].identity());
                    shared = true;
                }
            }
            pending.extend(expression.children());
        }
        assert!(shared);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn record_field_defaults_and_policies_preserve_checked_roots_and_field_references() {
    let graph = publish(
        "world App {record Row {id:Integer default 1 other:Integer default id assigned 2 on create}} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let id = world.find(&["Row".into(), "id".into()]).unwrap();
        let other = world.find(&["Row".into(), "other".into()]).unwrap();
        assert_eq!(id.default_expressions().len(), 1);
        assert_eq!(id.policy_expressions().len(), 0);
        let defaults = other.default_expressions().collect::<Vec<_>>();
        let policies = other.policy_expressions().collect::<Vec<_>>();
        assert_eq!(defaults.len(), 1);
        assert_eq!(policies.len(), 1);
        assert_ne!(defaults[0].identity(), policies[0].identity());
        let mut pending = defaults;
        let mut references = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                references.push(reference.identity());
            }
            pending.extend(expression.children());
        }
        assert_eq!(references, vec![id.identity()]);
        let mut pending = policies;
        let mut values = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(value) = expression.runtime_literal() {
                values.push(value.clone());
            }
            pending.extend(expression.children());
        }
        assert_eq!(
            values,
            vec![garns_resolver::resolved_graph::RuntimeLiteral::Decimal {
                negative: false,
                coefficient: "2".into(),
                exponent: "0".into()
            }]
        );
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn imported_refinements_cannot_borrow_another_types_validation_input() {
    let graph = publish(
        "world App {type Positive=Integer requires $ >= 0 intent Label:Text requires $ != \"\"} create App as app build mainBuild {world app}",
    );
    let mut document: serde_json::Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    let nodes = document["nodes"].as_object_mut().unwrap();
    let positive = nodes
        .iter()
        .find(|(_, node)| {
            node["tag"] == "declaration" && node["name"] == "Positive" && node["view"] == "type"
        })
        .unwrap()
        .0
        .clone();
    let label_requires = nodes
        .values()
        .find(|node| {
            node["tag"] == "declaration" && node["name"] == "Label" && node["view"] == "type"
        })
        .unwrap()["details"]["requires"]
        .clone();
    nodes[&positive]["details"]["requires"] = label_requires;
    assert_eq!(
        ResolvedGraph::from_json(&document.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn target_attachment_cannot_be_relinked_to_a_created_module() {
    let graph = publish(
        "module Metadata {} create Metadata as selected world App {record Row {id:Integer} resource Items of Row target_name Metadata {identity(id) supplied}} create App as app build mainBuild {world app}",
    );
    let mut document: serde_json::Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    let nodes = document["nodes"].as_object_mut().unwrap();
    let selected_alias = nodes
        .values()
        .find(|node| {
            node["tag"] == "declaration" && node["name"] == "selected" && node["kind"] == "instance"
        })
        .unwrap();
    let created = selected_alias["alias_target"].clone();
    let attachment = nodes
        .values_mut()
        .find(|node| node["tag"] == "target_attachment")
        .unwrap();
    attachment["module"] = created;
    assert_eq!(
        ResolvedGraph::from_json(&document.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn checked_carrier_arguments_and_builtin_validator_links_are_retained() {
    let graph = publish(
        "world App {type Words=list[Text] type Maybe=optional[null] intent Label:Text requires length($)>=1} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        for (name, constructor, element) in
            [("Words", "list", "Text"), ("Maybe", "optional", "null")]
        {
            let carrier = world.find(&[name.into()]).unwrap().base_type().unwrap();
            assert_eq!(carrier.name(), constructor);
            assert_eq!(carrier.arguments().len(), 1);
            assert_eq!(
                carrier
                    .arguments()
                    .next()
                    .unwrap()
                    .declaration()
                    .unwrap()
                    .name(),
                element
            );
        }
        let label = world.find(&["Label".into()]).unwrap();
        let mut pending = label.requires().unwrap().collect::<Vec<_>>();
        let mut calls = 0;
        while let Some(expression) = pending.pop() {
            if let Some(callee) = expression.callee() {
                assert_eq!(callee.name(), "length");
                assert_eq!(callee.implementation_kind(), Some("builtin"));
                assert!(callee.body().is_none());
                assert_eq!(
                    callee.identity(),
                    world.find(&["length".into()]).unwrap().identity()
                );
                calls += 1;
            }
            pending.extend(expression.children());
        }
        assert_eq!(calls, 1);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn captured_file_declarations_are_completed_without_changing_lookup_sources() {
    let graph = publish(
        "alias Label=Text representation_catalogue Catalogue {} world App {} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let label = world.lookup_path(&["Label".into()]).unwrap().unwrap();
        assert_eq!(label.kind().as_str(), "builtin_type");
        assert_eq!(label.name(), "Text");
        let catalogue = world.lookup_path(&["Catalogue".into()]).unwrap().unwrap();
        assert_eq!(catalogue.kind().as_str(), "representation_catalogue");
        assert!(catalogue.base_type().is_none());
        assert!(catalogue.parameters().is_none());
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn constant_reference_public_identity_is_value_semantic_and_origins_are_occurrences() {
    let live = publish(
        "world App[value N:Integer,value M:Integer] {concept Positive=evaluate(N>M and N>M)} create App[1,0] as app build mainBuild {world app}",
    );
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let condition = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Positive".into()])
            .unwrap()
            .condition()
            .unwrap();
        let mut pending = vec![condition];
        let mut values = std::collections::BTreeMap::<String, Vec<_>>::new();
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                if let Some(value) = reference.constant_value() {
                    values
                        .entry(format!("{:?}", value.constant()))
                        .or_default()
                        .push((reference.identity(), reference.origin().cloned()));
                }
            }
            pending.extend(expression.children());
        }
        assert_eq!(values.len(), 2);
        let identities = values
            .values()
            .map(|uses| {
                assert_eq!(uses.len(), 2);
                assert_eq!(uses[0].0, uses[1].0);
                assert_ne!(uses[0].1, uses[1].1);
                uses[0].0.clone()
            })
            .collect::<Vec<_>>();
        assert_ne!(identities[0], identities[1]);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn interface_value_and_format_contracts_keep_checked_fields_and_carriers() {
    let live = publish("world App {context C {id:Text} trait T {value:Integer} value V {nested:C} value Label=Text format F:Text {}} create App as app build mainBuild {world app}");
    let text = live.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&text).unwrap();
    for graph in [&live, &imported] {
        let world = graph.roots().next().unwrap().declaration().unwrap();
        for (name, kind, field_name, field_type) in [
            ("C", "context", "id", "Text"),
            ("T", "trait", "value", "Integer"),
            ("V", "value_type", "nested", "C"),
        ] {
            let declaration = world.find(&[name.into()]).unwrap();
            assert_eq!(declaration.kind().as_str(), kind);
            let fields = declaration.fields().unwrap().collect::<Vec<_>>();
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].name(), field_name);
            assert_eq!(fields[0].declared_type().unwrap().name(), field_type);
        }
        for name in ["Label", "F"] {
            assert_eq!(world.find(&[name.into()]).unwrap().base_type().unwrap().name(), "Text");
        }
    }
}

#[test]
fn short_circuited_literals_keep_payload_without_inventing_type_observations() {
    let live = publish("world App {concept Never=evaluate(false and (1.50e2 > 0))} create App as app build mainBuild {world app}");
    let imported = ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap();
    for graph in [&live, &imported] {
        let world = graph.roots().next().unwrap().declaration().unwrap();
        let condition = world.find(&["Never".into()]).unwrap().condition().unwrap();
        let mut pending = vec![condition];
        let mut numbers = Vec::new();
        while let Some(expression) = pending.pop() {
            pending.extend(expression.children());
            if let Some(literal) = expression.runtime_literal() {
                numbers.push((literal.clone(), expression.result_type()));
            }
        }
        assert_eq!(numbers.len(), 2);
        assert!(numbers.iter().all(|(_, ty)| ty.is_none()));
        assert!(numbers.iter().any(|(literal, _)| matches!(literal,
            garns_resolver::resolved_graph::RuntimeLiteral::Decimal { coefficient, exponent, .. }
            if coefficient == "150" && exponent == "0")));
    }
}
