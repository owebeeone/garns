//! Properties of the committed captured corpus (`native/conformance/cases/captured`).

use garns_cases::{Case, Rendered, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn case_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            case_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

/// Classes linked by `equivalent_to`, closed transitively.
fn related(case: &Case) -> impl Fn(u32, u32) -> bool {
    let mut root: HashMap<u32, u32> = HashMap::new();
    fn find(root: &mut HashMap<u32, u32>, class: u32) -> u32 {
        let parent = *root.entry(class).or_insert(class);
        if parent == class {
            return class;
        }
        let top = find(root, parent);
        root.insert(class, top);
        top
    }
    for observed in case.expected().iter().filter(|o| matches!(o.result, Rendered::Term(_))) {
        for &other in &observed.equivalent_to {
            let (a, b) = (find(&mut root, observed.class), find(&mut root, other));
            root.insert(a, b);
        }
    }
    move |a, b| {
        let mut root = root.clone();
        find(&mut root, a) == find(&mut root, b)
    }
}

/// Code P2-1: a rendering keeps apart every pair of terms the oracle keeps apart.
/// Within a case, two term positions with byte-equal results have the same class or
/// are related by `equivalent_to`.
#[test]
fn equal_renderings_have_one_identity() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../conformance/cases/captured");
    let mut paths = Vec::new();
    case_files(&dir, &mut paths);
    paths.sort();
    assert!(!paths.is_empty(), "no captured cases under {}", dir.display());
    let mut collisions = Vec::new();
    for path in &paths {
        let case = json::parse_case(&std::fs::read_to_string(path).unwrap()).unwrap();
        let expected = case.expected();
        let same = related(&case);
        for (i, a) in expected.iter().enumerate() {
            for (j, b) in expected.iter().enumerate().skip(i + 1) {
                let (Rendered::Term(x), Rendered::Term(y)) = (&a.result, &b.result) else {
                    continue;
                };
                if x == y && a.class != b.class && !same(a.class, b.class) {
                    collisions.push(format!("{}: positions {i} and {j}", path.display()));
                }
            }
        }
    }
    println!("{} captured cases, {} rendering collisions", paths.len(), collisions.len());
    assert!(collisions.is_empty(), "equal renderings, different identities:\n{}", collisions.join("\n"));
}
