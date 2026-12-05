use repo_brief_adapter_mcp::{
    bundle::{BundleServer, GraphArgs, IndexArgs, SearchArgs as BundleSearchArgs},
    repository::{RepositoryServer, SearchArgs, read_concept},
};
use serde_json::json;
use std::path::PathBuf;

#[test]
fn repository_and_bundle_profiles_publish_the_existing_tool_names() {
    let repository = RepositoryServer::new(PathBuf::from("."));
    let mut names = repository.tool_names();
    names.sort();
    let mut expected = vec![
        "repo_brief.get_change_context",
        "repo_brief.get_concept",
        "repo_brief.get_workflow_policy",
        "repo_brief.initialize",
        "repo_brief.record_decision",
        "repo_brief.reindex",
        "repo_brief.resolve_workflow",
        "repo_brief.search",
        "repo_brief.status",
        "repo_brief.update_after_change",
        "repo_brief.validate",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(names, expected);
    let bundle = BundleServer::new(PathBuf::from("bundle"), PathBuf::from("index"));
    let mut names = bundle.tool_names();
    names.sort();
    let mut expected = vec![
        "repo_brief.bundle_backlinks",
        "repo_brief.bundle_export",
        "repo_brief.bundle_index",
        "repo_brief.bundle_neighborhood",
        "repo_brief.bundle_search",
        "repo_brief.bundle_validate",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(names, expected);
}

#[test]
fn argument_defaults_match_python_tool_contract() {
    let search: SearchArgs = serde_json::from_value(json!({"query":"term"})).unwrap();
    assert_eq!(search.limit, 8);
    let index: IndexArgs = serde_json::from_value(json!({})).unwrap();
    assert!(!index.wikilinks);
    let search: BundleSearchArgs = serde_json::from_value(json!({"query":"term"})).unwrap();
    assert_eq!(search.limit, 10);
    let graph: GraphArgs = serde_json::from_value(json!({"path":"guide.md"})).unwrap();
    assert_eq!(graph.depth, 1);
}

#[test]
fn concept_reads_reject_paths_outside_the_knowledge_bundle() {
    let root = std::env::temp_dir().join(format!("okf-mcp-concept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(".brief-map")).unwrap();
    std::fs::write(root.join(".brief-map/topic.md"), "# Topic").unwrap();
    std::fs::write(root.join("secret.md"), "secret").unwrap();
    assert_eq!(read_concept(&root, "topic.md").unwrap(), "# Topic");
    assert!(read_concept(&root, "../../secret.md").is_err());
    assert!(read_concept(&root, "../secret.md").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn workflow_tool_accepts_the_python_stateful_argument() {
    let args: repo_brief_adapter_mcp::repository::ResolveArgs =
        serde_json::from_value(json!({"primary_type":"feature","stateful":true})).unwrap();
    assert!(args.stateful);
}
