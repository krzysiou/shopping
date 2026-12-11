pub mod leaflets;
pub mod lists;
pub mod system;

use tauri::State;

use crate::{
    app::{error::CmdResult, state::AppState},
    storage::db::Db,
};

/// Runs a database task off the async runtime: it blocks, and the first one
/// also starts MySQL.
pub async fn with_db<T: Send + 'static>(
    state: State<'_, AppState>,
    task: impl FnOnce(Db) -> anyhow::Result<T> + Send + 'static,
) -> CmdResult<T> {
    let state = state.share();
    let result = tauri::async_runtime::spawn_blocking(move || task(state.db()?))
        .await
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(result?)
}
