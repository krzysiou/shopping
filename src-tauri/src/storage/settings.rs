use std::collections::HashMap;

use anyhow::Result;
use mysql::{prelude::Queryable, TxOpts};
use serde::{Deserialize, Serialize};

use crate::storage::db::Db;

/// App preferences.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    /// `system`, `en` or `pl`.
    pub language: String,
    pub sidebar_hidden: bool,
    /// The list shown beside the products.
    pub basket_hidden: bool,
    pub palette: String,
    pub font: String,
    pub density: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            language: "system".into(),
            sidebar_hidden: false,
            basket_hidden: false,
            palette: "emerald".into(),
            font: "inter".into(),
            density: "comfortable".into(),
        }
    }
}

impl Settings {
    pub fn sanitize(mut self) -> Self {
        if !["system", "light", "dark"].contains(&self.theme.as_str()) {
            self.theme = "system".into();
        }
        if !["system", "en", "pl"].contains(&self.language.as_str()) {
            self.language = "system".into();
        }
        self.palette = choice(&self.palette, "emerald");
        self.font = choice(&self.font, "inter");
        if !["comfortable", "compact"].contains(&self.density.as_str()) {
            self.density = "comfortable".into();
        }
        self
    }
}

/// A short identifier chosen in the UI, or `fallback` when it is empty or odd.
fn choice(value: &str, fallback: &str) -> String {
    let value = value.trim();
    let valid = !value.is_empty() && value.len() <= 40 && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if valid {
        value.to_string()
    } else {
        fallback.to_string()
    }
}

/// One stored value, for settings and other small facts about the app.
pub fn read_value(db: &Db, name: &str) -> Result<Option<String>> {
    Ok(db.conn()?.exec_first("SELECT value FROM settings WHERE name = ?", (name,))?)
}

pub fn write_value(db: &Db, name: &str, value: &str) -> Result<()> {
    db.conn()?.exec_drop(
        "INSERT INTO settings (name, value) VALUES (?, ?) AS new ON DUPLICATE KEY UPDATE value = new.value",
        (name, value),
    )?;
    Ok(())
}

pub fn load(db: &Db) -> Result<Settings> {
    let stored: HashMap<String, String> =
        db.conn()?.query::<(String, String), _>("SELECT name, value FROM settings")?.into_iter().collect();
    let mut value = serde_json::to_value(Settings::default())?;
    if let Some(map) = value.as_object_mut() {
        for (key, raw) in stored {
            if let (true, Ok(parsed)) = (map.contains_key(&key), serde_json::from_str(&raw)) {
                map.insert(key, parsed);
            }
        }
    }
    Ok(serde_json::from_value::<Settings>(value).unwrap_or_default().sanitize())
}

pub fn save(db: &Db, settings: Settings) -> Result<Settings> {
    let settings = settings.sanitize();
    let value = serde_json::to_value(&settings)?;
    let mut conn = db.conn()?;
    let mut tx = conn.start_transaction(TxOpts::default())?;
    if let Some(map) = value.as_object() {
        for (key, val) in map {
            tx.exec_drop(
                "INSERT INTO settings (name, value) VALUES (?, ?) AS new ON DUPLICATE KEY UPDATE value = new.value",
                (key, val.to_string()),
            )?;
        }
    }
    tx.commit()?;
    Ok(settings)
}
