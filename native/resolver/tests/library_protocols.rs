//! Whole-library bodies must be checked even without a selected world.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(source: &str, code: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source.into())]).unwrap();
    let report = docs.check(true, 128).unwrap();
    let errors = report["diagnostics"].as_array().unwrap();
    if let Some(code) = code {
        assert!(
            errors.iter().any(|d| d["code"] == code),
            "{source} {errors:?}"
        );
    } else {
        assert_eq!(report["exit_code"], 0, "{source} {report}");
    }
}
fn examples(source: &str, variants: &[(&str, &str, &str)]) {
    check(source, None);
    for &(before, after, code) in variants {
        assert!(source.contains(before));
        check(&source.replace(before, after), Some(code));
    }
}
const STORE: &str =
    "public record Shape {id:Text} public resource Items of Shape {identity(id) supplied}";

#[test]
fn local_list_precedes_template_and_intrinsic() {
    examples(
        "module Batch[type T] {} module Test {
        public predicate valid(Batch:list[Integer])=Batch[0]>0
        public predicate probe(identity:list[Integer])=supports(identity[1/0]+1)
        public predicate literal()=[2,3][1]>0
        public intent Positive:Integer requires every lower in [0] {$ > lower}
    }",
        &[
            ("Batch[0]", "Batch[false]", "E_INDEX_TYPE"),
            ("1/0", "1,0", "E_ARITY"),
            ("2,3", "2,false", "E_TYPE"),
            ("$ > lower", "$ > unknownBound", "E_NAME"),
        ],
    );
}
#[test]
fn governed_targets_need_keyed_resources() {
    examples(
        &format!(
            "module Data {{{STORE}
        public intent Link[target D:resource]:identity[D] {{existence governed}}
        public record Box {{entry:Link[Items]}}
        public predicate test(b:Box)=b.entry.id==\"ok\"}}"
        ),
        &[
            ("entry.id", "entry.missing", "E_MEMBER"),
            (
                "resource Items of Shape {identity(id) supplied}",
                "keyless resource Items of Shape {}",
                "E_CONSTRAINT",
            ),
        ],
    );
}
#[test]
fn catalogue_domains_follow_aliases() {
    examples("module Lookup {public record Row {name:Text} public resource Data of Row {
        identity(name) supplied catalogue keyed {domain(name); value row; membership all; cardinality partial_function}}
        public alias Index=Data.keyed; public alias Other=Index;
        public predicate test()=Other[\"a\"].name==\"b\"}",
        &[("domain(name)","domain(missing)","E_MEMBER"),("Other[\"a\"]","Other[2]","E_INDEX_TYPE"),("].name","].unknown","E_MEMBER")]);
}
#[test]
fn context_dependencies_and_collection_data() {
    let source="module Directory {
        public record Entry {id:Text} public source S of Entry {key(id)}
        public source Extra of Entry {key(id)}
        public extern context Access {enabled:Boolean}
        public policy Permit:Access.enabled
        public contextual view V of Entry {key(id) depends {S;Access} authority {Permit} select {from S as e show id=e.id}}
        public query all() {depends {V;Extra} select {V}}}";
    examples(
        source,
        &[
            ("S;Access", "S", "E_DEPENDS_MISSING"),
            ("V;Extra", "Extra", "E_DEPENDS_MISSING"),
            ("V;Extra", "Entry", "E_DEPENDS_ROOT"),
            ("contextual view", "view", "E_VIEW_CONTEXT"),
            ("all()", "all(c:Access)", "E_HOST_EVIDENCE_INPUT"),
        ],
    );
    check("module Directory {public extern context Access {enabled:Boolean}
        public record Data {proof:Access} public record Entry {id:Text nested:optional list[Data]} public source S of Entry {key(id)}}",Some("E_COLLECTION_DATA"));
}
#[test]
fn authority_and_policy_override_contracts() {
    examples("module Base {public replaceable policy Ready(k:Text):true public replaceable operation apply() {final authority {false}}}
    module Child inherits Base {public override policy Ready(k:Text):false public override operation apply() {final authority {false}}}",
    &[("Ready(k:Text):false","Ready(k:Integer):false","E_OVERRIDE_CONTRACT"),("override operation apply() {final authority","override operation apply() {authority","E_FINAL_CLAUSE"),("authority {false}","authority {unknown}","E_NAME")]);
}
#[test]
fn policy_identity_uses_the_definition_instance() {
    examples(
        &format!(
            "module Data {{{STORE} public policy Check(item:identity[Items]):true}}
      create Data as a create Data as b module Port[policy P:context(a.Items)] {{}}
      module Other[target D:resource,policy P:row(D)] {{}}
      create Port[a.Check] as left create Other[b.Items,b.Check] as right"
        ),
        &[
            ("Port[a.Check]", "Port[b.Check]", "E_CONSTRAINT"),
            ("b.Items,b.Check", "b.Items,a.Check", "E_CONSTRAINT"),
        ],
    );
}
#[test]
fn evidence_methods_and_contextual_fields() {
    examples(
        "module Services {public extern signature Proof {function valid():Boolean}
        public extern context Access {token:Proof} requires context trusted:Access
        public predicate good()=trusted.token.valid()
        public enum Kind {yes,no} public signature Host {function allows(k:Kind):Boolean}
        public member h:Host public predicate permitted()=h.allows(yes)
        protected contextual label(input:{name:Text})=input.name}",
        &[
            ("token.valid()", "token.absent()", "E_MEMBER"),
            ("allows(yes)", "allows(unknown)", "E_NAME"),
            ("input.name", "input.id", "E_MEMBER"),
        ],
    );
    check(
        "module Services {public extern signature Proof {function valid():Boolean} public operation leak(p:Proof) {}}",
        Some("E_HOST_EVIDENCE_INPUT"),
    );
}
#[test]
fn inverse_presence_is_not_a_scalar_projection() {
    let source=format!("module Family {{{STORE}
        public record Child {{id:Text identity parent:identity[Items] {{inverse children}}}}
        public resource Children of Child {{identity(id) supplied}}
        public predicate linked(p:identity[Items])=present(p.children.id)}} create Family as a create Family as b");
    examples(
        &source,
        &[
            ("p.children.id", "p.other.id", "E_MEMBER"),
            ("present(p.children.id)", "p.children.id==\"x\"", "E_TYPE"),
        ],
    );
}
#[test]
fn projection_and_filter_scope() {
    examples(&format!("module Search {{{STORE}
        public extern context Access {{identity entry:identity[Items] {{optional}}}}
        public query mine() {{select {{Access.entry with id}}}}
        public query both() {{select {{union {{Items show row,tag=\"a\"; Items show row,tag=\"b\"}} order tag,identity}}}}
        public query filtered() {{final filter {{row.id==\"x\"}} select {{Items as row show row}}}}}}"),
        &[("with id","with absent","E_MEMBER"),("order tag","order absent","E_NAME"),("row.id","row.missing","E_MEMBER")]);
}
#[test]
fn mapping_iteration_and_operation_results_are_local() {
    examples(&format!("module Edits {{{STORE}
        public operation map(names:set[Text]) {{effects {{replace Items where row.id==\"x\" with input.names mapped {{id=item}}}}}}
        public operation prune() {{effects {{let found=Items where row.id==\"x\"; for each entry in found {{remove entry}}}}}}
        public operation echo(word:Text) {{returns {{word}}}}}}"),
        &[("names:set[Text]","names:set[Integer]","E_TYPE"),("remove entry","remove found","E_NAME"),("returns {word}","returns {entry}","E_NAME")]);
}
#[test]
fn release_roles_are_external_links() {
    examples("module Media {public extern resource Blob {identity Text}
        public record Shape {id:Text identity thumb:identity[Blob] {}}
        public resource Images of Shape {identity(id) supplied}
        public operation clear(image:identity[Images]) {effects {release_objects {row=input.image,roles={thumb}}}}}",
        &[("roles={thumb}","role=id","E_OBJECT_ROLE"),("roles={thumb}","role=absent","E_MEMBER")]);
}
#[test]
fn workflow_scopes_and_enqueue_receipts() {
    examples(&format!("module Jobs {{{STORE}
        requires pure function formatKey(key:Text):Text
        requires task Send(key:Text) unique_active(key)
        public workflow Insert(key:Text) {{unique_active(key) request_digest exact(key)
        step format:Text=formatKey(input.key) complete {{let item=new Items {{id=format.result}}; publish item and workflow_receipt atomically; release active key}}}}
        public operation run(key:Text) {{effects {{let receipt=enqueue Insert {{key=input.key}}}} returns {{receipt}}}}
        public operation send(key:Text) {{effects {{let ticket=enqueue Send {{key=input.key}}}} returns {{ticket}}}}}}"),
        &[("formatKey(input.key)","unknown(input.key)","E_NAME"),("format.result","format.missing","E_NAME"),("returns {receipt}","returns {ticket}","E_NAME"),("Send {key=input.key}","Send {key=false}","E_TYPE")]);
}
#[test]
fn queue_branches_check_both_status_and_assignments() {
    examples("module Jobs {public enum Stage {pending,running,stopped} public record Job {id:Text status:Stage detail:Text time:Integer}
        public resource Queue of Job {identity(id) supplied}
        public coordination Control for Queue {request_identity(id) active_unique(id) when present(id) reclaim {
        if attempts_remaining {set pending} else {set stopped,detail=attempts_exhausted,time=transaction_time()}}}}",
        &[("set pending","set unknown","E_MEMBER"),("detail=attempts","absent=attempts","E_MEMBER"),("time:Integer","time:Text","E_TYPE")]);
}

#[test]
fn adopted_profile_requires_the_trusted_selected_context() {
    examples(&format!("module Contract {{public extern context Shape {{flag:Boolean}} requires context Owner:Shape public profile Check[target D:resource] {{}}}}
      module Users {{{STORE} public extern context First {{flag:Boolean}} public extern context Second {{flag:Boolean}}
      use context First as Owner adopt Items using Contract.Check[Items] {{context Owner=Owner; export none}}}}"),
      &[("Owner=Owner","Owner=Second","E_CONTEXT_IDENTITY"),("extern context First","context First","E_CONTEXT_TRUST"),("Owner=Owner","Owner=Unknown","E_NAME")]);
}

#[test]
fn runtime_evidence_is_not_a_compile_time_constant() {
    check(
        "module Inputs {public value Flags {enabled:Boolean} requires value supplied:Flags}
           module Test[value F:Inputs.Flags] {public predicate available()=F.enabled}
           create Test[Inputs.supplied] as app",
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn inherited_parameter_types_are_resolved_in_their_own_scopes() {
    for visibility in ["private", "public"] {
        examples(&format!("module Base {{{visibility} alias Data=Text; public replaceable policy Check(x:Data):true}}
          module Child inherits Base {{public alias Data=Text; public override policy Check(x:Data):false}}"),
          &[("public alias Data=Text; public override","public alias Data=Integer; public override","E_OVERRIDE_CONTRACT")]);
    }
    check(
        "module Base {public alias Data=Text; public replaceable policy P(x:Data):true}
      module Child inherits Base {public override policy P(x:Text):true}",
        None,
    );
    examples("module Base {public replaceable policy P(x:Integer):true}
       module Via inherits Base {} module Child inherits Via {public override policy P(x:Integer):false}",
       &[("P(x:Integer):false","P(x:Text):false","E_OVERRIDE_CONTRACT")]);
    examples("module Base {private type Data=Text public replaceable policy Allow(x:Data):true}
      module Child inherits Base {public type Local=Text public override policy Allow(x:Local):false}",
      &[("Local=Text","Local=Integer","E_OVERRIDE_CONTRACT")]);
    check("module Base {private type Data=Text public replaceable policy Allow(x:Data):true}
      module Child inherits Base {public type Data=Integer public override policy Allow(x:Data):false}",Some("E_OVERRIDE_CONTRACT"));
    examples(
        "module Base[type T] {public replaceable policy Allow(x:T):true}
      module Child inherits Base[Text] {public override policy Allow(x:Text):false}",
        &[("Base[Text]", "Base[Integer]", "E_OVERRIDE_CONTRACT")],
    );
}
#[test]
fn policy_parameter_names_shadow_evidence() {
    examples(
        "module Data {public extern context Access {enabled:Boolean}
       public policy Allow(key:Text):Access.enabled}",
        &[("key:Text", "Access:Text", "E_TYPE")],
    );
}
#[test]
fn policy_targets_are_checked_without_a_consumer() {
    for target in [
        "row(true)",
        "context(Integer)",
        "row(Text)",
        "context(false)",
    ] {
        check(
            &format!("module Slot[policy Check:{target}] {{}}"),
            Some("E_CONSTRAINT"),
        );
    }
    check(
        "module Data {public record R {id:Text} public keyless resource Rows of R {}}
        module Slot[policy Check:row(Data.Rows)] {}",
        Some("E_CONSTRAINT"),
    );
}
#[test]
fn task_key_must_be_rooted_at_a_task_parameter() {
    examples("module Jobs {requires task Send(key:Text) unique_active(key)
       public operation send(key:Text) {effects {let ticket=enqueue Send {key=input.key}} returns {ticket}}}",
       &[("unique_active(key)","unique_active(absent)","E_NAME"),
       ("unique_active(key)","unique_active(Text)","E_NAME"),
       ("unique_active(key)","unique_active(key.missing)","E_MEMBER")]);
}
#[test]
fn unions_preserve_runtime_evidence_boundaries() {
    for ty in [
        "Access|Text",
        "Text|Access",
        "list[Wrapped]",
        "optional list[Text|Access]",
    ] {
        let prefix = "module Data {public extern context Access {enabled:Boolean} public type Wrapped=Access|Integer";
        check(
            &format!("{prefix} public operation leak(x:{ty}) {{returns {{x}}}}}}"),
            Some("E_HOST_EVIDENCE_INPUT"),
        );
        check(
            &format!(
                "{prefix} public record Entry {{id:Text data:{ty}}} public source Entries of Entry {{key(id)}}}}"
            ),
            Some("E_COLLECTION_DATA"),
        );
    }
    check(
        "module Data {public operation echo(x:Integer|Text) {returns {x}} public record Entry {id:Text data:Integer|Text} public source Entries of Entry {key(id)}}",
        None,
    );
}

#[test]
fn open_override_contracts_survive_transitive_substitution_and_creation() {
    let parser = Parser::embedded().unwrap();
    for (kind, body) in [("operation", "{}"), ("policy", ":true")] {
        for (parents, base) in [
            ("", "Base[U]"),
            ("module Via[type V] inherits Base[V] {}", "Via[U]"),
        ] {
            for creation in ["", " create Child[Integer] as app"] {
                for (parent, child, valid) in [
                    ("Text", "Text", true),
                    ("T", "U", true),
                    ("T", "Integer", false),
                    ("Integer", "U", false),
                    ("Integer", "Text", false),
                ] {
                    let source=format!("module Base[type T] {{public replaceable {kind} P(k:{parent}){body}}} {parents}
                        module Child[type U] inherits {base} {{public override {kind} P(k:{child}){body}}}{creation}");
                    let docs =
                        ApplicationDocuments::parse(&parser, &[("main".into(), source.clone())])
                            .unwrap();
                    for strict in [false, true] {
                        let report = docs.check(strict, 128).unwrap();
                        if valid {
                            assert_eq!(report["exit_code"], 0, "{source} {report}");
                        } else {
                            assert!(
                                report["diagnostics"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .any(|d| d["code"] == "E_OVERRIDE_CONTRACT"),
                                "{source} {report}"
                            );
                        }
                    }
                }
            }
        }
    }
}
