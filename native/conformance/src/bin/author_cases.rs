//! Writes the authoritative cases of every authoring spec (`garns_conformance::authoring`).
//!
//! `author_cases <source root> <spec dir> <case dir>`: each `*.json` spec in the spec
//! directory replaces `<case dir>/<group>/` with one pretty-printed case file per case.
//! Sources named in a spec are relative to the source root (`native/`).

use garns_cases::json;
use garns_conformance::authoring::build;
use std::path::Path;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [root, specs, out] = args.as_slice() else {
        return Err("usage: author_cases <source root> <spec dir> <case dir>".to_owned());
    };
    let mut paths: Vec<_> = std::fs::read_dir(specs).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "json"));
    paths.sort();
    for path in paths {
        let failed = |e: String| format!("{}: {e}", path.display());
        let spec: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).map_err(|e| failed(e.to_string()))?).map_err(|e| failed(e.to_string()))?;
        let group = spec.get("group").and_then(|g| g.as_str()).ok_or_else(|| failed("`group` is missing".to_owned()))?;
        let dir = Path::new(out).join(group);
        let cases = build(&spec, Path::new(root)).map_err(failed)?;
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
        }
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for (name, case) in &cases {
            let text = serde_json::to_string_pretty(&json::case_to_json(case)).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(format!("{name}.json")), text + "\n").map_err(|e| e.to_string())?;
        }
        println!("{group}: {} cases", cases.len());
    }
    Ok(())
}
