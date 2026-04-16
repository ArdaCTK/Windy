use anyhow::Result;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    pub hide_on_fullscreen: bool,
    pub autostart: bool,
    pub update_interval_ms: u64,
    pub tray_icon: bool,
    pub theme: String,
    pub language: String,
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            hide_on_fullscreen: true,
            autostart: false,
            update_interval_ms: 1000,
            tray_icon: true,
            theme: "dark".into(),
            language: "en".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetState {
    pub id: String,
    pub widget_path: String,
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplaceMetric {
    pub widget_id: String,
    pub download_count: u64,
    pub rating_total: u64,
    pub rating_count: u64,
}

pub struct SettingsDb {
    conn: Mutex<Connection>,
}

impl SettingsDb {
    pub fn open(data_dir: &PathBuf) -> Result<Self> {
        std::fs::create_dir_all(data_dir)?;
        let db_path = data_dir.join("windy.db");
        let conn = Connection::open(&db_path)?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS widget_states (
                id          TEXT PRIMARY KEY,
                widget_path TEXT NOT NULL,
                enabled     INTEGER NOT NULL DEFAULT 1,
                x           INTEGER NOT NULL DEFAULT 100,
                y           INTEGER NOT NULL DEFAULT 100,
                width       INTEGER NOT NULL DEFAULT 200,
                height      INTEGER NOT NULL DEFAULT 150
            );
            CREATE TABLE IF NOT EXISTS widget_storage (
                widget_id TEXT NOT NULL,
                key       TEXT NOT NULL,
                value     TEXT NOT NULL,
                PRIMARY KEY (widget_id, key)
            );
            CREATE TABLE IF NOT EXISTS marketplace_metrics (
                widget_id      TEXT PRIMARY KEY,
                download_count INTEGER NOT NULL DEFAULT 0,
                rating_total   INTEGER NOT NULL DEFAULT 0,
                rating_count   INTEGER NOT NULL DEFAULT 0
            );",
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn get_settings(&self) -> Result<GlobalSettings> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let mut settings = GlobalSettings::default();

        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;

        for row in rows.flatten() {
            match row.0.as_str() {
                "hide_on_fullscreen" => settings.hide_on_fullscreen = row.1 == "true",
                "autostart" => settings.autostart = row.1 == "true",
                "update_interval_ms" => {
                    settings.update_interval_ms = row.1.parse().unwrap_or(1000)
                }
                "tray_icon" => settings.tray_icon = row.1 == "true",
                "theme" => settings.theme = row.1,
                "language" => settings.language = row.1,
                _ => {}
            }
        }

        Ok(settings)
    }

    pub fn save_settings(&self, settings: &GlobalSettings) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let pairs = vec![
            ("hide_on_fullscreen", settings.hide_on_fullscreen.to_string()),
            ("autostart", settings.autostart.to_string()),
            ("update_interval_ms", settings.update_interval_ms.to_string()),
            ("tray_icon", settings.tray_icon.to_string()),
            ("theme", settings.theme.clone()),
            ("language", settings.language.clone()),
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                params![k, v],
            )?;
        }
        Ok(())
    }

    pub fn get_widget_states(&self) -> Result<Vec<WidgetState>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, widget_path, enabled, x, y, width, height
             FROM widget_states
             ORDER BY rowid DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(WidgetState {
                id: row.get(0)?,
                widget_path: row.get(1)?,
                enabled: row.get::<_, i32>(2)? != 0,
                x: row.get(3)?,
                y: row.get(4)?,
                width: row.get::<_, u32>(5)?,
                height: row.get::<_, u32>(6)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn save_widget_state(&self, state: &WidgetState) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO widget_states
             (id, widget_path, enabled, x, y, width, height)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                state.id,
                state.widget_path,
                state.enabled as i32,
                state.x,
                state.y,
                state.width,
                state.height,
            ],
        )?;
        Ok(())
    }

    pub fn get_widget_state_by_path(&self, widget_path: &str) -> Result<Option<WidgetState>> {
        let conn = self.conn.lock().unwrap();
        let result = conn.query_row(
            "SELECT id, widget_path, enabled, x, y, width, height
             FROM widget_states WHERE widget_path = ?1
             ORDER BY rowid DESC LIMIT 1",
            params![widget_path],
            |row| {
                Ok(WidgetState {
                    id: row.get(0)?,
                    widget_path: row.get(1)?,
                    enabled: row.get::<_, i32>(2)? != 0,
                    x: row.get(3)?,
                    y: row.get(4)?,
                    width: row.get::<_, u32>(5)?,
                    height: row.get::<_, u32>(6)?,
                })
            },
        );
        match result {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn disable_widget_by_path(&self, widget_path: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE widget_states SET enabled = 0 WHERE widget_path = ?1",
            params![widget_path],
        )?;
        Ok(())
    }

    pub fn disable_all_widgets(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE widget_states SET enabled = 0", [])?;
        Ok(())
    }

    pub fn remove_widget_state(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM widget_states WHERE id = ?1", params![id])?;
        Ok(())
    }

    // Per-widget key-value storage
    pub fn widget_storage_get(&self, widget_id: &str, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let result = conn.query_row(
            "SELECT value FROM widget_storage WHERE widget_id = ?1 AND key = ?2",
            params![widget_id, key],
            |row| row.get::<_, String>(0),
        );
        match result {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn widget_storage_set(&self, widget_id: &str, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO widget_storage (widget_id, key, value) VALUES (?1, ?2, ?3)",
            params![widget_id, key, value],
        )?;
        Ok(())
    }

    pub fn widget_storage_delete(&self, widget_id: &str, key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM widget_storage WHERE widget_id = ?1 AND key = ?2",
            params![widget_id, key],
        )?;
        Ok(())
    }

    pub fn widget_storage_keys(&self, widget_id: &str) -> Result<Vec<String>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT key FROM widget_storage WHERE widget_id = ?1")?;
        let rows = stmt.query_map(params![widget_id], |row| row.get::<_, String>(0))?;
        Ok(rows.flatten().collect())
    }

    pub fn widget_storage_clear(&self, widget_id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM widget_storage WHERE widget_id = ?1",
            params![widget_id],
        )?;
        Ok(())
    }

    pub fn list_marketplace_metrics(&self) -> Result<Vec<MarketplaceMetric>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT widget_id, download_count, rating_total, rating_count
             FROM marketplace_metrics",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(MarketplaceMetric {
                widget_id: row.get(0)?,
                download_count: row.get::<_, u64>(1)?,
                rating_total: row.get::<_, u64>(2)?,
                rating_count: row.get::<_, u64>(3)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn increment_widget_download(&self, widget_id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO marketplace_metrics (widget_id, download_count, rating_total, rating_count)
             VALUES (?1, 1, 0, 0)
             ON CONFLICT(widget_id) DO UPDATE SET download_count = download_count + 1",
            params![widget_id],
        )?;
        Ok(())
    }

    pub fn add_widget_rating(&self, widget_id: &str, rating: u8) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO marketplace_metrics (widget_id, download_count, rating_total, rating_count)
             VALUES (?1, 0, ?2, 1)
             ON CONFLICT(widget_id) DO UPDATE SET
               rating_total = rating_total + excluded.rating_total,
               rating_count = rating_count + 1",
            params![widget_id, rating as u64],
        )?;
        Ok(())
    }
}
