mod commands;
mod core;
mod data;
mod system;
mod widget;

use crate::commands::widget_commands::WIDGET_HTML_STORE;
use crate::core::{GlobalSettings, SettingsDb};
use crate::data::DataEngine;
use crate::widget::WidgetManager;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
use std::collections::HashSet;
use tracing::info;

fn wlabel(id: &str) -> String {
    let short = id.replace('-', "");
    let take = short.len().min(12);
    format!("widget_{}", &short[..take])
}

pub struct AppState {
    pub db:             Arc<SettingsDb>,
    pub data_engine:    Arc<DataEngine>,
    pub widget_manager: Arc<WidgetManager>,
    pub settings:       Arc<std::sync::RwLock<GlobalSettings>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter("windy=debug,warn")
        .init();

    tauri::Builder::default()
        // ─── windy-widget:// custom protocol ───────────────────────────
        // Her widget penceresi bu scheme ile açılır.
        // HTML, WIDGET_HTML_STORE global map'inden okunur.
        // Bu sayede Tauri IPC bridge (window.__TAURI_INTERNALS__) doğru çalışır.
        .register_uri_scheme_protocol("windy-widget", |_app, request| {
            // URL: windy-widget://localhost/{window_label}
            let path = request.uri().path()
                .trim_start_matches('/')
                .to_string();

            let html = WIDGET_HTML_STORE.lock().unwrap()
                .get(&path)
                .cloned()
                .unwrap_or_else(|| b"<h1>Widget not found</h1>".to_vec());

            tauri::http::Response::builder()
                .header("Content-Type", "text/html; charset=utf-8")
                .header("Access-Control-Allow-Origin", "*")
                .header("Cache-Control", "no-cache")
                .body(html)
                .unwrap()
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.show();
                let _ = main.set_focus();
            }
        }))
        .setup(|app| {
            let data_dir = app.path().app_data_dir().expect("App data dir not found");
            info!("Data dir: {:?}", data_dir);

            let db = Arc::new(SettingsDb::open(&data_dir).expect("Failed to open database"));
            let settings = db.get_settings().unwrap_or_default();

            let widget_manager = Arc::new(
                WidgetManager::new(&data_dir, Arc::clone(&db))
                    .expect("Failed to init widget manager"),
            );

            let data_engine = Arc::new(DataEngine::new());
            data_engine.start(app.handle().clone(), settings.update_interval_ms);

            // Fullscreen watcher — widget pencerelerini native hide/show ile gizle/göster
            {
                let h = app.handle().clone();
                system::start_fullscreen_watcher(move |fs| {
                    let _ = h.emit("windy://fullscreen", fs);
                    if let Some(state) = h.try_state::<AppState>() {
                        let running = state.widget_manager.list_running();
                        let windows = h.webview_windows();
                        for w in running {
                            if !w.hide_on_fullscreen {
                                continue;
                            }
                            let label = wlabel(&w.id);
                            if let Some(win) = windows.get(&label) {
                                if fs { let _ = win.hide(); }
                                else   { let _ = win.show(); }
                            }
                        }
                    }
                });
            }

            // Hot reload watcher
            {
                let widgets_dir = widget_manager.widgets_dir().clone();
                let h = app.handle().clone();
                if let Ok(reloader) = system::HotReloader::start(widgets_dir, h) {
                    app.manage(reloader);
                }
            }

            app.manage(AppState {
                db:             Arc::clone(&db),
                data_engine:    Arc::clone(&data_engine),
                widget_manager: Arc::clone(&widget_manager),
                settings:       Arc::new(std::sync::RwLock::new(settings)),
            });

            setup_tray(app)?;
            restore_widgets(app.handle().clone(), Arc::clone(&db));

            info!("Windy initialized — widgets dir: {:?}", widget_manager.widgets_dir());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Widget
            commands::list_installed_widgets,
            commands::list_running_widgets,
            commands::launch_widget,
            commands::close_widget,
            commands::close_all_widgets,
            commands::update_widget_position,
            commands::update_widget_size,
            commands::update_widget_window_prefs,
            commands::hide_widget,
            commands::show_widget,
            commands::set_click_through,
            commands::install_widget_package,
            commands::download_and_install_widget,
            commands::uninstall_widget,
            commands::reload_widget_by_path,
            commands::get_widget_config,
            commands::open_widget_folder,
            // Data
            commands::get_system_snapshot,
            commands::get_system_theme,
            commands::get_system_info,
            commands::open_url,
            commands::open_path,
            commands::exec_command,
            commands::show_notification,
            commands::widget_log,
            commands::show_context_menu,
            // Storage
            commands::widget_storage_get,
            commands::widget_storage_set,
            commands::widget_storage_delete,
            commands::widget_storage_keys,
            commands::widget_storage_clear,
            // IPC
            commands::ipc_emit,
            commands::ipc_send,
            // Media
            commands::media_play,
            commands::media_pause,
            commands::media_next,
            commands::media_previous,
            commands::media_set_volume,
            // Settings
            commands::get_settings,
            commands::save_settings,
            commands::get_widgets_dir,
            commands::set_autostart,
            commands::get_monitors,
            commands::get_widget_position,
        ])
        .on_menu_event(|app, event| {
            let id_str = event.id.as_ref();
            if let Some(rest) = id_str.strip_prefix("wmenu_") {
                if let Some(idx) = rest.rfind('_') {
                    let instance_id = &rest[..idx];
                    let action = &rest[idx+1..];
                    let _ = app.emit("windy://menu-action", serde_json::json!({
                        "instance_id": instance_id,
                        "action": action
                    }));
                }
            }
        })
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    if window.label() == "main" {
                        window.hide().unwrap();
                        api.prevent_close();
                    }
                }
                tauri::WindowEvent::Focused(focused) => {
                    // Widgets Disappearing on Desktop Click Fix
                    if !focused && window.label().starts_with("widget_") && !system::is_fullscreen_active() {
                        let win = window.clone();
                        // Delay slightly, then ensure widget is visible
                        tauri::async_runtime::spawn(async move {
                            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                            if !win.is_visible().unwrap_or(false) {
                                let _ = win.show();
                            }
                        });
                    }
                }
                tauri::WindowEvent::Moved(pos) => {
                    let label = window.label().to_string();
                    if !label.starts_with("widget_") { return; }
                    if let Some(state) = window.app_handle().try_state::<AppState>() {
                        // Running widget'ı label'dan bul
                        for w in state.widget_manager.list_running() {
                            let expected = wlabel(&w.id);
                            if expected == label {
                                let layout_scale = window
                                    .current_monitor()
                                    .ok()
                                    .flatten()
                                    .map(|m| {
                                        let size = m.size();
                                        let scale_factor = m.scale_factor().max(1.0);
                                        let logical_width = size.width as f64 / scale_factor;
                                        let logical_height = size.height as f64 / scale_factor;
                                        let scale_x = logical_width / 1920.0;
                                        let scale_y = logical_height / 1080.0;
                                        scale_x.min(scale_y).clamp(0.5, 2.5)
                                    })
                                    .unwrap_or(w.layout_scale);
                                let _ = state.db.save_widget_state(&crate::core::WidgetState {
                                    id: w.path.clone(),
                                    widget_path: w.path,
                                    enabled: true,
                                    x: ((pos.x as f64) / layout_scale).round() as i32,
                                    y: ((pos.y as f64) / layout_scale).round() as i32,
                                    width: ((w.width as f64) / layout_scale).round().max(1.0) as u32,
                                    height: ((w.height as f64) / layout_scale).round().max(1.0) as u32,
                                });
                                state.widget_manager.update_running_layout_scale(&w.id, layout_scale);
                                state.widget_manager.update_running_position(&w.id, pos.x, pos.y);
                                break;
                            }
                        }
                    }
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running windy");
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Windy'yi Aç", true, None::<&str>)?;
    let sep  = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Çıkış",      true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &sep, &quit])?;

    let mut tray = TrayIconBuilder::new();
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.menu(&menu)
        .tooltip("Windy Widget Engine")
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                if let Some(w) = tray.app_handle().get_webview_window("main") {
                    let _ = w.show(); let _ = w.set_focus();
                }
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show(); let _ = w.set_focus();
                }
            }
            "quit" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.widget_manager.save_all_states();
                }
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn restore_widgets(app: AppHandle, db: Arc<SettingsDb>) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        while system::is_fullscreen_active() {
            tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
        }
        let states = db.get_widget_states().unwrap_or_default();
        let mut seen = HashSet::new();
        for s in states.iter().filter(|s| {
            if !s.enabled {
                return false;
            }
            let key = s.widget_path.replace('\\', "/").to_lowercase();
            seen.insert(key)
        }) {
            let _ = app.emit("windy://restore-widget",
                serde_json::json!({ "widget_path": s.widget_path, "x": s.x, "y": s.y, "width": s.width, "height": s.height }));
        }
    });
}
