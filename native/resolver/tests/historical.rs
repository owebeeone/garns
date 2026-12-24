//! Synthetic compiler contracts migrated from the Phase 6 comparison.
//! See permanent.gyld.py for provenance. No Python runtime or captured reports.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

// Match the check and analyze defaults in parser/src/resolved_graph.rs.
const LIMIT: usize = 128;

struct Case {
    id: usize,
    files: &'static [(&'static str, &'static str)],
    route: Route,
    codes: &'static [&'static str],
}

enum Route {
    Reject,
    Complete,
    Open,
    Analyze { entry: &'static str, covered: bool },
    // acceptance18.gyld.py also fixes pending counts and strict exits.
    Reviewed { pending: usize, strict_exit: i32 },
}

use Route::*;

fn exercise(parser: &Parser, case: &Case) {
    let files: Vec<_> = case
        .files
        .iter()
        .map(|&(path, source)| (path.to_owned(), source.to_owned()))
        .collect();
    let docs = ApplicationDocuments::parse(parser, &files)
        .unwrap_or_else(|e| panic!("case {}: {e:?}", case.id));
    for strict in [false, true] {
        let report = match case.route {
            Analyze { entry, .. } => docs.analyze(entry, LIMIT),
            Reject | Complete | Open | Reviewed { .. } => docs.check(strict, LIMIT),
        }
        .unwrap_or_else(|e| panic!("case {}: {e:?}", case.id));
        let codes: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].as_str().unwrap())
            .collect();
        assert_eq!(codes, case.codes, "case {} strict={strict}", case.id);
        let passed = case.codes.is_empty();
        assert_eq!(report["passed"], passed, "case {} strict={strict}", case.id);
        let expected_exit = match case.route {
            Analyze { entry, covered } => {
                assert_eq!(report["entry_file"], entry, "case {}", case.id);
                assert_eq!(report["complete"], passed, "case {}", case.id);
                assert_eq!(report["coverage_complete"], covered, "case {}", case.id);
                i32::from(!passed || !covered)
            }
            Reviewed {
                pending,
                strict_exit,
            } => {
                assert_eq!(
                    report["coverage"]["pending"], pending,
                    "case {} strict={strict}",
                    case.id
                );
                assert_eq!(
                    report["complete"],
                    passed && pending == 0,
                    "case {}",
                    case.id
                );
                if strict {
                    strict_exit
                } else {
                    i32::from(!passed)
                }
            }
            Reject => {
                assert!(!passed, "case {}", case.id);
                1
            }
            Complete | Open => {
                let complete = matches!(case.route, Complete);
                assert!(passed, "case {}", case.id);
                assert_eq!(report["complete"], complete, "case {}", case.id);
                let pending = report["coverage"]["pending"].as_u64().unwrap();
                assert_eq!(pending == 0, complete, "case {}", case.id);
                if strict && !complete { 3 } else { 0 }
            }
        };
        assert_eq!(
            report["exit_code"], expected_exit,
            "case {} strict={strict}",
            case.id
        );
        if matches!(case.route, Analyze { .. }) {
            break;
        }
    }
}

macro_rules! suites {
    ($($name:ident),+ $(,)?) => {
        $(
            mod $name {
                use super::*;
                pub(super) const CASES: &[Case] = include!(concat!("historical/", stringify!($name), ".rs"));
                #[test]
                fn contracts() {
                    let parser = Parser::embedded().unwrap();
                    for case in CASES {
                        exercise(&parser, case);
                    }
                }
            }
        )+

        #[test]
        fn coverage() {
            let mut ids = std::collections::BTreeSet::new();
            let (mut selected, mut reviewed, mut clean) = (0, 0, 0);
            for suite in [$($name::CASES),+] {
                for case in suite {
                    assert!(ids.insert(case.id), "duplicate case {}", case.id);
                    if case.codes.is_empty() { clean += 1; }
                    match case.route {
                        Analyze { entry, .. } => {
                            assert!(case.files.iter().any(|&(path, _)| path == entry));
                            selected += 1;
                        }
                        Reviewed { .. } => { reviewed += 1; }
                        Reject | Complete | Open => {}
                    }
                }
            }
            assert!(ids.into_iter().eq(1..=1457));
            assert_eq!((selected, reviewed, clean), (149, 18, 733));
        }
    };
}

suites! {
    analysis,
    backends,
    bundles,
    candidate_carryover,
    collections,
    composition_revision,
    concepts,
    concepts_acceptance,
    concepts_analysis,
    concepts_boundaries,
    concepts_candidate,
    concepts_candidate_boundaries,
    concepts_validity,
    constant_arguments,
    export_instances,
    frontend,
    frontend_native_templates,
    generic_declarations,
    named_inheritance,
    native_type_roles,
    postgresql_probe,
    protocols,
    public_inventory,
    references,
    relationship_instances,
    renamer_mapping,
    renamer_syntax,
    report_harness,
    representations,
    specialization,
    square_brackets,
    static_path_admission,
    syntax_migration,
    target_naming,
    template_acceptance,
    validation_cli,
}
