use serde::{Deserialize, Serialize};

/// CPU veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CpuData {
    pub usage: f32,
    pub usage_int: u32,
    pub cores: usize,
    pub freq_ghz: f64,
    pub temp: Option<f32>,
    pub per_core: Vec<f32>,
    pub name: String,
}

/// RAM veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RamData {
    pub usage: f32,
    pub used_gb: f64,
    pub free_gb: f64,
    pub total_gb: f64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

/// Disk veri paketi (tek sürücü)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiskData {
    pub name: String,
    pub usage: f32,
    pub used_gb: f64,
    pub free_gb: f64,
    pub total_gb: f64,
    pub read_mb: f64,
    pub write_mb: f64,
}

/// Tüm diskler
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisksData {
    pub disks: Vec<DiskData>,
}

/// Ağ veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkData {
    pub down_bytes: u64,
    pub up_bytes: u64,
    pub down_mb: f64,
    pub up_mb: f64,
    pub down_kb: f64,
    pub up_kb: f64,
    pub total_down: u64,
    pub total_up: u64,
}

/// Saat/Tarih veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClockData {
    pub time: String,
    pub time_seconds: String,
    pub date: String,
    pub date_short: String,
    pub day: String,
    pub month: String,
    pub year: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub unix: i64,
    // Language-specific fields
    pub day_en: String,
    pub day_tr: String,
    pub month_en: String,
    pub month_tr: String,
    pub date_en: String,
    pub date_tr: String,
}

/// Batarya veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatteryData {
    pub available: bool,
    pub level: f32,
    pub charging: bool,
    pub time_left: String,
}

/// GPU veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuData {
    pub available: bool,
    pub name: String,
    pub usage: f32,
    pub vram_used_gb: f64,
    pub vram_total_gb: f64,
    pub temp: Option<f32>,
    pub clock_mhz: u32,
}

/// Medya veri paketi (SMTC)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaData {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub progress: f32,
    pub duration_secs: f64,
    pub position_secs: f64,
    pub thumbnail: Option<String>, // base64
}

/// Ses veri paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioData {
    pub volume: f32,
    pub muted: bool,
}

/// Sistem bilgisi paketi
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SysInfoData {
    pub hostname: String,
    pub username: String,
    pub os_version: String,
    pub uptime: String,
    pub uptime_secs: u64,
    pub boot_time: i64,
}

/// Tüm sistem verisi (tüm kaynakların birleşimi, event olarak yayınlanır)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SystemSnapshot {
    pub cpu: CpuData,
    pub ram: RamData,
    pub disks: DisksData,
    pub network: NetworkData,
    pub clock: ClockData,
    pub battery: BatteryData,
    pub gpu: GpuData,
    pub media: MediaData,
    pub audio: AudioData,
    pub sysinfo: SysInfoData,
}
