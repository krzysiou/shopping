use std::thread;

use tauri::{AppHandle, State};

use crate::{
    app::{
        error::CmdResult,
        progress::Progress,
        state::{report, AppState},
    },
    commands::with_db,
    promo::{
        fetch,
        refresh::{self, LAST_REFRESHED, OFFERS_VERSION, OFFERS_VERSION_KEY},
        store::{self, Leaflet, LeafletPage, OfferFilter, OfferPage},
    },
    storage::settings,
};

/// How old the offers may get before they are refreshed on their own.
const STALE_AFTER_HOURS: i64 = 12;

fn is_stale(last: Option<String>) -> bool {
    last.and_then(|last| chrono::DateTime::parse_from_rfc3339(&last).ok())
        .is_none_or(|last| (chrono::Utc::now() - last.to_utc()).num_hours() >= STALE_AFTER_HOURS)
}

/// Refreshes the leaflets in the background. Without `force` this does nothing
/// while the data is recent and read the current way. Only one refresh runs at
/// a time.
#[tauri::command]
pub async fn start_refresh(app: AppHandle, state: State<'_, AppState>, force: bool) -> CmdResult<()> {
    if !force {
        let (last, version) = with_db(state.clone(), |db| {
            Ok((settings::read_value(&db, LAST_REFRESHED)?, settings::read_value(&db, OFFERS_VERSION_KEY)?))
        })
        .await?;
        if !is_stale(last) && version.as_deref() == Some(OFFERS_VERSION) {
            return Ok(());
        }
    }
    {
        let mut progress = state.progress.lock().map_err(|_| anyhow::anyhow!("progress lock poisoned"))?;
        if progress.running {
            return Ok(());
        }
        progress.running = true;
        progress.error = None;
    }

    let state = state.share();
    thread::spawn(move || {
        let progress = state.progress.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            refresh::run(
                &state.db()?,
                &|stage, done, total| {
                    report(&app, &progress, |current| {
                        current.stage = stage.to_string();
                        current.done = done;
                        current.total = total;
                    });
                },
                &|| report(&app, &progress, |current| current.revision += 1),
            )
        }))
        .unwrap_or_else(|_| Err(anyhow::anyhow!("the refresh stopped unexpectedly")));
        report(&app, &progress, |current| {
            current.running = false;
            current.stage.clear();
            current.error = result.err().map(|error| format!("{error:#}"));
        });
    });
    Ok(())
}

#[tauri::command]
pub async fn refresh_status(state: State<'_, AppState>) -> CmdResult<Progress> {
    let progress = state.progress.lock().map_err(|_| anyhow::anyhow!("progress lock poisoned"))?;
    Ok(progress.clone())
}

#[tauri::command]
pub async fn list_leaflets(state: State<'_, AppState>) -> CmdResult<Vec<Leaflet>> {
    with_db(state, |db| store::list(&db)).await
}

#[tauri::command]
pub async fn list_offers(state: State<'_, AppState>, filter: OfferFilter) -> CmdResult<OfferPage> {
    with_db(state, move |db| store::search_offers(&db, &filter)).await
}

#[tauri::command]
pub async fn leaflet_pages(state: State<'_, AppState>, uuid: String) -> CmdResult<Vec<LeafletPage>> {
    with_db(state, move |db| store::pages(&db, &uuid)).await
}

/// Opens the leaflet on biedronka.pl in the default browser.
#[tauri::command]
pub async fn open_leaflet(state: State<'_, AppState>, uuid: String) -> CmdResult<()> {
    with_db(state, move |db| {
        if let Some(url) = store::url(&db, &uuid)?.filter(|url| fetch::is_allowed(url)) {
            std::process::Command::new("/usr/bin/open").arg(url).status()?;
        }
        Ok(())
    })
    .await
}
