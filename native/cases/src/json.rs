//! JSON form of cases and observations, and the replay protocol.
//!
//! Case file: one case per `.json` file, `{"format": 1, "documents": [{"path", "text"}],
//! "session": {"max_depth", "verify_deferred_composition"}, "script": [step],
//! "order": "unclassified" | "independent" | "oracle_order_dependent",
//! "agreeing" (order-dependent only): ["<order>:cold" | "<order>:warm", ...],
//! "provenance": "authored" | {"file", "name", "session"}, "rule": null | text,
//! "status": "captured" | "authoritative" | "reviewed", "complete": bool}`.
//!
//! Replay protocol: an engine process reads one whole request from stdin,
//! `{"case": case, "order": "recorded" | "reverse" | "one_session_per_query"}`, runs it
//! with `order::replay`, then writes one response to stdout,
//! `{"cold": [observed], "warm": [observed]}` or `{"error": text}`, and exits 0.
//! Observed: `{"result": {"term": text} | {"stated": text} | {"error": {"code", "file",
//! "line", "column", "related": [{"file", "line", "column"}], "message"}}, "class",
//! "equivalent_to", "dependent"}`. Step: `{"step": "query" | "apply", "query": {"file", "line", "column",
//! "alias"}, "environment", "expected", "receiver" (apply only)}` or
//! `{"step": "set_param", "max_depth" | "verify_deferred_composition"}`.

use crate::order::{Order, Passes, Run};
use crate::*;
use serde_json::{Value, json};

pub type Result<T> = std::result::Result<T, String>;

pub const FORMAT: u64 = 1;

const STATUSES: [(&str, CaseStatus); 3] = [
    ("captured", CaseStatus::Captured),
    ("authoritative", CaseStatus::Authoritative),
    ("reviewed", CaseStatus::Reviewed),
];
const ORDERS: [(&str, Order); 3] = [
    ("recorded", Order::Recorded),
    ("reverse", Order::Reverse),
    ("one_session_per_query", Order::OneSessionPerQuery),
];

fn name<T: PartialEq>(table: &[(&'static str, T)], value: &T) -> &'static str {
    table.iter().find(|(_, v)| v == value).map_or("", |(n, _)| n)
}

fn pick<T: Copy>(table: &[(&str, T)], v: &Value, key: &str) -> Result<T> {
    let text = string(v, key)?;
    table.iter().find(|(n, _)| *n == text).map(|(_, t)| *t).ok_or_else(|| format!("`{key}`: unknown `{text}`"))
}

fn field<'a>(v: &'a Value, key: &str) -> Result<&'a Value> {
    v.get(key).ok_or_else(|| format!("missing `{key}`"))
}

fn string(v: &Value, key: &str) -> Result<String> {
    field(v, key)?.as_str().map(str::to_owned).ok_or_else(|| format!("`{key}` is not text"))
}

fn optional(v: &Value, key: &str) -> Result<Option<String>> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => string(v, key).map(Some),
    }
}

fn number(v: &Value, key: &str) -> Result<u64> {
    field(v, key)?.as_u64().ok_or_else(|| format!("`{key}` is not a count"))
}

fn small(v: &Value, key: &str) -> Result<u32> {
    u32::try_from(number(v, key)?).map_err(|_| format!("`{key}` is too large"))
}

fn flag(v: &Value, key: &str) -> Result<bool> {
    field(v, key)?.as_bool().ok_or_else(|| format!("`{key}` is not a boolean"))
}

fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    field(v, key)?.as_array().ok_or_else(|| format!("`{key}` is not a list"))
}

fn each<T>(v: &Value, key: &str, decode: impl Fn(&Value) -> Result<T>) -> Result<Vec<T>> {
    array(v, key)?.iter().map(decode).collect()
}

fn site(file: &str, line: u32, column: u32) -> Value {
    json!({"file": file, "line": line, "column": column})
}

pub fn observed_to_json(o: &Observed) -> Value {
    let result = match &o.result {
        Rendered::Term(term) => json!({"term": term}),
        Rendered::Stated(stated) => json!({"stated": stated}),
        Rendered::Error(d) => {
            let related: Vec<Value> = d.related.iter().map(|(f, l, c)| site(f, *l, *c)).collect();
            let mut error = site(&d.file, d.line, d.column);
            error["code"] = json!(d.code);
            error["related"] = json!(related);
            error["message"] = json!(d.message);
            json!({ "error": error })
        }
    };
    json!({"result": result, "class": o.class, "equivalent_to": o.equivalent_to, "dependent": o.dependent})
}

fn related(v: &Value) -> Result<(String, u32, u32)> {
    Ok((string(v, "file")?, small(v, "line")?, small(v, "column")?))
}

pub fn observed_from_json(v: &Value) -> Result<Observed> {
    let result = field(v, "result")?;
    let result = match result.get("error") {
        None if result.get("stated").is_some() => Rendered::Stated(string(result, "stated")?),
        None => Rendered::Term(string(result, "term")?),
        Some(e) => Rendered::Error(DiagnosticView {
            code: string(e, "code")?,
            file: string(e, "file")?,
            line: small(e, "line")?,
            column: small(e, "column")?,
            related: each(e, "related", related)?,
            message: string(e, "message")?,
        }),
    };
    let equivalent_to = each(v, "equivalent_to", |c| c.as_u64().and_then(|c| u32::try_from(c).ok()).ok_or("bad class".to_owned()))?;
    Ok(Observed { result, class: small(v, "class")?, equivalent_to, dependent: flag(v, "dependent")? })
}

fn query_to_json(q: &QueryRef, env: &EnvRef, expected: &Observed) -> Value {
    let mut out = site(&q.file, q.line, q.column);
    out["alias"] = json!(q.alias);
    json!({"query": out, "environment": env, "expected": observed_to_json(expected)})
}

fn step_to_json(step: &Step) -> Value {
    match step {
        Step::Query { query, environment, expected } => {
            let mut v = query_to_json(query, environment, expected);
            v["step"] = json!("query");
            v
        }
        Step::Apply { receiver, query, environment, expected } => {
            let mut v = query_to_json(query, environment, expected);
            v["step"] = json!("apply");
            v["receiver"] = json!(receiver);
            v
        }
        Step::SetParam(SessionParam::MaxDepth(depth)) => json!({"step": "set_param", "max_depth": depth}),
        Step::SetParam(SessionParam::VerifyDeferredComposition(on)) => {
            json!({"step": "set_param", "verify_deferred_composition": on})
        }
    }
}

fn step_from_json(v: &Value, position: usize) -> Result<Step> {
    let kind = string(v, "step")?;
    if kind == "set_param" {
        return Ok(Step::SetParam(match v.get("max_depth") {
            Some(_) => SessionParam::MaxDepth(number(v, "max_depth")?),
            None => SessionParam::VerifyDeferredComposition(flag(v, "verify_deferred_composition")?),
        }));
    }
    let q = field(v, "query")?;
    let query = QueryRef { file: string(q, "file")?, line: small(q, "line")?, column: small(q, "column")?, alias: optional(q, "alias")? };
    let (environment, expected) = (optional(v, "environment")?, observed_from_json(field(v, "expected")?)?);
    match kind.as_str() {
        "query" => Ok(Step::Query { query, environment, expected }),
        "apply" => {
            let receiver = number(v, "receiver")? as usize;
            if receiver >= position {
                return Err(format!("step {position}: receiver {receiver} is not earlier"));
            }
            Ok(Step::Apply { receiver, query, environment, expected })
        }
        other => Err(format!("unknown step `{other}`")),
    }
}

fn order_name(class: &OrderClass) -> &'static str {
    match class {
        OrderClass::Unclassified => "unclassified",
        OrderClass::Independent => "independent",
        OrderClass::OracleOrderDependent { .. } => "oracle_order_dependent",
    }
}

/// `["recorded:cold", ...]`, in `order::ORDERS` order, cold before warm.
pub fn passes_to_json(passes: Passes) -> Value {
    let pass = |(order, warm): (Order, bool)| format!("{}:{}", name(&ORDERS, &order), if warm { "warm" } else { "cold" });
    json!(passes.pairs().map(pass).collect::<Vec<_>>())
}

/// The inverse of `passes_to_json`. Recorded order, cold, must be among the passes.
pub fn passes_from_json(v: &Value) -> Result<Passes> {
    let mut passes = Passes::default();
    for item in v.as_array().ok_or("`agreeing` is not a list")? {
        let text = item.as_str().ok_or("`agreeing`: not text")?;
        let (order, pass) = text.split_once(':').ok_or_else(|| format!("`agreeing`: bad `{text}`"))?;
        let order = ORDERS.iter().find(|(n, _)| *n == order).map(|(_, o)| *o).ok_or_else(|| format!("`agreeing`: bad `{text}`"))?;
        let warm = match pass {
            "cold" => false,
            "warm" => true,
            _ => return Err(format!("`agreeing`: bad `{text}`")),
        };
        passes = passes.with(order, warm);
    }
    if !passes.contains(Order::Recorded, false) {
        return Err("`agreeing` must hold recorded:cold".to_owned());
    }
    Ok(passes)
}

pub fn case_to_json(case: &Case) -> Value {
    let documents: Vec<Value> = case.documents.iter().map(|(p, t)| json!({"path": p, "text": t})).collect();
    let provenance = match &case.provenance {
        Provenance::Test { file, name, session } => json!({"file": file, "name": name, "session": session}),
        Provenance::Authored => json!("authored"),
    };
    let mut out = json!({
        "format": FORMAT,
        "documents": documents,
        "session": {"max_depth": case.session.max_depth, "verify_deferred_composition": case.session.verify_deferred_composition},
        "script": case.script.iter().map(step_to_json).collect::<Vec<_>>(),
        "order": order_name(&case.order),
        "provenance": provenance,
        "rule": case.rule.as_ref().map(|r| &r.0),
        "status": name(&STATUSES, &case.status),
        "complete": case.complete,
    });
    if let OrderClass::OracleOrderDependent { agreeing } = case.order {
        out["agreeing"] = passes_to_json(agreeing);
    }
    out
}

pub fn case_from_json(v: &Value) -> Result<Case> {
    if number(v, "format")? != FORMAT {
        return Err(format!("unsupported case format, expected {FORMAT}"));
    }
    let documents = each(v, "documents", |d| Ok((string(d, "path")?, string(d, "text")?)))?;
    let s = field(v, "session")?;
    let session = SessionParams { max_depth: number(s, "max_depth")?, verify_deferred_composition: flag(s, "verify_deferred_composition")? };
    let script = array(v, "script")?.iter().enumerate().map(|(i, s)| step_from_json(s, i)).collect::<Result<_>>()?;
    let p = field(v, "provenance")?;
    let provenance = match p.as_str() {
        Some("authored") => Provenance::Authored,
        _ => Provenance::Test { file: string(p, "file")?, name: string(p, "name")?, session: small(p, "session")? },
    };
    let (rule, status) = (optional(v, "rule")?.map(RuleId), pick(&STATUSES, v, "status")?);
    if rule.is_none() && status != CaseStatus::Captured {
        return Err("an authoritative or reviewed case needs a rule id".to_owned());
    }
    let order = match string(v, "order")?.as_str() {
        "unclassified" => OrderClass::Unclassified,
        "independent" => OrderClass::Independent,
        "oracle_order_dependent" => OrderClass::OracleOrderDependent { agreeing: passes_from_json(field(v, "agreeing")?)? },
        other => return Err(format!("`order`: unknown `{other}`")),
    };
    Ok(Case { documents, session, script, order, provenance, rule, status, complete: flag(v, "complete")? })
}

pub fn parse_case(text: &str) -> Result<Case> {
    case_from_json(&serde_json::from_str(text).map_err(|e| e.to_string())?)
}

pub fn request_to_json(case: &Case, order: Order) -> Value {
    json!({"case": case_to_json(case), "order": name(&ORDERS, &order)})
}

pub fn request_from_json(v: &Value) -> Result<(Case, Order)> {
    Ok((case_from_json(field(v, "case")?)?, pick(&ORDERS, v, "order")?))
}

pub fn response_to_json(response: &Result<Run>) -> Value {
    match response {
        Ok(run) => {
            let pass = |p: &[Observed]| p.iter().map(observed_to_json).collect::<Vec<_>>();
            json!({"cold": pass(&run.cold), "warm": pass(&run.warm)})
        }
        Err(error) => json!({ "error": error }),
    }
}

pub fn response_from_json(v: &Value) -> Result<Run> {
    if let Some(error) = v.get("error") {
        return Err(error.as_str().unwrap_or("engine error").to_owned());
    }
    Ok(Run { cold: each(v, "cold", observed_from_json)?, warm: each(v, "warm", observed_from_json)? })
}
