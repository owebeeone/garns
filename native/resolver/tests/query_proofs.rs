//! Open query proofs must keep the formal receiver of each resource.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(body: &str) -> Value {
    let source = format!(
        "module Data {{
        public record R {{id:Text}}
        public resource Rows of R {{identity(id) supplied}}
        public record Edge {{id:Text identity owner:identity[Rows]}}
        public resource Edges of Edge {{identity(id) supplied}}
    }}
    module Reads[component A:Data, component B:Data] {{
        public signature Host {{ function lookup(key:identity[A.Rows]):Text }}
        requires context service:Host
        {body}
    }}"
    );
    strict(&source)
}

fn strict(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_string(), source.to_owned())];
    ApplicationDocuments::parse(&parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap()
}

#[test]
fn correlation_requires_the_promised_member_of_the_same_formal() {
    let q =
        "query find(key:identity[A.Rows]) {from A.Edges as e where e.owner==key show member=e.id}";
    let report = check(q);
    assert_eq!(
        report["exit_code"], 0,
        "{}",
        report["dependent_obligations"]
    );
    for changed in [
        q.replace("A.Rows", "B.Rows"),
        q.replace("e.id", "e.missing"),
        q.replace("e.owner", "e.id"),
    ] {
        let report = check(&changed);
        assert_eq!(report["exit_code"], 3, "{report}");
    }
}

#[test]
fn host_arguments_keep_the_symbolic_owner() {
    let q = "query find(key:identity[A.Rows]) {show service.lookup(key)}";
    let report = check(q);
    assert_eq!(
        report["exit_code"], 0,
        "{}",
        report["dependent_obligations"]
    );
    assert_eq!(check(&q.replace("A.Rows", "B.Rows"))["exit_code"], 3);
}

#[test]
fn nested_creations_use_the_selected_frame_without_crossing_formals() {
    let text = "module Data[type T] {
        public record R {id:T}
        public resource Rows of R {identity(id) supplied}
        public record Edge {id:T owner:optional identity[Rows]}
        public resource Edges of Edge {identity(id) supplied}
    }
    module Package { public create Data[Text] as First public create Data[Text] as Second }
    module Reads[component A:Package, component B:Package] {
        query find(key:identity[A.First.Rows], label:Text) {
            from A.First.Edges as e where e.owner==key and e.id==label
            show e.id order e.id descending
        }
    }";
    for template in [
        text.to_owned(),
        text.replace(":Package", ":Package.Surface"),
    ] {
        let r = strict(&template);
        assert_eq!(
            r["exit_code"], 0,
            "{} {}",
            r["dependent_obligations"], r["diagnostics"]
        );
        for altered in [
            template.replace("A.First.Rows", "A.Second.Rows"),
            template.replace("A.First.Rows", "B.First.Rows"),
            template.replace("label:Text", "label:Integer"),
            template.replace("order e.id", "order e.bad"),
            template.replace("public create", "private create"),
        ] {
            assert_eq!(strict(&altered)["exit_code"], 3, "{altered}");
        }
    }
}

#[test]
fn public_relationships_support_direct_identity_and_parameter_fields() {
    let text = "module Data {
        record Org {id:Integer} resource Orgs of Org {identity(id) supplied}
        record User {id:Integer identity org:optional Orgs}
        resource Users of User {identity(id) supplied}
        record Task {id:Integer identity org:Orgs identity owner:Users}
        resource Tasks of Task {identity(id) supplied}
    }
    module Reads[component A:Data] {
        query find(key:identity[A.Users], n:Integer) {
            from A.Tasks as t where t.owner==key and t.id==n show t bounded 1
        }
        query other(key:identity[A.Users]) {
            from A.Tasks as t where t.org==key.org show t
        }
    }";
    let r = strict(text);
    assert_eq!(
        r["exit_code"], 0,
        "{} {}",
        r["dependent_obligations"], r["diagnostics"]
    );
    for altered in [
        text.replace("key.org", "key.id"),
        text.replace("resource Tasks", "private resource Tasks"),
        text.replace("t.owner==key", "t.org==key"),
    ] {
        assert_eq!(strict(&altered)["exit_code"], 3, "{altered}");
    }
}

#[test]
fn read_only_sources_need_distinct_labels_and_never_supply_identities() {
    let text = "module Data { public record R {id:Text}
        public source Reports of R {key(id)} }
        module Bundle {public create Data as Store}
        module Reads[component A:Bundle] {
            query find(label:Text) {from A.Store.Reports as r where r.id==label show name=r.id}
        }";
    assert_eq!(strict(text)["exit_code"], 0);
    for altered in [
        text.replace("name=r.id", "name=r.id,name=r.id"),
        text.replace("name=r.id", "r.id"),
        text.replace("label:Text", "label:identity[A.Store.Reports]")
            .replace("r.id==label", "r.id==label.id"),
    ] {
        assert_eq!(strict(&altered)["exit_code"], 3, "{altered}");
    }
}

#[test]
fn concrete_applications_still_check_the_actual_provider() {
    let text = "module Data {
        public record R {id:Text}
        public resource Rows of R {identity(id) supplied}
        public record Edge {id:Text identity owner:identity[Rows]}
        public resource Edges of Edge {identity(id) supplied}
    }
    module Reads[component A:Data, component B:Data] {
        query find(key:identity[A.Rows]) {from A.Edges as e where e.owner==key show e.id}
    }
    world Demo {create Data as x create Data as y create Reads[x,y] as reads}
    create Demo as demo build mainBuild {world demo}";
    let parser = Parser::embedded().unwrap();
    for (source, passed) in [
        (text.to_owned(), true),
        (text.replace("A.Rows", "B.Rows"), false),
    ] {
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            assert_eq!(report["passed"], passed, "{}", report["diagnostics"]);
            if !passed {
                assert!(
                    report["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "E_TYPE")
                );
            }
        }
    }
}

#[test]
fn direct_host_reads_retain_the_provider_in_its_own_instance() {
    let source = "module M[type T] {
        public signature Lookup {function lookup(key:Text):Text}
        requires context service:Lookup
        public query read(key:Text) {show service.lookup(key)}
    }
    world W {create M[Text] as a create M[Text] as b}
    create W as w build mainBuild {world w}";
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_string(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for (report, count) in [
        (docs.check(true, 128).unwrap(), 5),
        (docs.analyze("main.garns", 128).unwrap(), 2),
    ] {
        assert_eq!(report["diagnostics"], serde_json::json!([]));
        let reads = report["read_dependencies"].as_array().unwrap();
        assert_eq!(reads.len(), count);
        let mut providers = std::collections::BTreeSet::new();
        let mut bound = 0;
        for read in reads {
            let direct = read["direct_dependencies"].as_array().unwrap();
            assert_eq!(direct.len(), 1);
            assert_eq!(direct[0]["name"], "service");
            assert_eq!(direct[0]["instance"], read["read"]["instance"]);
            let closure = read["dependency_closure"].as_array().unwrap();
            assert_eq!(closure.len(), 1);
            assert_eq!(closure[0]["reference_id"], direct[0]["reference_id"]);
            assert!(providers.insert(direct[0]["reference_id"].as_str().unwrap()));
            let concrete = !read["read"]["instance"].as_array().unwrap().is_empty();
            assert_eq!(read["fully_instantiated"], concrete);
            bound += usize::from(concrete);
        }
        assert_eq!(bound, if count == 5 { 4 } else { 2 });
    }
}
