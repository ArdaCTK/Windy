use super::{collector::DataCollector, types::SystemSnapshot};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tracing::error;

pub struct DataEngine {
    snapshot: Arc<RwLock<SystemSnapshot>>,
}

impl DataEngine {
    pub fn new() -> Self {
        Self {
            snapshot: Arc::new(RwLock::new(SystemSnapshot::default())),
        }
    }

    /// Güncel snapshot'ı döner (komutlar için senkron erişim)
    pub fn get_snapshot(&self) -> SystemSnapshot {
        self.snapshot.read().unwrap().clone()
    }

    /// Tokio task olarak başlatır. Her interval_ms'de bir veri toplar ve
    /// tüm Tauri pencerelerine "windy://data-update" eventi gönderir.
    pub fn start(
        &self,
        app: AppHandle,
        interval_ms: u64,
    ) -> tauri::async_runtime::JoinHandle<()> {
        let snapshot_ref = Arc::clone(&self.snapshot);
        let mut collector = DataCollector::new();

        tauri::async_runtime::spawn(async move {
            let dur = Duration::from_millis(interval_ms);
            loop {
                match collector.collect() {
                    Ok(snap) => {
                        {
                            let mut w = snapshot_ref.write().unwrap();
                            *w = snap.clone();
                        }
                        if let Err(e) = app.emit("windy://data-update", &snap) {
                            error!("Data emit error: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Data collection error: {}", e);
                    }
                }
                tokio::time::sleep(dur).await;
            }
        })
    }
}

impl Default for DataEngine {
    fn default() -> Self {
        Self::new()
    }
}
