//! Quiescent, finite graphs of live tasks with AND dependencies only.
//! Symbolic/deferred semantic results are completed values, not edges here.

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Report {
    /// Exact cyclic SCCs, with members and SCCs ordered by their minimum live ID.
    pub cycles: Vec<Vec<usize>>,
    /// No dependency or an invalid target. This can overlap a malformed cycle.
    pub invariant_roots: Vec<usize>,
    /// Downstream tasks must resume after roots retire, not be retired wholesale.
    pub blocked: Vec<usize>,
    /// Graph node/edge visits; graph construction and allocation are separate.
    pub visits: usize,
}

/// Iterative Kosaraju: at most 9V + 3E counted visits and O(V + E) storage.
/// The caller must drain ready/in-flight work first. One linear scan does not
/// imply a linear total across repeated classify/retire/resume waves.
pub(super) fn classify(adjacency: &[Vec<usize>]) -> Report {
    let n = adjacency.len();
    let mut visits = 0;
    let mut reverse = vec![Vec::new(); n];
    let mut invariant = vec![false; n];
    let mut self_loop = vec![false; n];
    for (u, edges) in adjacency.iter().enumerate() {
        visits += 1;
        invariant[u] = edges.is_empty();
        for &v in edges {
            visits += 1;
            if v < n {
                reverse[v].push(u);
                self_loop[u] |= u == v;
            } else {
                invariant[u] = true;
            }
        }
    }
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut stack = Vec::new();
    for root in 0..n {
        visits += 1;
        if seen[root] {
            continue;
        }
        seen[root] = true;
        stack.push((root, 0));
        while let Some(&(u, next)) = stack.last() {
            if next < adjacency[u].len() {
                visits += 1;
                stack.last_mut().unwrap().1 += 1;
                let v = adjacency[u][next];
                if v < n && !seen[v] {
                    seen[v] = true;
                    stack.push((v, 0));
                }
            } else {
                visits += 1;
                stack.pop();
                order.push(u);
            }
        }
    }
    let mut component = vec![usize::MAX; n];
    let mut count = 0;
    let mut pending = Vec::new();
    for &root in order.iter().rev() {
        visits += 1;
        if component[root] != usize::MAX {
            continue;
        }
        component[root] = count;
        pending.push(root);
        while let Some(u) = pending.pop() {
            visits += 1;
            for &v in &reverse[u] {
                visits += 1;
                if component[v] == usize::MAX {
                    component[v] = count;
                    pending.push(v);
                }
            }
        }
        count += 1;
    }
    let mut members = vec![Vec::new(); count];
    for (u, &id) in component.iter().enumerate() {
        visits += 1;
        members[id].push(u);
    }
    let mut cyclic = vec![false; count];
    let mut by_minimum = vec![None; n];
    for (id, nodes) in members.into_iter().enumerate() {
        visits += 1;
        let first = nodes[0];
        if nodes.len() > 1 || self_loop[first] {
            cyclic[id] = true;
            by_minimum[first] = Some(nodes);
        }
    }
    let mut report = Report {
        cycles: Vec::new(),
        invariant_roots: Vec::new(),
        blocked: Vec::new(),
        visits: 0,
    };
    for nodes in by_minimum {
        visits += 1;
        if let Some(nodes) = nodes {
            report.cycles.push(nodes);
        }
    }
    for u in 0..n {
        visits += 1;
        if invariant[u] {
            report.invariant_roots.push(u);
        } else if !cyclic[component[u]] {
            report.blocked.push(u);
        }
    }
    report.visits = visits;
    report
}

#[cfg(test)]
mod tests {
    use super::classify;

    #[test]
    fn roots_and_downstream_are_distinct_and_ordered() {
        let graph = vec![vec![1, 4], vec![2], vec![1], vec![3], vec![], vec![7]];
        let report = classify(&graph);
        assert_eq!(report.cycles, vec![vec![1, 2], vec![3]]);
        assert_eq!(report.invariant_roots, vec![4, 5]);
        assert_eq!(report.blocked, vec![0]);
        let reversed: Vec<_> = graph
            .iter()
            .map(|edges| edges.iter().rev().copied().collect())
            .collect();
        assert_eq!(report, classify(&reversed));
    }

    #[test]
    fn malformed_cycle_keeps_both_observations() {
        let report = classify(&[vec![0, 2], vec![0]]);
        assert_eq!(report.cycles, vec![vec![0]]);
        assert_eq!(report.invariant_roots, vec![0]);
        assert_eq!(report.blocked, vec![1]);
        assert_eq!(classify(&[]).visits, 0);
    }

    #[test]
    fn deep_chain_and_fanout_use_bounded_iterative_work() {
        let n = 65_536;
        let mut graph: Vec<_> = (0..n).map(|u| vec![(u + 1).min(n - 1)]).collect();
        let report = classify(&graph);
        assert_eq!(report.cycles, vec![vec![n - 1]]);
        assert_eq!(report.blocked.len(), n - 1);
        assert!(report.invariant_roots.is_empty());
        assert!(report.visits <= 12 * n);
        graph[0] = (1..n).collect();
        let report = classify(&graph);
        assert_eq!(report.cycles, vec![vec![n - 1]]);
        assert_eq!(report.blocked.len(), n - 1);
        let edges: usize = graph.iter().map(Vec::len).sum();
        assert!(report.visits <= 9 * n + 3 * edges);
    }

    #[test]
    fn exhaustive_small_graphs_match_transitive_closure() {
        for n in 1..=4 {
            for encoded in 0..(1usize << (n * n)) {
                let graph: Vec<Vec<_>> = (0..n)
                    .map(|u| {
                        (0..n)
                            .filter(|&v| encoded & (1 << (u * n + v)) != 0)
                            .collect()
                    })
                    .collect();
                let mut reaches = vec![vec![false; n]; n];
                for u in 0..n {
                    for &v in &graph[u] {
                        reaches[u][v] = true;
                    }
                }
                for k in 0..n {
                    for u in 0..n {
                        for v in 0..n {
                            reaches[u][v] |= reaches[u][k] && reaches[k][v];
                        }
                    }
                }
                let mut cycles = Vec::new();
                let mut grouped = vec![false; n];
                for u in 0..n {
                    if reaches[u][u] && !grouped[u] {
                        let cycle: Vec<_> =
                            (0..n).filter(|&v| reaches[u][v] && reaches[v][u]).collect();
                        for &v in &cycle {
                            grouped[v] = true;
                        }
                        cycles.push(cycle);
                    }
                }
                let report = classify(&graph);
                assert_eq!(report.cycles, cycles, "graph={graph:?}");
                let roots: Vec<_> = (0..n).filter(|&u| graph[u].is_empty()).collect();
                assert_eq!(report.invariant_roots, roots, "graph={graph:?}");
                let blocked: Vec<_> = (0..n)
                    .filter(|&u| !reaches[u][u] && !graph[u].is_empty())
                    .collect();
                assert_eq!(report.blocked, blocked, "graph={graph:?}");
                let edges: usize = graph.iter().map(Vec::len).sum();
                assert!(report.visits <= 9 * n + 3 * edges);
            }
        }
    }
}
