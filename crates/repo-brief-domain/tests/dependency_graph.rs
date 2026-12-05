use repo_brief_domain::graph::DependencyGraph;

#[test]
fn test_blast_radius_calculation() {
    let mut g = DependencyGraph::new();
    // A imports B, B imports C (C -> B -> A in dependency chain)
    // Edge (from, to): A imports B, B imports C
    g.add_edge(
        "crates/app/src/main.rs",
        "crates/domain/src/lib.rs",
        "import",
    );
    g.add_edge(
        "crates/domain/src/lib.rs",
        "crates/core/src/lib.rs",
        "import",
    );

    // If core changes, domain and app are affected (blast radius)
    let affected = g.blast_radius("crates/core/src/lib.rs", None);
    assert_eq!(affected.len(), 2);
    assert!(affected.contains(&"crates/domain/src/lib.rs".to_string()));
    assert!(affected.contains(&"crates/app/src/main.rs".to_string()));

    // With depth limit 1
    let direct_only = g.blast_radius("crates/core/src/lib.rs", Some(1));
    assert_eq!(direct_only, vec!["crates/domain/src/lib.rs".to_string()]);
}

#[test]
fn test_cycle_detection_and_toposort() {
    let mut g = DependencyGraph::new();
    g.add_edge("A", "B", "import");
    g.add_edge("B", "C", "import");
    assert!(!g.has_cycles());
    assert!(g.topological_order().is_ok());

    // Introduce cycle
    g.add_edge("C", "A", "import");
    assert!(g.has_cycles());
    assert!(g.topological_order().is_err());
}

#[test]
fn pagerank_prefers_highly_imported_modules() {
    let mut g = DependencyGraph::new();
    // Many files import hub; hub imports leaf.
    g.add_edge("a.rs", "hub.rs", "import");
    g.add_edge("b.rs", "hub.rs", "import");
    g.add_edge("c.rs", "hub.rs", "import");
    g.add_edge("hub.rs", "leaf.rs", "import");

    let hubs = g.pagerank_hubs(3);
    assert_eq!(hubs[0].0, "hub.rs");
    assert!(hubs[0].1 > hubs[1].1);
}

#[test]
fn focused_pagerank_boosts_focus_neighborhood() {
    let mut g = DependencyGraph::new();
    g.add_edge("a.rs", "hub.rs", "import");
    g.add_edge("b.rs", "hub.rs", "import");
    g.add_edge("focus.rs", "neighbor.rs", "import");
    g.add_edge("other.rs", "leaf.rs", "import");

    let focused = g.pagerank_hubs_focused(4, &["focus.rs".into()]);
    let names: Vec<_> = focused.iter().map(|(n, _, _)| n.as_str()).collect();
    assert!(
        names.contains(&"focus.rs") || names.contains(&"neighbor.rs"),
        "{names:?}"
    );
    let focus_score = focused
        .iter()
        .find(|(n, _, _)| n == "focus.rs" || n == "neighbor.rs")
        .map(|(_, s, _)| *s)
        .unwrap();
    let leaf_score = focused
        .iter()
        .find(|(n, _, _)| n == "leaf.rs")
        .map(|(_, s, _)| *s)
        .unwrap_or(0.0);
    assert!(focus_score > leaf_score);
}
