use crate::widget::{InstalledWidget, RunningWidget, WidgetConfig, WidgetManager};
use crate::system::apply_desktop_style;
use crate::AppState;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tracing::info;
use uuid::Uuid;

// Global HTML store — custom protocol handler bu map'ten HTML okur
pub static WIDGET_HTML_STORE: Lazy<Mutex<HashMap<String, Vec<u8>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

const REFERENCE_LAYOUT_WIDTH: f64 = 1920.0;
const REFERENCE_LAYOUT_HEIGHT: f64 = 1080.0;

fn monitor_layout_scale_from_monitor<T>(monitor: &T) -> f64
where
    T: MonitorLike,
{
    let size = monitor.size();
    let scale_factor = monitor.scale_factor().max(1.0);
    let logical_width = size.width as f64 / scale_factor;
    let logical_height = size.height as f64 / scale_factor;
    scale_from_layout(logical_width, logical_height)
}

fn scale_from_layout(logical_width: f64, logical_height: f64) -> f64 {
    let scale_x = logical_width / REFERENCE_LAYOUT_WIDTH;
    let scale_y = logical_height / REFERENCE_LAYOUT_HEIGHT;
    scale_x.min(scale_y).clamp(0.5, 2.5)
}

fn reference_to_runtime(value: u32, scale: f64) -> u32 {
    ((value as f64) * scale).round().max(1.0) as u32
}

fn runtime_to_reference(value: u32, scale: f64) -> u32 {
    ((value as f64) / scale).round().max(1.0) as u32
}

fn reference_to_runtime_i32(value: i32, scale: f64) -> i32 {
    ((value as f64) * scale).round() as i32
}

fn runtime_to_reference_i32(value: i32, scale: f64) -> i32 {
    ((value as f64) / scale).round() as i32
}

fn layout_scale_from_available_monitors(app: &AppHandle) -> f64 {
    app.available_monitors()
        .ok()
        .and_then(|mons| mons.into_iter().next())
        .map(|m| monitor_layout_scale_from_monitor(&m))
        .unwrap_or(1.0)
}

trait MonitorLike {
    fn size(&self) -> tauri::PhysicalSize<u32>;
    fn scale_factor(&self) -> f64;
}

impl MonitorLike for tauri::Monitor {
    fn size(&self) -> tauri::PhysicalSize<u32> {
        *self.size()
    }

    fn scale_factor(&self) -> f64 {
        self.scale_factor()
    }
}

// ─── Liste komutları ──────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_installed_widgets(
    state: State<'_, AppState>,
) -> Result<Vec<InstalledWidget>, String> {
    state.widget_manager.list_installed().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_running_widgets(
    state: State<'_, AppState>,
) -> Result<Vec<RunningWidget>, String> {
    Ok(state.widget_manager.list_running())
}

// ─── Widget başlat ────────────────────────────────────────────────────────

#[tauri::command]
pub async fn launch_widget(
    widget_path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    if crate::system::is_fullscreen_active() {
        return Err("Desktop is not active; widget launch is paused while fullscreen content is active.".to_string());
    }

    let widget_path = normalize_widget_path(&widget_path);
    // Check if widget is already running
    let running = state.widget_manager.list_running();
    if let Some(existing) = running.iter().find(|w| w.path == widget_path) {
        return Ok(existing.id.clone());
    }

    let path    = PathBuf::from(&widget_path);
    let config  = WidgetManager::load_config(&path).map_err(|e| e.to_string())?;
    let html    = WidgetManager::build_html(&path, &config).map_err(|e| e.to_string())?;
    let is_pro  = WidgetManager::is_pro_mode(&path);

    let instance_id  = Uuid::new_v4().to_string();
    let window_label = wlabel(&instance_id);
    let win_cfg      = &config.window;
    let persisted = state
        .db
        .get_widget_state_by_path(&widget_path)
        .map_err(|e| e.to_string())?;

    let launch_scale = layout_scale_from_available_monitors(&app);
    let ref_x = persisted.as_ref().map(|s| s.x).unwrap_or(win_cfg.x);
    let ref_y = persisted.as_ref().map(|s| s.y).unwrap_or(win_cfg.y);
    let ref_w = persisted.as_ref().map(|s| s.width).unwrap_or(win_cfg.width);
    let ref_h = persisted.as_ref().map(|s| s.height).unwrap_or(win_cfg.height);
    let saved_x = reference_to_runtime_i32(ref_x, launch_scale);
    let saved_y = reference_to_runtime_i32(ref_y, launch_scale);
    let saved_w = reference_to_runtime(ref_w, launch_scale);
    let saved_h = reference_to_runtime(ref_h, launch_scale);

    // HTML'i global store'a kaydet — custom protocol buradan okuyacak
    WIDGET_HTML_STORE.lock().unwrap()
        .insert(window_label.clone(), html.into_bytes());

    // windy-widget://localhost/{label} URL'si ile aç
    let url_str = format!("windy-widget://localhost/{}", window_label);
    let url: url::Url = url_str.parse().map_err(|e: url::ParseError| e.to_string())?;

    let pref_json = state
        .db
        .widget_storage_get(&widget_path, "__window_prefs")
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
    let transparency = pref_json
        .as_ref()
        .and_then(|p| p.get("transparency"))
        .and_then(|v| v.as_bool())
        .unwrap_or(win_cfg.transparency);
    let hide_on_fullscreen = pref_json
        .as_ref()
        .and_then(|p| p.get("hide_on_fullscreen"))
        .and_then(|v| v.as_bool())
        .unwrap_or(win_cfg.hide_on_fullscreen);

    let api_js  = build_windy_api_js(&instance_id, hide_on_fullscreen, &config.widget.name);
    let drag_js = build_drag_js(&instance_id, &widget_path);

    let window = WebviewWindowBuilder::new(
        &app,
        &window_label,
        WebviewUrl::CustomProtocol(url),
    )
    .title(format!("Windy: {}", config.widget.name))
    .inner_size(saved_w as f64, saved_h as f64)
    .position(saved_x as f64, saved_y as f64)
    .transparent(transparency)
    .decorations(false)
    .skip_taskbar(true)     // Görev çubuğundan gizle
    .always_on_top(win_cfg.always_on_top)
    .resizable(false)
    .shadow(false)
    .initialization_script(&api_js)
    .initialization_script(&drag_js)
    .build()
    .map_err(|e| e.to_string())?;

    // Windows: WS_EX_TOOLWINDOW → Alt+Tab + taskbar'dan gizle
    #[cfg(target_os = "windows")]
    {
        if let Ok(hwnd) = window.hwnd() {
            apply_desktop_style(hwnd.0 as isize);
        }
    }
    let _ = window.set_size(tauri::LogicalSize::new(saved_w as f64, saved_h as f64));
    let _ = window.set_position(tauri::PhysicalPosition::new(saved_x, saved_y));

    let running = RunningWidget {
        id:          instance_id.clone(),
        name:        config.widget.name.clone(),
        path:        widget_path,
        version:     config.widget.version,
        author:      config.widget.author,
        enabled:     true,
        x:           saved_x,
        y:           saved_y,
        width:       saved_w,
        height:      saved_h,
        layout_scale: launch_scale,
        is_pro_mode: is_pro,
        transparency,
        hide_on_fullscreen,
    };

    let _ = state.db.save_widget_state(&crate::core::WidgetState {
        id: running.path.clone(),
        widget_path: running.path.clone(),
        enabled: true,
        x: runtime_to_reference_i32(running.x, running.layout_scale),
        y: runtime_to_reference_i32(running.y, running.layout_scale),
        width: runtime_to_reference(running.width, running.layout_scale),
        height: runtime_to_reference(running.height, running.layout_scale),
    });
    state.widget_manager.register_running(running);
    info!("Launched widget: {} ({})", config.widget.name, instance_id);
    Ok(instance_id)
}

// ─── Diğer widget komutları ───────────────────────────────────────────────

#[tauri::command]
pub async fn close_widget(
    instance_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    close_widget_instance(&instance_id, &app, &state)
}

#[tauri::command]
pub async fn close_all_widgets(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let running = state.widget_manager.list_running();
    for widget in running {
        let _ = close_widget_instance(&widget.id, &app, &state);
    }
    Ok(())
}

#[tauri::command]
pub async fn update_widget_position(
    instance_id: String,
    x: i32,
    y: i32,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let label = wlabel(&instance_id);
    let mut layout_scale = None;
    if let Some(w) = app.get_webview_window(&label) {
        w.set_position(tauri::PhysicalPosition::new(x, y))
            .map_err(|e| e.to_string())?;
        layout_scale = w
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| monitor_layout_scale_from_monitor(&m));
    }
    state.widget_manager.update_running_position(&instance_id, x, y);
    if let Some(scale) = layout_scale {
        state.widget_manager.update_running_layout_scale(&instance_id, scale);
    }
    if let Some(run) = state.widget_manager.get_running(&instance_id) {
        let _ = state.db.save_widget_state(&crate::core::WidgetState {
            id: run.path.clone(),
            widget_path: run.path,
            enabled: true,
            x: runtime_to_reference_i32(x, run.layout_scale),
            y: runtime_to_reference_i32(y, run.layout_scale),
            width: runtime_to_reference(run.width, run.layout_scale),
            height: runtime_to_reference(run.height, run.layout_scale),
        });
        use tauri::Emitter;
        let _ = app.emit("windy://widgets-updated", ());
    }
    Ok(())
}

#[tauri::command]
pub async fn update_widget_size(
    instance_id: String, width: u32, height: u32, app: AppHandle, state: State<'_, AppState>,
) -> Result<(), String> {
    let mut layout_scale = None;
    if let Some(w) = app.get_webview_window(&wlabel(&instance_id)) {
        w.set_size(tauri::LogicalSize::new(width as f64, height as f64))
            .map_err(|e| e.to_string())?;
        layout_scale = w
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| monitor_layout_scale_from_monitor(&m));
    }
    state.widget_manager.update_running_size(&instance_id, width, height);
    if let Some(scale) = layout_scale {
        state.widget_manager.update_running_layout_scale(&instance_id, scale);
    }
    if let Some(run) = state.widget_manager.get_running(&instance_id) {
        let _ = state.db.save_widget_state(&crate::core::WidgetState {
            id: run.path.clone(),
            widget_path: run.path,
            enabled: true,
            x: runtime_to_reference_i32(run.x, run.layout_scale),
            y: runtime_to_reference_i32(run.y, run.layout_scale),
            width: runtime_to_reference(width, run.layout_scale),
            height: runtime_to_reference(height, run.layout_scale),
        });
        use tauri::Emitter;
        let _ = app.emit("windy://widgets-updated", ());
    }
    Ok(())
}

#[tauri::command]
pub async fn update_widget_window_prefs(
    instance_id: String,
    transparency: bool,
    hide_on_fullscreen: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Some(run) = state.widget_manager.get_running(&instance_id) {
        let payload = serde_json::json!({
            "transparency": transparency,
            "hide_on_fullscreen": hide_on_fullscreen
        });
        state
            .db
            .widget_storage_set(&run.path, "__window_prefs", &payload.to_string())
            .map_err(|e| e.to_string())?;
        state
            .widget_manager
            .update_running_window_prefs(&instance_id, transparency, hide_on_fullscreen);
    }
    Ok(())
}

#[tauri::command]
pub async fn hide_widget(instance_id: String, app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(&wlabel(&instance_id)) {
        w.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn show_widget(instance_id: String, app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(&wlabel(&instance_id)) {
        w.show().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn set_click_through(
    instance_id: String, enabled: bool, app: AppHandle,
) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(&wlabel(&instance_id)) {
        w.set_ignore_cursor_events(enabled).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn install_widget_package(
    package_path: String, state: State<'_, AppState>,
) -> Result<String, String> {
    state.widget_manager
        .install_package(&PathBuf::from(package_path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_and_install_widget(
    download_url: String, widget_id: String, state: State<'_, AppState>,
) -> Result<String, String> {
    use std::io::Cursor;
    const MAX_WIDGET_ARCHIVE_BYTES: u64 = 20 * 1024 * 1024;

    validate_download_url(&download_url, &widget_id)?;

    let response = reqwest::get(&download_url)
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download failed: HTTP {}", response.status()));
    }
    if let Some(len) = response.content_length() {
        if len > MAX_WIDGET_ARCHIVE_BYTES {
            return Err(format!("Widget archive is too large ({} bytes).", len));
        }
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Download body read failed: {}", e))?;
    if bytes.len() as u64 > MAX_WIDGET_ARCHIVE_BYTES {
        return Err(format!("Widget archive is too large ({} bytes).", bytes.len()));
    }

    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| format!("Invalid zip archive: {}", e))?;

    if !widget_id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("Invalid widget_id".to_string());
    }

    let widgets_dir = state.widget_manager.widgets_dir();
    let dest = widgets_dir.join(&widget_id);

    if dest.exists() {
        std::fs::remove_dir_all(&dest)
            .map_err(|e| format!("Failed to delete previous widget: {}", e))?;
    }

    std::fs::create_dir_all(&dest)
        .map_err(|e| format!("Failed to create destination directory: {}", e))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("Zip read error: {}", e))?;

        let out_path = match file.enclosed_name() {
            Some(p) => {
                let path_str = p.to_string_lossy();
                let parts: Vec<&str> = path_str.split('/').filter(|s| !s.is_empty()).collect();
                if parts.is_empty() {
                    continue;
                }
                let relative = if parts.len() > 1 {
                    std::path::PathBuf::from(parts[1..].join("/"))
                } else {
                    std::path::PathBuf::from(parts[0])
                };
                let candidate = dest.join(relative);
                if !candidate.starts_with(&dest) {
                    continue;
                }
                candidate
            }
            None => continue,
        };

        if file.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| format!("Directory create failed: {}", e))?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Directory create failed: {}", e))?;
            }
            let mut out = std::fs::File::create(&out_path)
                .map_err(|e| format!("File create failed: {}", e))?;
            std::io::copy(&mut file, &mut out)
                .map_err(|e| format!("File write failed: {}", e))?;
        }
    }

    if !dest.join("widget.toml").exists() {
        let _ = std::fs::remove_dir_all(&dest);
        return Err("Install failed: widget.toml missing in package.".to_string());
    }

    let temp_path = widgets_dir.join(format!("temp_{}.windy", widget_id));
    if temp_path.exists() {
        let _ = std::fs::remove_file(&temp_path);
    }

    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn reload_widget_by_path(
    widget_path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let widget_path = normalize_widget_path(&widget_path);
    let running = state.widget_manager.list_running();
    let Some(run) = running.iter().find(|w| w.path == widget_path) else {
        // Avoid auto-launching newly installed widgets from hot-reload events.
        return Ok(());
    };
    if let Some(w) = app.get_webview_window(&wlabel(&run.id)) {
        let _ = w.close();
    }
    WIDGET_HTML_STORE.lock().unwrap().remove(&wlabel(&run.id));
    state.widget_manager.unregister_running(&run.id);

    let _ = launch_widget(widget_path, app, state).await?;
    Ok(())
}

#[tauri::command]
pub async fn uninstall_widget(
    widget_path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let normalized = normalize_widget_path(&widget_path);

    // If running, close the corresponding webview first so file deletion succeeds.
    if let Some(run) = state
        .widget_manager
        .list_running()
        .into_iter()
        .find(|w| w.path == normalized)
    {
        if let Some(w) = app.get_webview_window(&wlabel(&run.id)) {
            let _ = w.close();
        }
        WIDGET_HTML_STORE.lock().unwrap().remove(&wlabel(&run.id));
        state.widget_manager.unregister_running(&run.id);
    }

    state
        .widget_manager
        .uninstall(&normalized)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_widget_config(widget_path: String) -> Result<WidgetConfig, String> {
    WidgetManager::load_config(&PathBuf::from(widget_path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_widget_folder(widget_path: String) -> Result<(), String> {
    let requested = PathBuf::from(&widget_path);
    let canonical = requested
        .canonicalize()
        .map_err(|e| format!("Invalid widget path: {}", e))?;
    let dir = if canonical.is_dir() {
        canonical
    } else {
        canonical
            .parent()
            .ok_or_else(|| "Widget path has no parent directory".to_string())?
            .to_path_buf()
    };
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer").arg(&dir).spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn widget_log(
    level: String, widget: String, instance_id: String, message: String, app: AppHandle,
) -> Result<(), String> {
    use tauri::Emitter;
    let _ = app.emit("windy://widget-log", serde_json::json!({
        "level": level, "widget": widget, "instance_id": instance_id, "message": message
    }));
    Ok(())
}

#[tauri::command]
pub async fn show_context_menu(
    instance_id: String, locked: bool, app: AppHandle,
) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    let wlabel = wlabel(&instance_id);
    let window = app.get_webview_window(&wlabel).ok_or("No window")?;

    let lock_text = if locked { "Unlock Position" } else { "Lock Position" };
    let id_lock   = format!("wmenu_{}_lock", instance_id);
    let id_reload = format!("wmenu_{}_reload", instance_id);
    let id_folder = format!("wmenu_{}_folder", instance_id);
    let id_close  = format!("wmenu_{}_close", instance_id);

    let item_lock   = MenuItem::with_id(&app, id_lock,   lock_text,          true, None::<&str>).unwrap();
    let item_reload = MenuItem::with_id(&app, id_reload, "Reload",            true, None::<&str>).unwrap();
    let item_folder = MenuItem::with_id(&app, id_folder, "Open Widget Folder",true, None::<&str>).unwrap();
    let item_close  = MenuItem::with_id(&app, id_close,  "Close Widget",      true, None::<&str>).unwrap();
    let sep1        = PredefinedMenuItem::separator(&app).unwrap();
    let sep2        = PredefinedMenuItem::separator(&app).unwrap();

    let menu = Menu::with_items(&app, &[
        &item_lock, &sep1, &item_reload, &item_folder, &sep2, &item_close
    ]).unwrap();
    window.popup_menu(&menu).unwrap_or(());
    Ok(())
}

// ─── Yardımcılar ──────────────────────────────────────────────────────────

fn wlabel(id: &str) -> String {
    let short = id.replace('-', "");
    let take = short.len().min(12);
    format!("widget_{}", &short[..take])
}

fn close_widget_instance(
    instance_id: &str,
    app: &AppHandle,
    state: &State<'_, AppState>,
) -> Result<(), String> {
    if let Some(run) = state.widget_manager.get_running(instance_id) {
        let mut x = run.x;
        let mut y = run.y;
        let mut layout_scale = run.layout_scale;
        if let Some(w) = app.get_webview_window(&wlabel(instance_id)) {
            if let Ok(pos) = w.outer_position() {
                x = pos.x;
                y = pos.y;
            }
            if let Ok(Some(m)) = w.current_monitor() {
                layout_scale = monitor_layout_scale_from_monitor(&m);
            }
        }
        let _ = state.db.save_widget_state(&crate::core::WidgetState {
            id: run.path.clone(),
            widget_path: run.path.clone(),
            enabled: false,
            x: runtime_to_reference_i32(x, layout_scale),
            y: runtime_to_reference_i32(y, layout_scale),
            width: runtime_to_reference(run.width, layout_scale),
            height: runtime_to_reference(run.height, layout_scale),
        });
    }

    let label = wlabel(instance_id);
    if let Some(w) = app.get_webview_window(&label) {
        w.close().map_err(|e| e.to_string())?;
    }
    WIDGET_HTML_STORE.lock().unwrap().remove(&label);
    state.widget_manager.unregister_running(instance_id);
    Ok(())
}

fn normalize_widget_path(p: &str) -> String {
    let pb = PathBuf::from(p);
    if let Ok(abs) = std::fs::canonicalize(&pb) {
        return abs.to_string_lossy().to_string().replace('\\', "/").to_lowercase();
    }
    Path::new(p).to_string_lossy().to_string().replace('\\', "/").to_lowercase()
}

fn validate_download_url(download_url: &str, widget_id: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(download_url).map_err(|e| format!("Invalid download URL: {}", e))?;
    if parsed.scheme() != "https" {
        return Err("Only HTTPS download URLs are allowed.".to_string());
    }
    let allow_untrusted = std::env::var("WINDY_ALLOW_UNTRUSTED_WIDGETS")
        .ok()
        .as_deref()
        == Some("1");
    if allow_untrusted {
        return Ok(parsed);
    }
    if parsed.host_str().unwrap_or_default() != "raw.githubusercontent.com" {
        return Err("Only raw.githubusercontent.com is allowed for widget downloads.".to_string());
    }
    let expected_path = format!("/ArdaCTK/WindyHub/main/widgets/{}/widget.zip", widget_id);
    if parsed.path() != expected_path {
        return Err("Download URL does not match widget id.".to_string());
    }
    Ok(parsed)
}

// ─── Windy JS API Injection ───────────────────────────────────────────────
// window.__TAURI_INTERNALS__ her Tauri webview'de mevcuttur.
// window.__TAURI__ SADECE @tauri-apps/api yüklendiğinde vardır.
// Widget HTML'leri @tauri-apps/api içermez, bu yüzden __TAURI_INTERNALS__ kullanıyoruz.

fn build_windy_api_js(instance_id: &str, hide_on_fullscreen: bool, widget_name: &str) -> String {
    let id  = instance_id;
    let mut s = String::new();

    s.push_str("(function() {\n");
    s.push_str("  // Tauri internals hazır olana kadar bekle\n");
    s.push_str("  var _retries = 0;\n");
    s.push_str("  function _init() {\n");
    s.push_str("    var _t = window.__TAURI_INTERNALS__;\n");
    s.push_str("    if (!_t) { if (_retries++ < 100) { setTimeout(_init, 20); } return; }\n");
    s.push_str("\n");
    s.push_str("    var _invoke = function(cmd, args) { return _t.invoke(cmd, args || {}); };\n");
    s.push_str("    var _cb     = function(fn) { return _t.transformCallback(fn); };\n");
    s.push_str("\n");
    // Tauri event listener — plugin:event|listen kullan
    s.push_str("    function _listen(event, handler) {\n");
    s.push_str("      var hid = _cb(handler);\n");
    s.push_str("      return _invoke('plugin:event|listen', { event: event, target: { kind: 'Any' }, handler: hid })\n");
    s.push_str("        .then(function(eid) {\n");
    s.push_str("          return function() { _invoke('plugin:event|unlisten', { event: event, eventId: eid }); };\n");
    s.push_str("        });\n");
    s.push_str("    }\n");
    s.push_str("\n");
    s.push_str("    var subs = {};\n");
    s.push_str("    function addSub(key, cb) {\n");
    s.push_str("      if (!subs[key]) subs[key] = [];\n");
    s.push_str("      subs[key].push(cb);\n");
    s.push_str("      return function() { subs[key] = subs[key].filter(function(x){ return x !== cb; }); };\n");
    s.push_str("    }\n");
    s.push_str("    function fire(key, data) {\n");
    s.push_str("      (subs[key] || []).forEach(function(cb) { try { cb(data); } catch(e) {} });\n");
    s.push_str("    }\n");
    s.push_str("\n");
    // Canlı veri dinleyicisi
    s.push_str("    _listen('windy://data-update', function(e) {\n");
    s.push_str("      var data = e.payload;\n");
    s.push_str("      if (!data) return;\n");
    s.push_str("      fire('all', data);\n");
    s.push_str("      Object.keys(data).forEach(function(src) { fire(src, data[src]); });\n");
    s.push_str("      fire('__event_update', data);\n");
    s.push_str("    });\n");
    s.push_str("\n");
    // Fullscreen dinleyicisi
    s.push_str("    _listen('windy://fullscreen', function(e) {\n");
    s.push_str("      var ev = e.payload ? 'fullscreen-enter' : 'fullscreen-leave';\n");
    s.push_str("      fire('__event_' + ev);\n");
    if hide_on_fullscreen {
        // Otomatik gizle/göster
        s.push_str("      if (e.payload) { document.body.style.display='none'; }\n");
        s.push_str("      else { document.body.style.display=''; }\n");
    }
    s.push_str("    });\n");
    s.push_str("\n");
    // IPC dinleyicisi
    s.push_str("    _listen('windy://ipc', function(e) {\n");
    s.push_str("      var p = e.payload || {};\n");
    s.push_str("      fire('__ipc_' + (p.event || ''), p.data);\n");
    s.push_str("    });\n");
    s.push_str("\n");
    s.push_str(&format!("    var INSTANCE_ID = '{}';\n", id));
    s.push_str("\n");
    // Windy API objesi
    s.push_str("    window.__windy__ = {\n");
    s.push_str("      data: {\n");
    s.push_str("        get: function(src) {\n");
    s.push_str("          return _invoke('get_system_snapshot').then(function(s) { return src==='all' ? s : (s[src] || s); });\n");
    s.push_str("        },\n");
    s.push_str("        subscribe: function(src, cb) { return addSub(src, cb); },\n");
    s.push_str("      },\n");
    s.push_str("      http: {\n");
    s.push_str("        get: function(url, opts) {\n");
    s.push_str("          opts = opts || {};\n");
    s.push_str("          var q = opts.params ? '?' + new URLSearchParams(opts.params) : '';\n");
    s.push_str("          return fetch(url + q, { headers: opts.headers || {} }).then(function(r) {\n");
    s.push_str("            return (r.headers.get('content-type') || '').includes('json') ? r.json() : r.text();\n");
    s.push_str("          });\n");
    s.push_str("        },\n");
    s.push_str("        post: function(url, body, opts) {\n");
    s.push_str("          opts = opts || {};\n");
    s.push_str("          var h = Object.assign({'Content-Type':'application/json'}, opts.headers || {});\n");
    s.push_str("          return fetch(url, { method:'POST', headers:h, body:JSON.stringify(body) }).then(function(r) {\n");
    s.push_str("            return (r.headers.get('content-type') || '').includes('json') ? r.json() : r.text();\n");
    s.push_str("          });\n");
    s.push_str("        },\n");
    s.push_str("        fetch: function(u, i) { return fetch(u, i); },\n");
    s.push_str("      },\n");
    s.push_str("      widget: {\n");
    s.push_str("        setSize:        function(w,h) { return _invoke('update_widget_size',     { instanceId:INSTANCE_ID, width:w, height:h }); },\n");
    s.push_str("        setPosition:    function(x,y) { return _invoke('update_widget_position', { instanceId:INSTANCE_ID, x:x, y:y }); },\n");
    s.push_str("        setOpacity:     function(o)   { document.documentElement.style.opacity = o; },\n");
    s.push_str("        setClickThrough:function(v)   { return _invoke('set_click_through', { instanceId:INSTANCE_ID, enabled:v }); },\n");
    s.push_str("        reload:         function()    { location.reload(); },\n");
    s.push_str("        close:          function()    { return _invoke('close_widget', { instanceId:INSTANCE_ID }); },\n");
    s.push_str("      },\n");
    s.push_str("      system: {\n");
    s.push_str("        openUrl:  function(u) { return _invoke('open_url',          { url:u }); },\n");
    s.push_str("        openPath: function(p) { return _invoke('open_path',         { path:p }); },\n");
    s.push_str("        notify:   function(t,b) { return _invoke('show_notification', { title:t, body:b }); },\n");
    s.push_str("        getTheme: function() { return _invoke('get_system_theme'); },\n");
    s.push_str("        getInfo:  function() { return _invoke('get_system_info'); },\n");
    s.push_str("        exec:     function(cmd, args) { return _invoke('exec_command', { command:cmd, args:args||[] }); },\n");
    s.push_str("      },\n");
    s.push_str("      storage: {\n");
    s.push_str("        get:    function(k)   { return _invoke('widget_storage_get',    { widgetId:INSTANCE_ID, key:k }); },\n");
    s.push_str("        set:    function(k,v) { return _invoke('widget_storage_set',    { widgetId:INSTANCE_ID, key:k, value:JSON.stringify(v) }); },\n");
    s.push_str("        delete: function(k)   { return _invoke('widget_storage_delete', { widgetId:INSTANCE_ID, key:k }); },\n");
    s.push_str("        clear:  function()    { return _invoke('widget_storage_clear',  { widgetId:INSTANCE_ID }); },\n");
    s.push_str("        keys:   function()    { return _invoke('widget_storage_keys',   { widgetId:INSTANCE_ID }); },\n");
    s.push_str("      },\n");
    s.push_str("      on:   function(ev, cb) { return addSub('__event_' + ev, cb); },\n");
    s.push_str("      emit: function(ev, d)  { return _invoke('ipc_emit', { event:ev, data:JSON.stringify(d), from:INSTANCE_ID }); },\n");
    s.push_str("      ipc: {\n");
    s.push_str("        on:   function(ev, cb)    { return addSub('__ipc_' + ev, cb); },\n");
    s.push_str("        emit: function(ev, d)     { return _invoke('ipc_emit', { event:ev, data:JSON.stringify(d), from:INSTANCE_ID }); },\n");
    s.push_str("        send: function(to, ev, d) { return _invoke('ipc_send', { to:to, event:ev, data:JSON.stringify(d), from:INSTANCE_ID }); },\n");
    s.push_str("      },\n");
    s.push_str("      media: {\n");
    s.push_str("        play:      function() { return _invoke('media_play'); },\n");
    s.push_str("        pause:     function() { return _invoke('media_pause'); },\n");
    s.push_str("        next:      function() { return _invoke('media_next'); },\n");
    s.push_str("        previous:  function() { return _invoke('media_previous'); },\n");
    s.push_str("        setVolume: function(l){ return _invoke('media_set_volume', { level:l }); },\n");
    s.push_str("      },\n");
    s.push_str("    };\n");
    s.push_str("\n");
    // Widget settings namespace — konum + özel ayarlar için
    s.push_str("    // ─── Widget Settings (konum + özel ayarlar) ─────────────────────────\n");
    s.push_str("    window.__windy__.settings = {\n");
    s.push_str("      // Widget'a özgü bir ayarı kaydet\n");
    s.push_str("      save: function(key, value) {\n");
    s.push_str("        return _invoke('widget_storage_set', {\n");
    s.push_str("          widgetId: INSTANCE_ID,\n");
    s.push_str("          key: '__setting_' + key,\n");
    s.push_str("          value: JSON.stringify(value)\n");
    s.push_str("        });\n");
    s.push_str("      },\n");
    s.push_str("      // Kaydedilmiş ayarı oku\n");
    s.push_str("      load: function(key, defaultVal) {\n");
    s.push_str("        return _invoke('widget_storage_get', {\n");
    s.push_str("          widgetId: INSTANCE_ID,\n");
    s.push_str("          key: '__setting_' + key\n");
    s.push_str("        }).then(function(v) { return v !== null && v !== undefined ? v : defaultVal; });\n");
    s.push_str("      },\n");
    s.push_str("      // Tüm kayıtlı ayarları sil\n");
    s.push_str("      reset: function() {\n");
    s.push_str("        return _invoke('widget_storage_clear', { widgetId: INSTANCE_ID });\n");
    s.push_str("      },\n");
    s.push_str("    };\n");
    s.push_str("\n");
    // İlk veri yüklemesi — template'ler boş görünmesin
    s.push_str("    _invoke('get_system_snapshot').then(function(data) {\n");
    s.push_str("      if (!data) return;\n");
    s.push_str("      fire('all', data);\n");
    s.push_str("      Object.keys(data).forEach(function(src) { fire(src, data[src]); });\n");
    s.push_str("    }).catch(function(){});\n");
    // Console interceptors for log viewer
    s.push_str("    var _ogLog = console.log; var _ogWarn = console.warn; var _ogErr = console.error; var _ogDbg = console.debug;\n");
    s.push_str("    function _logToApp(lvl, args) {\n");
    s.push_str("      var msg = Array.from(args).map(function(a) { return typeof a==='object' ? JSON.stringify(a) : String(a); }).join(' ');\n");
    s.push_str(&format!("      _invoke('widget_log', {{ level: lvl, widget: '{}', instanceId: INSTANCE_ID, message: msg }}).catch(function(){{}});\n", widget_name.replace('\'', "\\'")));
    s.push_str("    }\n");
    s.push_str("    console.log = function()   { _ogLog.apply(console, arguments); _logToApp('info', arguments);  };\n");
    s.push_str("    console.warn = function()  { _ogWarn.apply(console, arguments); _logToApp('warn', arguments); };\n");
    s.push_str("    console.error = function() { _ogErr.apply(console, arguments); _logToApp('error', arguments); };\n");
    s.push_str("    console.debug = function() { _ogDbg.apply(console, arguments); _logToApp('debug', arguments); };\n");
    s.push_str("\n");
    s.push_str("    function _measureContent() {\n");
    s.push_str("      var de = document.documentElement, b = document.body;\n");
    s.push_str("      if (!de || !b) return null;\n");
    s.push_str("      var br = b.getBoundingClientRect ? b.getBoundingClientRect() : { width: 0, height: 0 };\n");
    s.push_str("      var w = Math.ceil(Math.max(de.scrollWidth, b.scrollWidth, de.offsetWidth, b.offsetWidth, br.width));\n");
    s.push_str("      var h = Math.ceil(Math.max(de.scrollHeight, b.scrollHeight, de.offsetHeight, b.offsetHeight, br.height));\n");
    s.push_str("      if (!Number.isFinite(w) || !Number.isFinite(h) || w < 32 || h < 32) return null;\n");
    s.push_str("      return { width: w, height: h };\n");
    s.push_str("    }\n");
    s.push_str("    function _syncWindowToContent() {\n");
    s.push_str("      var size = _measureContent();\n");
    s.push_str("      if (!size) return;\n");
    s.push_str("      _invoke('get_widget_position', { instanceId: INSTANCE_ID }).then(function(pos) {\n");
    s.push_str("        if (!pos) return;\n");
    s.push_str("        var sf = pos.scale_factor || window.devicePixelRatio || 1;\n");
    s.push_str("        var currentW = Math.round((pos.width || 0) / sf);\n");
    s.push_str("        var currentH = Math.round((pos.height || 0) / sf);\n");
    s.push_str("        if (Math.abs(currentW - size.width) > 2 || Math.abs(currentH - size.height) > 2) {\n");
    s.push_str("          _invoke('update_widget_size', { instanceId: INSTANCE_ID, width: size.width, height: size.height }).catch(function(){});\n");
    s.push_str("        }\n");
    s.push_str("      }).catch(function(){});\n");
    s.push_str("    }\n");
    s.push_str("    setTimeout(_syncWindowToContent, 120);\n");
    s.push_str("    window.addEventListener('load', function() { setTimeout(_syncWindowToContent, 80); });\n");
    s.push_str("    if (window.ResizeObserver) {\n");
    s.push_str("      var _ro = new ResizeObserver(function() { clearTimeout(window.__windyResizeTimer); window.__windyResizeTimer = setTimeout(_syncWindowToContent, 80); });\n");
    s.push_str("      if (document.body) _ro.observe(document.body);\n");
    s.push_str("      if (document.documentElement) _ro.observe(document.documentElement);\n");
    s.push_str("    }\n");
    s.push_str("\n");
    s.push_str("    console.log('[Windy] API ready', INSTANCE_ID);\n");
    s.push_str("  } // end _init\n");
    s.push_str("\n");
    s.push_str("  _init();\n");
    s.push_str("})();\n");
    s
}

// ─── Drag + Context Menu ──────────────────────────────────────────────────

fn build_drag_js(instance_id: &str, widget_path: &str) -> String {
    // Drag çözümü: Tauri native startDragging() kullan (DPI sorunsuz, lag yok)
    // mousedown → startDragging (native OS drag)
    // mouseup → pozisyonu oku, snap uygula, kaydet
    let id = instance_id;
    let mut s = String::new();
    s.push_str("(function() {\n");
    s.push_str(&format!("  var IID = '{}';\n", id));
    s.push_str(&format!("  window.__WIDGET_PATH__ = '{}';\n", widget_path.replace('\\', "\\\\").replace('\'', "\\'")));
    s.push_str(r#"
  var locked  = false;
  var dragging = false;
  var SNAP    = 18;
  var GRID    = 24;
  var GRID_SNAP = 10;
  var SKIP    = ['BUTTON','A','INPUT','SELECT','TEXTAREA','LABEL'];

  setTimeout(function() {
    if (window.__windy__ && window.__windy__.settings) {
      window.__windy__.settings.load('__drag_lock', false).then(function(v) {
        locked = (v === true || v === 'true');
      });
    }
  }, 500);

  function _inv(cmd, args) {
    var t = window.__TAURI_INTERNALS__;
    return t ? t.invoke(cmd, args || {}) : Promise.resolve(null);
  }

  function _chooseNearest(value, candidates, threshold) {
    var best = null;
    var bestDiff = threshold + 1;
    for (var i = 0; i < candidates.length; i++) {
      var cand = candidates[i];
      if (cand === null || cand === undefined || !Number.isFinite(cand)) continue;
      var diff = Math.abs(value - cand);
      if (diff < bestDiff) {
        best = cand;
        bestDiff = diff;
      }
    }
    return bestDiff <= threshold ? best : null;
  }

  function _gridSnap(value, origin) {
    var base = Number.isFinite(origin) ? origin : 0;
    return Math.round((value - base) / GRID) * GRID + base;
  }

  function _pushIfMissing(arr, value) {
    if (!Number.isFinite(value)) return;
    for (var i = 0; i < arr.length; i++) {
      if (Math.abs(arr[i] - value) < 0.5) return;
    }
    arr.push(value);
  }

  // ─── Native Drag ─────────────────────────────────────────────────────────
  // Tauri'nin startDragging() OS'a bırakır — DPI scaling, lag, glitch YOK.
  // Bırakınca konumu okuyup snap uyguluyoruz.

  document.addEventListener('mousedown', function(e) {
    if (locked || e.button !== 0) return;
    if (SKIP.indexOf(e.target.tagName) !== -1) return;
    if (e.target.closest('[data-no-drag]')) return;

    // Scroll yapılabilir alan içinde değilsek drag başlat
    var el = e.target;
    while (el && el !== document.body) {
      var s2 = window.getComputedStyle(el);
      if (el.scrollHeight > el.clientHeight + 4 &&
          s2.overflowY !== 'hidden' && s2.overflowY !== 'visible') return;
      el = el.parentElement;
    }

    // Tauri native drag — tek invoke, OS halleder
    _inv('plugin:window|start_dragging');
    dragging = true;
    document.body.style.cursor = 'grabbing';
    e.preventDefault();
  }, { capture: true });

  // Mouse bırakıldığında snap uygula + kaydet
  document.addEventListener('mouseup', function() {
    if (!dragging) return;
    dragging = false;
    document.body.style.cursor = '';
    // Kısa gecikme — OS drag bitsin, pencere yeni pozisyonuna oturmuş olsun
    setTimeout(function() {
      _inv('get_widget_position', { instanceId: IID }).then(function(pos) {
        if (!pos) return;
        _inv('get_monitors').then(function(mons) {
          _inv('list_running_widgets').then(function(widgets) {
            var promises = (widgets || []).map(function(w) {
              if (w.id === IID) return Promise.resolve(null);
              return _inv('get_widget_position', { instanceId: w.id }).catch(function() { return null; });
            });
            Promise.all(promises).then(function(rects) {
              var validWidgets = rects.filter(function(r) { return r; });
              applyHybridSnap(pos.x, pos.y, pos.width, pos.height, mons || [], validWidgets);
            });
          });
        });
      });
    }, 80);
  });

  function applyHybridSnap(cx, cy, cw, ch, mons, widgets) {
    var mon = null;
    for (var i = 0; i < mons.length; i++) {
      var m = mons[i];
      if (cx >= m.x && cx < m.x + m.width &&
          cy >= m.y && cy < m.y + m.height) { mon = m; break; }
    }
    if (!mon && mons.length > 0) mon = mons[0];
    if (!mon) {
      _inv('update_widget_position', {
        instanceId: IID,
        x: Math.round(_gridSnap(cx, 0)),
        y: Math.round(_gridSnap(cy, 0))
      });
      return;
    }

    var ww = cw || Math.round(window.outerWidth  * (window.devicePixelRatio || 1));
    var wh = ch || Math.round(window.outerHeight * (window.devicePixelRatio || 1));
    var nx = cx, ny = cy;
    var xCandidates = [];
    var yCandidates = [];

    function addX(v) { _pushIfMissing(xCandidates, v); }
    function addY(v) { _pushIfMissing(yCandidates, v); }

    // Monitor edges and center
    addX(mon.x);
    addX(mon.x + mon.width - ww);
    addX(mon.x + Math.round((mon.width - ww) / 2));
    addY(mon.y);
    addY(mon.y + mon.height - wh);
    addY(mon.y + Math.round((mon.height - wh) / 2));

    // Grid lines around the current coordinate
    var gx0 = _gridSnap(nx, mon.x);
    var gy0 = _gridSnap(ny, mon.y);
    for (var gx = gx0 - GRID; gx <= gx0 + GRID; gx += GRID) addX(gx);
    for (var gy = gy0 - GRID; gy <= gy0 + GRID; gy += GRID) addY(gy);

    // Nearby widget edges / centers
    for (var j = 0; j < widgets.length; j++) {
      var w = widgets[j];
      addX(w.x - ww);
      addX(w.x);
      addX(w.x + w.width);
      addX(w.x + w.width - ww);
      addX(w.x + Math.round(w.width / 2) - Math.round(ww / 2));

      addY(w.y - wh);
      addY(w.y);
      addY(w.y + w.height);
      addY(w.y + w.height - wh);
      addY(w.y + Math.round(w.height / 2) - Math.round(wh / 2));
    }

    var snappedX = _chooseNearest(nx, xCandidates, SNAP);
    var snappedY = _chooseNearest(ny, yCandidates, SNAP);

    if (snappedX !== null) nx = snappedX;
    else {
      var gx = _chooseNearest(nx, [_gridSnap(nx, mon.x)], GRID_SNAP);
      if (gx !== null) nx = gx;
    }

    if (snappedY !== null) ny = snappedY;
    else {
      var gy = _chooseNearest(ny, [_gridSnap(ny, mon.y)], GRID_SNAP);
      if (gy !== null) ny = gy;
    }

    _inv('update_widget_position', { instanceId: IID, x: Math.round(nx), y: Math.round(ny) });
  }

  function applySnap(cx, cy, cw, ch, mons, widgets) {
    var mon = null;
    for (var i = 0; i < mons.length; i++) {
      var m = mons[i];
      if (cx >= m.x && cx < m.x + m.width &&
          cy >= m.y && cy < m.y + m.height) { mon = m; break; }
    }
    if (!mon && mons.length > 0) mon = mons[0];
    if (!mon) {
      // Fallback: mevcut konumu kaydet
      _inv('update_widget_position', { instanceId: IID, x: Math.round(cx), y: Math.round(cy) });
      return;
    }

    var ww = cw || Math.round(window.outerWidth  * (window.devicePixelRatio || 1));
    var wh = ch || Math.round(window.outerHeight * (window.devicePixelRatio || 1));
    var nx = cx, ny = cy;
    var M  = SNAP;

    // Monitor edges snap (fiziksel piksel)
    if (Math.abs(nx - mon.x)                    < M) nx = mon.x;
    if (Math.abs(ny - mon.y)                    < M) ny = mon.y;
    if (Math.abs(nx + ww - (mon.x + mon.width)) < M) nx = mon.x + mon.width  - ww;
    if (Math.abs(ny + wh - (mon.y + mon.height))< M) ny = mon.y + mon.height - wh;
    
    // Monitor center snap
    var mcx = mon.x + Math.round((mon.width  - ww) / 2);
    var mcy = mon.y + Math.round((mon.height - wh) / 2);
    if (Math.abs(nx - mcx) < M) nx = mcx;
    if (Math.abs(ny - mcy) < M) ny = mcy;

    // Widget-to-widget snap
    for (var i = 0; i < widgets.length; i++) {
      var w = widgets[i];
      
      // Horizontal snap 
      if (Math.abs(nx + ww - w.x) < M) nx = w.x - ww;         // Right to Left
      if (Math.abs(nx - (w.x + w.width)) < M) nx = w.x + w.width; // Left to Right
      if (Math.abs(nx - w.x) < M) nx = w.x;                       // Left to Left
      if (Math.abs(nx + ww - (w.x + w.width)) < M) nx = w.x + w.width - ww; // Right to Right

      // Vertical snap
      if (Math.abs(ny + wh - w.y) < M) ny = w.y - wh;         // Bottom to Top
      if (Math.abs(ny - (w.y + w.height)) < M) ny = w.y + w.height; // Top to Bottom
      if (Math.abs(ny - w.y) < M) ny = w.y;                     // Top to Top
      if (Math.abs(ny + wh - (w.y + w.height)) < M) ny = w.y + w.height - wh; // Bottom to Bottom
    }

    nx = Math.round(nx); ny = Math.round(ny);

    // Eğer snap uygulandıysa pencereyi taşı, her durumda kaydet
    _inv('update_widget_position', { instanceId: IID, x: nx, y: ny });
  }

  // ─── Native Context Menu logic ──────────────────────────────────────────
  document.addEventListener('contextmenu', function(e) {
    e.preventDefault();
    e.stopImmediatePropagation();
    _inv('show_context_menu', { instanceId: IID, locked: locked });
    return false;
  }, true);

  // Dinle
  window.__windy_menu_sub = _inv('plugin:event|listen', { event: 'windy://menu-action', target: { kind: 'Any' }, handler: window.__TAURI_INTERNALS__.transformCallback(function(e) {
    if (e.payload && e.payload.instance_id === IID) {
      var act = e.payload.action;
      if (act === 'lock') {
        locked = !locked;
        document.body.style.cursor = locked ? 'default' : '';
        if (window.__windy__ && window.__windy__.settings) {
          window.__windy__.settings.save('__drag_lock', locked);
        }
      } else if (act === 'reload') {
        location.reload();
      } else if (act === 'close') {
        _inv('close_widget', { instanceId: IID });
      } else if (act === 'folder') {
        var wp = window.__WIDGET_PATH__ || '';
        if (wp) _inv('open_widget_folder', { widgetPath: wp });
      }
    }
  })});

})();
"#);
    s
}
