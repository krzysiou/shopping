use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use tauri::{AppHandle, Emitter};

use crate::{
    app::progress::Progress,
    storage::{db::Db, paths, server::MysqlServer},
};

pub const REFRESH_PROGRESS: &str = "refresh-progress";

/// The database server and the handle to it, started on first use.
struct Storage {
    db: Db,
    server: MysqlServer,
}

#[derive(Default)]
pub struct AppState {
    storage: Arc<Mutex<Option<Storage>>>,
    pub progress: Arc<Mutex<Progress>>,
}

impl AppState {
    /// The database, starting the private MySQL server the first time. This
    /// blocks (the very first start takes several seconds), so call it from a
    /// blocking task. A failed start is retried by the next call.
    pub fn db(&self) -> Result<Db> {
        let mut storage = self.storage.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
        if let Some(storage) = storage.as_ref() {
            return Ok(storage.db.clone());
        }
        let root = paths::ensure_data_dir()?;
        let server = MysqlServer::start(&root)?;
        let db = Db::open(server.socket())?;
        *storage = Some(Storage { db: db.clone(), server });
        Ok(db)
    }

    /// A second handle to the same state, for background threads.
    pub fn share(&self) -> Self {
        Self { storage: self.storage.clone(), progress: self.progress.clone() }
    }

    pub fn shutdown(&self) {
        if let Ok(mut storage) = self.storage.lock() {
            if let Some(storage) = storage.take() {
                drop(storage.db);
                storage.server.stop();
            }
        }
    }
}

/// Changes the refresh progress and tells the UI.
pub fn report(app: &AppHandle, progress: &Mutex<Progress>, change: impl FnOnce(&mut Progress)) {
    if let Ok(mut progress) = progress.lock() {
        change(&mut progress);
        let _ = app.emit(REFRESH_PROGRESS, progress.clone());
    }
}
