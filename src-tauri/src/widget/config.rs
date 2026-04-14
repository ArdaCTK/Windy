use serde::{Deserialize, Serialize};

// ─── Top-level widget.toml ──────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub widget: WidgetMeta,
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub theme: ThemeConfig,
    #[serde(default)]
    pub update: UpdateConfig,
    #[serde(default)]
    pub performance: PerformanceConfig,
    #[serde(default)]
    pub data: DataConfig,
    #[serde(default)]
    pub components: Vec<Component>,
}

// ─── [widget] ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetMeta {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub preview: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

// ─── [window] ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default = "default_x")]
    pub x: i32,
    #[serde(default = "default_y")]
    pub y: i32,
    #[serde(default = "default_anchor")]
    pub anchor: String,
    #[serde(default = "default_true")]
    pub transparency: bool,
    #[serde(default)]
    pub click_through: bool,
    #[serde(default)]
    pub always_on_top: bool,
    #[serde(default = "default_true")]
    pub hide_on_fullscreen: bool,
    #[serde(default = "default_true")]
    pub show_in_taskbar: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: default_width(),
            height: default_height(),
            x: default_x(),
            y: default_y(),
            anchor: default_anchor(),
            transparency: true,
            click_through: false,
            always_on_top: false,
            hide_on_fullscreen: true,
            show_in_taskbar: false,
        }
    }
}

fn default_width() -> u32 { 200 }
fn default_height() -> u32 { 150 }
fn default_x() -> i32 { 100 }
fn default_y() -> i32 { 100 }
fn default_anchor() -> String { "top-left".to_string() }
fn default_true() -> bool { true }

// ─── [theme] ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    #[serde(default = "default_bg")]
    pub background: String,
    #[serde(default = "default_border")]
    pub border: String,
    #[serde(default = "default_border_radius")]
    pub border_radius: u32,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_font_color")]
    pub font_color: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            background: default_bg(),
            border: default_border(),
            border_radius: default_border_radius(),
            accent: default_accent(),
            font_family: default_font_family(),
            font_color: default_font_color(),
        }
    }
}

fn default_bg() -> String { "#1a1a2e90".to_string() }
fn default_border() -> String { "#ffffff15".to_string() }
fn default_border_radius() -> u32 { 12 }
fn default_accent() -> String { "#7c6fcd".to_string() }
fn default_font_family() -> String { "Segoe UI".to_string() }
fn default_font_color() -> String { "#ffffffcc".to_string() }

// ─── [update] ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
    #[serde(default = "default_interval")]
    pub interval: u64,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self { interval: default_interval() }
    }
}

fn default_interval() -> u64 { 1000 }

// ─── [performance] ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    #[serde(default = "default_thread")]
    pub render_thread: String,
    #[serde(default = "default_priority")]
    pub update_priority: String,
    #[serde(default)]
    pub allow_exec: bool,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            render_thread: default_thread(),
            update_priority: default_priority(),
            allow_exec: false,
        }
    }
}

fn default_thread() -> String { "auto".to_string() }
fn default_priority() -> String { "normal".to_string() }

// ─── [data] ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DataConfig {
    #[serde(default)]
    pub sources: Vec<String>,
    /// Harici HTTP endpoint'leri (key → url)
    #[serde(default)]
    pub http: Vec<HttpEndpoint>,
    /// Language for localized data (e.g., "en", "tr", "de")
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String { "en".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpEndpoint {
    pub id: String,
    pub url: String,
    #[serde(default = "default_http_interval")]
    pub interval: u64,
    #[serde(default)]
    pub headers: std::collections::HashMap<String, String>,
}

fn default_http_interval() -> u64 { 30000 }

// ─── [[components]] ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Component {
    Text(TextComponent),
    Bar(BarComponent),
    Circle(CircleComponent),
    Image(ImageComponent),
    Shape(ShapeComponent),
    Graph(GraphComponent),
    Clock(ClockComponent),
    Icon(IconComponent),
}

// ─── Ortak alanlar ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseComponent {
    #[serde(default)]
    pub id: String,
    pub x: Option<serde_json::Value>,  // i32 veya "right-16" gibi string
    pub y: Option<serde_json::Value>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub z_index: i32,
}

// ─── Text ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub value: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default)]
    pub font_weight: String,
    #[serde(default)]
    pub font_family: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub align: String,
    #[serde(default)]
    pub letter_spacing: f32,
    #[serde(default)]
    pub opacity: Option<f32>,
    #[serde(default)]
    pub max_width: Option<u32>,
}

fn default_font_size() -> f32 { 12.0 }

// ─── Bar ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub value: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "default_max")]
    pub max: f32,
    #[serde(default = "default_bar_width")]
    pub width: u32,
    #[serde(default = "default_bar_height")]
    pub height: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub background_color: String,
    #[serde(default)]
    pub border_radius: u32,
    #[serde(default)]
    pub vertical: bool,
    #[serde(default)]
    pub flip: bool,
}

fn default_max() -> f32 { 100.0 }
fn default_bar_width() -> u32 { 100 }
fn default_bar_height() -> u32 { 6 }

// ─── Circle ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircleComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub value: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "default_max")]
    pub max: f32,
    #[serde(default = "default_radius")]
    pub radius: u32,
    #[serde(default = "default_stroke")]
    pub stroke_width: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub background_color: String,
    #[serde(default)]
    pub start_angle: f32,
    #[serde(default = "default_circle_sweep")]
    pub sweep: f32,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default)]
    pub font_color: String,
}

fn default_radius() -> u32 { 40 }
fn default_stroke() -> u32 { 6 }
fn default_circle_sweep() -> f32 { 360.0 }

// ─── Image ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub src: String,
    #[serde(default = "default_img_w")]
    pub width: u32,
    #[serde(default = "default_img_h")]
    pub height: u32,
    #[serde(default)]
    pub border_radius: u32,
    #[serde(default)]
    pub opacity: Option<f32>,
    #[serde(default)]
    pub object_fit: String,
}

fn default_img_w() -> u32 { 100 }
fn default_img_h() -> u32 { 100 }

// ─── Shape ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub shape: String,    // rectangle | circle | line | ellipse
    pub width: Option<u32>,
    pub height: Option<u32>,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub border: String,
    #[serde(default)]
    pub border_width: u32,
    #[serde(default)]
    pub border_radius: u32,
    #[serde(default)]
    pub opacity: Option<f32>,
}

// ─── Graph ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub value: String,
    #[serde(default)]
    pub min: f32,
    #[serde(default = "default_max")]
    pub max: f32,
    #[serde(default = "default_graph_width")]
    pub width: u32,
    #[serde(default = "default_graph_height")]
    pub height: u32,
    #[serde(default = "default_history")]
    pub history: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub fill_color: String,
    #[serde(default)]
    pub background_color: String,
    #[serde(default = "default_stroke")]
    pub line_width: u32,
}

fn default_graph_width() -> u32 { 150 }
fn default_graph_height() -> u32 { 40 }
fn default_history() -> u32 { 60 }

// ─── Clock ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClockComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    #[serde(default = "default_clock_size")]
    pub size: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub face_color: String,
    #[serde(default)]
    pub hand_color: String,
    #[serde(default = "default_true")]
    pub show_seconds: bool,
}

fn default_clock_size() -> u32 { 80 }

// ─── Icon ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconComponent {
    #[serde(flatten)]
    pub base: BaseComponent,
    pub src: String,
    #[serde(default = "default_icon_size")]
    pub size: u32,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub opacity: Option<f32>,
}

fn default_icon_size() -> u32 { 24 }
