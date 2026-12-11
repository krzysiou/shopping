use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::{
    app::{error::CmdResult, state::AppState},
    commands::with_db,
    lists::{
        export,
        store::{self, ItemPatch, ListItem, ListSummary, ShoppingList},
    },
    promo::store as promo,
    share::airdrop,
    storage::paths,
};

#[tauri::command]
pub async fn list_lists(state: State<'_, AppState>) -> CmdResult<Vec<ListSummary>> {
    with_db(state, |db| store::all(&db)).await
}

#[tauri::command]
pub async fn get_list(state: State<'_, AppState>, id: i64) -> CmdResult<ShoppingList> {
    with_db(state, move |db| store::get(&db, id)).await
}

#[tauri::command]
pub async fn create_list(state: State<'_, AppState>, name: String) -> CmdResult<i64> {
    with_db(state, move |db| store::create(&db, &name)).await
}

#[tauri::command]
pub async fn rename_list(state: State<'_, AppState>, id: i64, name: String) -> CmdResult<()> {
    with_db(state, move |db| store::rename(&db, id, &name)).await
}

#[tauri::command]
pub async fn duplicate_list(state: State<'_, AppState>, id: i64, name: String) -> CmdResult<i64> {
    with_db(state, move |db| store::duplicate(&db, id, &name)).await
}

#[tauri::command]
pub async fn delete_list(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    with_db(state, move |db| store::delete(&db, id)).await
}

#[tauri::command]
pub async fn add_offer(state: State<'_, AppState>, list_id: i64, offer_id: u64, quantity: i64) -> CmdResult<()> {
    with_db(state, move |db| {
        let offer = promo::offer(&db, offer_id)?.ok_or_else(|| anyhow::anyhow!("this offer is no longer available"))?;
        store::add_offer(&db, list_id, &offer, quantity)
    })
    .await
}

#[tauri::command]
pub async fn add_custom_item(state: State<'_, AppState>, list_id: i64, name: String) -> CmdResult<()> {
    with_db(state, move |db| store::add_custom(&db, list_id, &name)).await
}

#[tauri::command]
pub async fn restore_item(state: State<'_, AppState>, list_id: i64, item: ListItem) -> CmdResult<()> {
    with_db(state, move |db| store::restore(&db, list_id, &item)).await
}

#[tauri::command]
pub async fn update_item(state: State<'_, AppState>, id: i64, patch: ItemPatch) -> CmdResult<()> {
    with_db(state, move |db| store::update_item(&db, id, &patch)).await
}

#[tauri::command]
pub async fn delete_item(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    with_db(state, move |db| store::delete_item(&db, id)).await
}

#[tauri::command]
pub async fn clear_checked(state: State<'_, AppState>, list_id: i64) -> CmdResult<()> {
    with_db(state, move |db| store::clear_checked(&db, list_id)).await
}

#[tauri::command]
pub async fn list_text(state: State<'_, AppState>, id: i64, language: String) -> CmdResult<String> {
    with_db(state, move |db| Ok(export::text(&store::get(&db, id)?, &language))).await
}

#[tauri::command]
pub async fn save_list(state: State<'_, AppState>, id: i64, language: String, destination: String) -> CmdResult<()> {
    with_db(state, move |db| {
        std::fs::write(destination, export::text(&store::get(&db, id)?, &language))?;
        Ok(())
    })
    .await
}

/// Writes the list to a file and opens AirDrop to send it to a phone.
#[tauri::command]
pub async fn airdrop_list(app: AppHandle, state: State<'_, AppState>, id: i64, language: String) -> CmdResult<()> {
    let file: PathBuf = with_db(state, move |db| {
        let list = store::get(&db, id)?;
        let folder = paths::shared_dir();
        std::fs::create_dir_all(&folder)?;
        let file = folder.join(export::file_name(&list.name));
        std::fs::write(&file, export::text(&list, &language))?;
        Ok(file)
    })
    .await?;

    let (sender, receiver) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(airdrop::send(&file));
    })
    .map_err(|error| anyhow::anyhow!("{error}"))?;
    let result = tauri::async_runtime::spawn_blocking(move || receiver.recv())
        .await
        .map_err(|error| anyhow::anyhow!("{error}"))?
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    Ok(result?)
}
