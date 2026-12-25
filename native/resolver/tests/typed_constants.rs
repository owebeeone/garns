use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

const SOURCE: &str = r#"
module Meter {
 public intent Amount: Integer requires $ >= 0
 public intent Rate: Integer requires $ >= 0 and $ <= 100
 public intent Product: Integer requires $ >= 0
 public const Full: Rate = 100
 public operator *(Amount,Rate): Product
 public operator +(Amount,Amount): Amount
 public record R { id: Text used: Amount cap: Amount rate: Rate }
 public resource Rows of R {identity(id) supplied}
 requires task notify(id: Text)
 public query due() {from Rows as r where r.used * Full >= r.cap * r.rate show id = r.id}
 public operation add(r: identity[Rows], n: Amount) {
 effects {set r {used = r.used + n}}
 after_commit {if r.used * Full >= r.cap * r.rate {enqueue notify {id = r.id}}}
 }
}
world W { public create Meter as meter }
create W as w build mainBuild {world w}
"#;

fn check(src: &str, pass: bool) {
    let parser = Parser::embedded().unwrap();
    let files = [("a.garns".into(), src.into())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for r in [
        docs.check(false, 128).unwrap(),
        docs.check(true, 128).unwrap(),
        docs.analyze("a.garns", 128).unwrap(),
    ] {
        assert_eq!(r["passed"], pass, "{src} {:#?}", r["diagnostics"]);
    }
    if pass {
        let text = docs
            .checked_graph("a.garns", 128)
            .unwrap()
            .to_json()
            .unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
            text
        );
    }
}

#[test]
fn typed_scale_in_both_phases() {
    check(SOURCE, true);
    check(&SOURCE.replace("= 100", "= 0"), true);
    check(&SOURCE.replace("used = r.used + n", "rate = Full"), true);
    check(&SOURCE.replace("* Full", "* 100"), false);
    check(&SOURCE.replace("Full: Rate", "Full: Integer"), false);
    check(
        &SOURCE.replace(
            "public create Meter as meter",
            "public create Meter as meter public create Meter as second",
        ),
        true,
    );
}

#[test]
fn constants_are_checked_even_without_a_use() {
    for (literal, pass) in [
        ("Rate = 100", true),
        ("Rate = 0", true),
        ("Rate = -1", false),
        ("Rate = 101", false),
        ("Text = 100", false),
        ("optional[Rate] = 100", false),
        ("Integer = -999999999999999999999999999999", true),
        ("Integer = 1.5", false),
    ] {
        check(&format!("module M {{public intent Rate: Integer requires $ >= 0 and $ <= 100 public const C: {literal}}}
           world W {{public create M as m}} create W as w build mainBuild {{world w}}"),pass);
    }
}

#[test]
fn constrained_alias_and_grouped_bounds() {
    let src = "module M {public type Rate = Integer requires $ <= 1 public const C: Rate = 100}
           world W {public create M as m} create W as w build mainBuild {world w}";
    check(src, false);
    for guard in ["($) <= 100", "100 >= ($)", "0 <= (($)) and ($) <= (100)"] {
        let grouped = src.replace(
            "type Rate = Integer requires $ <= 1",
            &format!("intent Rate: Integer requires {guard}"),
        );
        check(&grouped, true);
        check(&grouped.replace("C: Rate = 100", "C: Rate = 101"), false);
    }
}
