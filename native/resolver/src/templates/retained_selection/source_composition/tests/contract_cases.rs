use super::*;

#[test]
fn absent_declared_result_is_distinct_from_an_inferred_body_type() {
    for (base, local, expected) in [
        ("derived P=1", "derived P=\"child\"", None),
        ("contextual P(x:Text)=x", "contextual P(y:Text)=1", None),
        (
            "contextual P(x:Text)=x",
            "contextual P(y:Integer)=1",
            Some("E_OVERRIDE_CONTRACT"),
        ),
        ("module P {}", "module P {}", None),
    ] {
        selected(
            &format!(
                "module Base {{public replaceable {base}}} module Child inherits Base {{public override {local}}} create Child as child module Test {{alias Selected=child}}"
            ),
            |s, child, owner| {
                for _ in 0..2 {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                }
            },
        );
    }
}

#[test]
fn final_authority_is_retained_exactly_as_the_authored_contract_requires() {
    for (clause, expected) in [
        ("authority {true}", Some("E_FINAL_CLAUSE")),
        ("final authority {false}", None),
        ("final authority {false} authority {true}", None),
    ] {
        selected(
            &format!(
                "module Base {{public replaceable operation write() {{final authority {{false}}}}}} module Child inherits Base {{public override operation write() {{{clause}}}}} create Child as child module Test {{alias Selected=child}}"
            ),
            |s, child, owner| {
                for _ in 0..2 {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                }
            },
        );
    }
}

#[test]
fn collection_override_contracts_keep_keys_context_and_actual_key_types() {
    for (base, local, expected) in [
        ("source S of R {key(id)}", "source S of R {key(id)}", None),
        (
            "source S of R {key(id)}",
            "source S of R {key(tag)}",
            Some("E_OVERRIDE_CONTRACT"),
        ),
        (
            "source S of R {key(id)}",
            "source S of Other {key(id)}",
            Some("E_OVERRIDE_CONTRACT"),
        ),
        (
            "view V of R {key(id) select {from Input as row show id=row.id,tag=row.tag}}",
            "contextual view V of R {key(id) select {from Input as row show id=row.id,tag=row.tag}}",
            Some("E_OVERRIDE_CONTRACT"),
        ),
        (
            "view V of R {key(id) select {from Input as row show id=row.id,tag=row.tag}}",
            "view V of R {key(id) select {from Input as row show id=row.id,tag=row.tag}}",
            None,
        ),
    ] {
        selected(
            &format!(
                "module Base {{public record R {{id:Text tag:Text}} public record Other {{id:Integer tag:Text}} public source Input of R {{key(id)}} public replaceable {base}}} module Child inherits Base {{public override {local}}} create Child as child module Test {{alias Selected=child}}"
            ),
            |s, child, owner| {
                for _ in 0..2 {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                }
            },
        );
    }
}

#[test]
fn generic_override_contracts_use_actual_abstract_alias_bodies_without_applying() {
    for (base, local, expected) in [
        (
            "type Item[type T]=list[T]",
            "type Item[type U]=list[U]",
            None,
        ),
        (
            "type Item[type T]=Text",
            "type Item[type U]=Integer",
            Some("E_OVERRIDE_CONTRACT"),
        ),
        ("module Item[type T] {}", "module Item[type U] {}", None),
    ] {
        selected(
            &format!(
                "module Base {{public replaceable {base}}} module Child inherits Base {{public override {local}}} create Child as child module Test {{alias Selected=child}}"
            ),
            |s, child, owner| {
                let before = s.source_application_events().count();
                for _ in 0..2 {
                    let view = s.core.symbol(owner);
                    let result =
                        s.composition_scheduled(child, view.origin.node().unwrap(), view.scope);
                    if let Some(code) = expected {
                        assert_eq!(result.unwrap_err().code, code);
                    } else {
                        result.unwrap();
                    }
                    assert_eq!(s.store.counters.instances, 1);
                }
                // Alias-body list applications are actual authored applications;
                // the generic Item families themselves are never applied here.
                for event in s.source_application_events().skip(before) {
                    if let Term::Family { symbol, .. }
                    | Term::Nominal { symbol, .. }
                    | Term::Bound { symbol, .. } = s.store.term(event.receiver)
                    {
                        assert_ne!(s.core.symbol(*symbol).name, "Item");
                    }
                }
            },
        );
    }
}
