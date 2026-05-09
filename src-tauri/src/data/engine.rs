use super::{collector::DataCollector, types::SystemSnapshot};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::sync::watch;
use tauri::{AppHandle, Emitter};
use tracing::error;

pub struct DataEngine {
    snapshot: Arc<RwLock<SystemSnapshot>>,
    interval_tx: watch::Sender<Duration>,
}

impl DataEngine {
    pub fn new() -> Self {
        let (interval_tx, _interval_rx) = watch::channel(Duration::from_millis(1000));
        Self {
            snapshot: Arc::new(RwLock::new(SystemSnapshot::default())),
            interval_tx,
        }
    }

    pub fn set_interval_ms(&self, interval_ms: u64) {
        let safe_ms = interval_ms.max(100);
        let _ = self.interval_tx.send(Duration::from_millis(safe_ms));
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
        let mut interval_rx = self.interval_tx.subscribe();
        self.set_interval_ms(interval_ms);

        tauri::async_runtime::spawn(async move {
            let mut current_interval = *interval_rx.borrow();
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

                let sleep = tokio::time::sleep(current_interval);
                tokio::pin!(sleep);
                tokio::select! {
                    _ = &mut sleep => {}
                    changed = interval_rx.changed() => {
                        if changed.is_err() {
                            break;
                        }
                        current_interval = *interval_rx.borrow();
                        continue;
                    }
                }
                current_interval = *interval_rx.borrow();
            }
        })
    }
}

impl Default for DataEngine {
    fn default() -> Self {
        Self::new()
    }
}
