use super::{
    config::WidgetConfig,
    renderer::render_simple_mode,
};
use crate::core::{SettingsDb, WidgetState};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::{error, info, warn};
use base64::Engine;

/// Çalışan bir widget hakkında runtime bilgisi
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningWidget {
    pub id: String,
    pub name: String,
    pub path: String,
    pub version: String,
    pub author: String,
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub layout_scale: f64,
    pub is_pro_mode: bool,
    pub transparency: bool,
    pub hide_on_fullscreen: bool,
}

/// Kurulu bir widgetın metadata özeti (Manager UI için)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledWidget {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub path: String,
    pub preview: Option<String>,
    pub tags: Vec<String>,
    pub is_pro_mode: bool,
    pub enabled: bool,
    pub instance_id: Option<String>,
}

pub struct WidgetManager {
    widgets_dir: PathBuf,
    running: Arc<Mutex<HashMap<String, RunningWidget>>>,
    db: Arc<SettingsDb>,
}

impl WidgetManager {
    pub fn new(data_dir: &PathBuf, db: Arc<SettingsDb>) -> Result<Self> {
        // Hem identifier-bağımsız hem de kullanıcıya açık dizin kullan.
        // Önce %APPDATA%\Windy\widgets\ dene, yoksa data_dir altını kullan.
        let widgets_dir = {
            let preferred = std::env::var("APPDATA")
                .map(|a| std::path::PathBuf::from(a).join("Windy").join("widgets"))
                .unwrap_or_default();
            if !preferred.as_os_str().is_empty() {
                preferred
            } else {
                data_dir.join("widgets")
            }
        };
        std::fs::create_dir_all(&widgets_dir)?;

        Ok(Self {
            widgets_dir,
            running: Arc::new(Mutex::new(HashMap::new())),
            db,
        })
    }

    /// Widget klasöründeki widget.toml'u parse eder
    pub fn load_config(widget_path: &Path) -> Result<WidgetConfig> {
        let toml_path = widget_path.join("widget.toml");
        let content = std::fs::read_to_string(&toml_path)
            .with_context(|| format!("widget.toml not found at {:?}", toml_path))?;
        let config: WidgetConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse widget.toml at {:?}", toml_path))?;
        Ok(config)
    }

    fn normalize_path(path: &Path) -> String {
        if let Ok(abs) = std::fs::canonicalize(path) {
            return abs.to_string_lossy().to_string().replace('\\', "/").to_lowercase();
        }
        path.to_string_lossy().to_string().replace('\\', "/").to_lowercase()
    }

    /// Advanced Mode mu yoksa simple mode mu? index.html varlığına göre karar verilir
    pub fn is_pro_mode(widget_path: &Path) -> bool {
        widget_path.join("index.html").exists()
    }

    /// Widget için HTML içeriği üretir (Advanced Mode → dosya okur, simple → renderer)
    pub fn build_html(widget_path: &Path, config: &WidgetConfig) -> Result<String> {
        if Self::is_pro_mode(widget_path) {
            let html_path = widget_path.join("index.html");
            let html = std::fs::read_to_string(&html_path)?;
            Ok(html)
        } else {
            Ok(render_simple_mode(config))
        }
    }

    /// Tüm kurulu widgetları listeler
    pub fn list_installed(&self) -> Result<Vec<InstalledWidget>> {
        let mut result = Vec::new();
        let running = self.running.lock().unwrap();
        let states = self.db.get_widget_states().unwrap_or_default();

        let entries = std::fs::read_dir(&self.widgets_dir)?;
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let toml_path = path.join("widget.toml");
            if !toml_path.exists() {
                continue;
            }

            match Self::load_config(&path) {
                Ok(config) => {
                    let path_str = Self::normalize_path(&path);
                    let preview = if !config.widget.preview.is_empty() {
                        let p = path.join(&config.widget.preview);
                        if p.exists() {
                            match std::fs::read(&p) {
                                Ok(bytes) => {
                                    let mime = image_mime_type(&p);
                                    let base64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
                                    Some(format!("data:{};base64,{}", mime, base64))
                                }
                                Err(_) => None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    // Bu widget için aktif instance var mı?
                    let instance = running.iter().find(|(_, w)| w.path == path_str);
                    let _state = states.iter().find(|s| s.widget_path == path_str);

                    result.push(InstalledWidget {
                        name: config.widget.name,
                        version: config.widget.version,
                        author: config.widget.author,
                        description: config.widget.description,
                        tags: config.widget.tags,
                        path: path_str,
                        preview,
                        is_pro_mode: Self::is_pro_mode(&path),
                        enabled: instance.is_some(),
                        instance_id: instance.map(|(id, _)| id.clone()),
                    });
                }
                Err(e) => {
                    warn!("Failed to load widget at {:?}: {}", path, e);
                }
            }
        }

        Ok(result)
    }

    /// Çalışan widget listesi
    pub fn list_running(&self) -> Vec<RunningWidget> {
        self.running.lock().unwrap().values().cloned().collect()
    }

    /// Widget'ı kayıt altına alır (Tauri window spawn caller tarafından yapılır)
    pub fn register_running(&self, widget: RunningWidget) {
        info!("Registering widget: {} ({})", widget.name, widget.id);
        let mut running = self.running.lock().unwrap();
        running.insert(widget.id.clone(), widget);
    }

    pub fn unregister_running(&self, id: &str) {
        let mut running = self.running.lock().unwrap();
        running.remove(id);
    }

    pub fn get_running(&self, id: &str) -> Option<RunningWidget> {
        self.running.lock().unwrap().get(id).cloned()
    }

    pub fn update_running_position(&self, id: &str, x: i32, y: i32) {
        let mut running = self.running.lock().unwrap();
        if let Some(w) = running.get_mut(id) {
            w.x = x;
            w.y = y;
        }
    }

    pub fn update_running_size(&self, id: &str, width: u32, height: u32) {
        let mut running = self.running.lock().unwrap();
        if let Some(w) = running.get_mut(id) {
            w.width = width;
            w.height = height;
        }
    }

    pub fn update_running_layout_scale(&self, id: &str, layout_scale: f64) {
        let mut running = self.running.lock().unwrap();
        if let Some(w) = running.get_mut(id) {
            w.layout_scale = layout_scale;
        }
    }

    pub fn update_running_window_prefs(&self, id: &str, transparency: bool, hide_on_fullscreen: bool) {
        let mut running = self.running.lock().unwrap();
        if let Some(w) = running.get_mut(id) {
            w.transparency = transparency;
            w.hide_on_fullscreen = hide_on_fullscreen;
        }
    }

    /// .windy paketini açar ve widgets_dir'e kurar
    pub fn install_package(&self, package_path: &Path) -> Result<String> {
        let file = std::fs::File::open(package_path)?;
        let mut archive = zip::ZipArchive::new(file)?;

        // İlk klasör adını bul (widget klasör ismi)
        let widget_dir_name = {
            let first = archive.by_index(0)?;
            let name = first.name().to_string();
            name.split('/').next().unwrap_or("widget").to_string()
        };

        let dest = self.widgets_dir.join(&widget_dir_name);
        std::fs::create_dir_all(&dest)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let out_path = match file.enclosed_name() {
                Some(p) => {
                    let path_str = p.to_string_lossy().to_string();
                    let parts: Vec<&str> = path_str
                        .split('/')
                        .filter(|s| !s.is_empty())
                        .collect();
                    if parts.is_empty() {
                        continue;
                    }
                    // Packets may include a root folder; normalize extraction into widget destination.
                    let relative = if parts.len() > 1 {
                        PathBuf::from(parts[1..].join("/"))
                    } else {
                        PathBuf::from(parts[0])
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
                std::fs::create_dir_all(&out_path)?;
            } else {
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut out = std::fs::File::create(&out_path)?;
                std::io::copy(&mut file, &mut out)?;
            }
        }

        info!("Installed widget package to {:?}", dest);
        Ok(Self::normalize_path(&dest))
    }

    /// Widget'ı siler
    pub fn uninstall(&self, widget_path: &str) -> Result<()> {
        let target = PathBuf::from(widget_path);
        if !target.exists() {
            return Ok(());
        }

        let target_norm = Self::normalize_path(&target);
        let root_norm = Self::normalize_path(&self.widgets_dir);
        if target_norm.starts_with(&root_norm) {
            std::fs::remove_dir_all(&target)?;
        }
        Ok(())
    }

    pub fn widgets_dir(&self) -> &PathBuf {
        &self.widgets_dir
    }

    /// Tüm widget state'lerini kaydet (uygulama kapanırken)
    pub fn save_all_states(&self) {
        let _ = self.db.disable_all_widgets();
        let running = self.running.lock().unwrap();
        for (_, w) in running.iter() {
            let state = WidgetState {
                id: w.path.clone(),
                widget_path: w.path.clone(),
                enabled: w.enabled,
                x: ((w.x as f64) / w.layout_scale).round() as i32,
                y: ((w.y as f64) / w.layout_scale).round() as i32,
                width: ((w.width as f64) / w.layout_scale).round().max(1.0) as u32,
                height: ((w.height as f64) / w.layout_scale).round().max(1.0) as u32,
            };
            if let Err(e) = self.db.save_widget_state(&state) {
                error!("Failed to save widget state {}: {}", w.path, e);
            }
        }
    }
}

fn image_mime_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        _ => "image/png",
    }
}
