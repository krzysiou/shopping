use serde::Serialize;

/// What a refresh is doing right now.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub running: bool,
    /// `leaflets` or `pages`; empty when idle.
    pub stage: String,
    pub done: usize,
    pub total: usize,
    pub error: Option<String>,
    /// Counts up each time new data is saved, so screens know to reload.
    pub revision: u64,
}
