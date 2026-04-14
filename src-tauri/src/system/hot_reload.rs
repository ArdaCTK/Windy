use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tracing::{info, warn};

/// Widget klasörlerini izler; herhangi bir dosya değişince
/// o widget'ın penceresi reload event alır.
pub struct HotReloader {
    _watcher: RecommendedWatcher,
}

impl HotReloader {
    pub fn start(widgets_dir: PathBuf, app: AppHandle) -> anyhow::Result<Self> {
        let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

        let mut watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        })?;

        watcher.watch(&widgets_dir, RecursiveMode::Recursive)?;

        // Olayları arka planda işle
        std::thread::spawn(move || {
            let mut last_path: Option<PathBuf> = None;
            let mut last_time = std::time::Instant::now();

            for res in rx {
                match res {
                    Ok(event) => {
                        // Sadece modify / create eventleri
                        if !matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                            continue;
                        }
                        // Debounce: aynı dosya 500ms içinde tekrar tetiklendiyse atla
                        if let Some(path) = event.paths.first() {
                            let now = std::time::Instant::now();
                            if last_path.as_deref() == Some(path.as_path())
                                && now.duration_since(last_time) < Duration::from_millis(500)
                            {
                                continue;
                            }
                            last_path = Some(path.clone());
                            last_time = now;

                            // Widget dizin adını bul
                            let widget_dir = find_widget_dir(path, &widgets_dir);
                            info!("Hot reload trigger: {:?}", widget_dir);

                            let _ = app.emit(
                                "windy://hot-reload",
                                serde_json::json!({ "widget_dir": widget_dir }),
                            );
                        }
                    }
                    Err(e) => warn!("Watcher error: {}", e),
                }
            }
        });

        Ok(Self { _watcher: watcher })
    }
}

fn find_widget_dir(changed_path: &PathBuf, widgets_dir: &PathBuf) -> String {
    // %APPDATA%\Windy\widgets\my-widget\index.html  →  my-widget
    if let Ok(rel) = changed_path.strip_prefix(widgets_dir) {
        if let Some(first) = rel.components().next() {
            return widgets_dir
                .join(first)
                .to_string_lossy()
                .to_string();
        }
    }
    changed_path.to_string_lossy().to_string()
}
