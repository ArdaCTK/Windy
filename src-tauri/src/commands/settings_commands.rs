use crate::core::GlobalSettings;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<GlobalSettings, String> {
    state.db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_settings(
    settings: GlobalSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.db.save_settings(&settings).map_err(|e| e.to_string())?;
    state.data_engine.set_interval_ms(settings.update_interval_ms);
    if let Ok(mut live) = state.settings.write() {
        *live = settings;
    }
    Ok(())
}

/// Widgets klasör yolunu döner
#[tauri::command]
pub async fn get_widgets_dir(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state
        .widget_manager
        .widgets_dir()
        .to_string_lossy()
        .to_string())
}

/// Windows autostart kayıt defteri kaydı
#[tauri::command]
pub async fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy();

        if enabled {
            Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v", "Windy",
                    "/t", "REG_SZ",
                    "/d", &format!("\"{}\"", exe_str),
                    "/f",
                ])
                .output()
                .map_err(|e| e.to_string())?;
        } else {
            Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v", "Windy",
                    "/f",
                ])
                .output()
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
