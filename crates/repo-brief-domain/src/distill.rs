use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ApiEndpoint {
    pub method: String,
    pub path: String,
    pub handler: String,
    pub file: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelField {
    pub name: String,
    pub field_type: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DataModel {
    pub name: String,
    pub file: String,
    pub fields: Vec<ModelField>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TopologyModule {
    pub name: String,
    pub path: String,
    pub dependencies: Vec<String>,
    pub symbol_count: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TopologyMap {
    pub modules: Vec<TopologyModule>,
    pub total_files: usize,
    pub total_symbols: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DistillReport {
    pub ok: bool,
    pub endpoints: usize,
    pub models: usize,
    pub modules: usize,
    pub files_written: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextCapsule {
    pub repository: String,
    pub languages: Vec<String>,
    pub framework_hints: Vec<String>,
    pub boundaries_count: usize,
    pub endpoints_count: usize,
    pub models_count: usize,
    pub recent_decisions: Vec<String>,
    pub summary_markdown: String,
}
