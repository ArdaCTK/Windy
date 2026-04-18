use crate::AppState;
use crate::widget::WidgetManager;
use tauri::{Manager, State};
use std::path::PathBuf;
use tauri_plugin_notification::NotificationExt;

/// Anlık sistem snapshot'ı döner (widget JS API için)
#[tauri::command]
pub async fn get_system_snapshot(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let snap = state.data_engine.get_snapshot();
    serde_json::to_value(&snap).map_err(|e| e.to_string())
}

/// Sistem temasını döner
#[tauri::command]
pub async fn get_system_theme() -> Result<String, String> {
    // Windows registry'den dark/light mode oku
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let output = Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .output()
            .map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("0x0") {
            return Ok("dark".to_string());
        }
        return Ok("light".to_string());
    }
    #[cfg(not(target_os = "windows"))]
    Ok("dark".to_string())
}

/// Basit sistem bilgisi döner
#[tauri::command]
pub async fn get_system_info(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let snap = state.data_engine.get_snapshot();
    serde_json::to_value(&snap.sysinfo).map_err(|e| e.to_string())
}

/// URL'yi varsayılan tarayıcıda aç
#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|e| format!("Invalid URL: {}", e))?;
    match parsed.scheme() {
        "http" | "https" | "mailto" => {}
        _ => return Err("Unsupported URL scheme.".to_string()),
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/c", "start", "", &url])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Dosya/klasörü Explorer'da aç
#[tauri::command]
pub async fn open_path(path: String) -> Result<(), String> {
    let requested = PathBuf::from(&path);
    let canonical = requested
        .canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&canonical)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Komut çalıştır (allow_exec=true gerektiren widgetlar için)
#[tauri::command]
pub async fn exec_command(
    command: String,
    args: Vec<String>,
    window: tauri::Window,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let allow = std::env::var("WINDY_ALLOW_EXEC").ok().as_deref() == Some("1");
    if !allow {
        return Err("Command execution is disabled by default (set WINDY_ALLOW_EXEC=1 to enable).".into());
    }
    if !command.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '.' || c == '_' || c == '-' || c == '\\' || c == ':' || c == '/') {
        return Err("Command contains unsupported characters.".into());
    }

    let caller_label = window.label().to_string();
    if caller_label.starts_with("widget_") {
        let running = state.widget_manager.list_running();
        let caller = running
            .into_iter()
            .find(|w| wlabel_for_instance(&w.id) == caller_label)
            .ok_or_else(|| "Unknown widget caller.".to_string())?;

        let cfg = WidgetManager::load_config(std::path::Path::new(&caller.path))
            .map_err(|e| format!("Widget config read failed: {}", e))?;
        if !cfg.performance.allow_exec {
            return Err("This widget is not allowed to execute shell commands (set [performance].allow_exec=true in widget.toml).".into());
        }
    } else if caller_label != "main" {
        return Err("Unsupported caller window for command execution.".into());
    }

    let output = std::process::Command::new(&command)
        .args(&args)
        .output()
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn wlabel_for_instance(id: &str) -> String {
    let short = id.replace('-', "");
    let take = short.len().min(12);
    format!("widget_{}", &short[..take])
}

/// Windows toast bildirimi göster
#[tauri::command]
pub async fn show_notification(
    title: String,
    body: String,
    app: tauri::AppHandle,
) -> Result<(), String> {
    show_notification_impl(title, body, Some(app))
}

fn show_notification_impl(
    title: String,
    body: String,
    app: Option<tauri::AppHandle>,
) -> Result<(), String> {
    let clean_title = title.trim();
    let clean_body = body.trim();
    if clean_title.is_empty() && clean_body.is_empty() {
        return Ok(());
    }
    if let Some(app) = app {
        let mut builder = app.notification().builder();
        if !clean_title.is_empty() {
            builder = builder.title(clean_title);
        } else {
            builder = builder.title("Windy");
        }
        if !clean_body.is_empty() {
            builder = builder.body(clean_body);
        }
        builder.show().map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ─── Widget Storage Commands ─────────────────────────────────────────────────

#[tauri::command]
pub async fn widget_storage_get(
    widget_id: String,
    key: String,
    state: State<'_, AppState>,
) -> Result<Option<serde_json::Value>, String> {
    match state.db.widget_storage_get(&widget_id, &key) {
        Ok(Some(v)) => {
            let parsed = serde_json::from_str(&v).unwrap_or(serde_json::Value::String(v));
            Ok(Some(parsed))
        }
        Ok(None) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub async fn widget_storage_set(
    widget_id: String,
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .db
        .widget_storage_set(&widget_id, &key, &value)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn widget_storage_delete(
    widget_id: String,
    key: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .db
        .widget_storage_delete(&widget_id, &key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn widget_storage_keys(
    widget_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    state
        .db
        .widget_storage_keys(&widget_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn widget_storage_clear(
    widget_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .db
        .widget_storage_clear(&widget_id)
        .map_err(|e| e.to_string())
}

// ─── IPC Commands ────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ipc_emit(
    event: String,
    data: String,
    from: String,
    app: tauri::AppHandle,
) -> Result<(), String> {
    use tauri::Emitter;
    let payload = serde_json::json!({
        "event": event,
        "data": serde_json::from_str::<serde_json::Value>(&data).unwrap_or(serde_json::Value::String(data)),
        "from": from,
    });
    app.emit("windy://ipc", payload).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ipc_send(
    to: String,
    event: String,
    data: String,
    from: String,
    app: tauri::AppHandle,
) -> Result<(), String> {
    use tauri::Emitter;
    // Hedef widget'ın pencere label'ını bul
    let window_label = wlabel_for_instance(&to);
    let payload = serde_json::json!({
        "event": event,
        "data": serde_json::from_str::<serde_json::Value>(&data).unwrap_or(serde_json::Value::String(data)),
        "from": from,
    });
    app.emit_to(
        tauri::EventTarget::WebviewWindow { label: window_label },
        "windy://ipc",
        payload,
    )
    .map_err(|e| e.to_string())
}

// ─── Media Commands ──────────────────────────────────────────────────────────

#[tauri::command]
pub async fn media_play() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        if let Ok(mgr) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get()) {
            if let Ok(session) = mgr.GetCurrentSession() {
                let _ = session.TryPlayAsync().and_then(|a| a.get());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn media_pause() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        if let Ok(mgr) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get()) {
            if let Ok(session) = mgr.GetCurrentSession() {
                let _ = session.TryPauseAsync().and_then(|a| a.get());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn media_next() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        if let Ok(mgr) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get()) {
            if let Ok(session) = mgr.GetCurrentSession() {
                let _ = session.TrySkipNextAsync().and_then(|a| a.get());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn media_previous() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        if let Ok(mgr) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get()) {
            if let Ok(session) = mgr.GetCurrentSession() {
                let _ = session.TrySkipPreviousAsync().and_then(|a| a.get());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn media_set_volume(_level: f32) -> Result<(), String> { Ok(()) }

/// Tüm monitörlerin gerçek fiziksel boyutlarını döner (DPI-aware)
#[tauri::command]
pub async fn get_monitors(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let monitors: Vec<_> = app.available_monitors()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|m| {
            let pos  = m.position();
            let size = m.size();
            let sf   = m.scale_factor();
            serde_json::json!({
                "x":            pos.x,
                "y":            pos.y,
                "width":        size.width,
                "height":       size.height,
                "scale_factor": sf,
                // Logical (CSS) boyutlar — JS tarafında kullanılacak
                "logical_width":  (size.width  as f64 / sf).round() as i32,
                "logical_height": (size.height as f64 / sf).round() as i32,
                "name": m.name().map(|s| s.to_string()).unwrap_or_default(),
                "is_primary": true, // Tauri primary info
            })
        })
        .collect();
    Ok(serde_json::json!(monitors))
}

/// Widget penceresinin güncel fiziksel konumunu döner
#[tauri::command]
pub async fn get_widget_position(
    instance_id: String,
    app: tauri::AppHandle,
) -> Result<serde_json::Value, String> {
    let label = wlabel_for_instance(&instance_id);
    if let Some(w) = app.get_webview_window(&label) {
        let pos  = w.outer_position().map_err(|e: tauri::Error| e.to_string())?;
        let size = w.outer_size().map_err(|e: tauri::Error| e.to_string())?;
        let sf   = w.scale_factor().map_err(|e: tauri::Error| e.to_string())?;
        return Ok(serde_json::json!({
            "x": pos.x, "y": pos.y,
            "width": size.width, "height": size.height,
            "scale_factor": sf,
        }));
    }
    Err("Widget not found".into())
}
