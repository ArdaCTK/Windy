use super::types::*;
use anyhow::Result;
use chrono::{Datelike, Local, Timelike};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Networks, RefreshKind, System};
use std::time::{Duration, Instant};

pub struct DataCollector {
    sys:           System,
    disks:         Disks,
    networks:      Networks,
    prev_net_down: u64,
    prev_net_up:   u64,
    last_media:    MediaData,
    last_media_at: Instant,
}

impl DataCollector {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::new()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        );
        Self {
            sys,
            disks:         Disks::new_with_refreshed_list(),
            networks:      Networks::new_with_refreshed_list(),
            prev_net_down: 0,
            prev_net_up:   0,
            last_media:    MediaData::default(),
            last_media_at: Instant::now() - Duration::from_secs(10),
        }
    }

    pub fn collect(&mut self) -> Result<SystemSnapshot> {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.disks.refresh();
        self.networks.refresh();

        Ok(SystemSnapshot {
            cpu:     self.collect_cpu(),
            ram:     self.collect_ram(),
            disks:   self.collect_disks(),
            network: self.collect_network(),
            clock:   self.collect_clock(),
            battery: self.collect_battery(),
            gpu:     self.collect_gpu(),
            media:   self.collect_media(),
            audio:   self.collect_audio(),
            sysinfo: self.collect_sysinfo(),
        })
    }

    fn collect_cpu(&self) -> CpuData {
        let cpus    = self.sys.cpus();
        let usage   = self.sys.global_cpu_usage();
        let freq_ghz = if !cpus.is_empty() { cpus[0].frequency() as f64 / 1000.0 } else { 0.0 };
        let name    = cpus.first().map(|c| c.brand().to_string()).unwrap_or_default();
        let per_core = cpus.iter().map(|c| c.cpu_usage()).collect();
        CpuData {
            usage,
            usage_int: usage as u32,
            cores: cpus.len(),
            freq_ghz,
            temp: None, // Faz 3'te windows-rs ile
            per_core,
            name,
        }
    }

    fn collect_ram(&self) -> RamData {
        let total = self.sys.total_memory();
        let used  = self.sys.used_memory();
        let free  = total.saturating_sub(used);
        let gb    = 1024.0_f64.powi(3);
        RamData {
            usage: if total > 0 { (used as f64 / total as f64 * 100.0) as f32 } else { 0.0 },
            used_gb:    round1(used  as f64 / gb),
            free_gb:    round1(free  as f64 / gb),
            total_gb:   round1(total as f64 / gb),
            used_bytes:  used,
            free_bytes:  free,
            total_bytes: total,
        }
    }

    fn collect_disks(&self) -> DisksData {
        let gb = 1024.0_f64.powi(3);
        let disks = self.disks.list().iter().map(|d| {
            let total = d.total_space();
            let free  = d.available_space();
            let used  = total.saturating_sub(free);
            let name  = d.mount_point().to_string_lossy()
                         .trim_end_matches('\\').to_string();
            DiskData {
                name,
                usage:    if total > 0 { (used as f64 / total as f64 * 100.0) as f32 } else { 0.0 },
                used_gb:  round1(used  as f64 / gb),
                free_gb:  round1(free  as f64 / gb),
                total_gb: round1(total as f64 / gb),
                read_mb:  0.0,
                write_mb: 0.0,
            }
        }).collect();
        DisksData { disks }
    }

    fn collect_network(&mut self) -> NetworkData {
        let (mut td, mut tu) = (0u64, 0u64);
        for (_, d) in self.networks.list() {
            td += d.total_received();
            tu += d.total_transmitted();
        }
        let dd = td.saturating_sub(self.prev_net_down);
        let ud = tu.saturating_sub(self.prev_net_up);
        self.prev_net_down = td;
        self.prev_net_up   = tu;
        let mb = 1_048_576.0_f64;
        NetworkData {
            down_bytes: dd, up_bytes: ud,
            down_mb: round2(dd as f64 / mb),
            up_mb:   round2(ud as f64 / mb),
            down_kb: round1(dd as f64 / 1024.0),
            up_kb:   round1(ud as f64 / 1024.0),
            total_down: td,
            total_up:   tu,
        }
    }

    fn collect_clock(&self) -> ClockData {
        let now = Local::now();
        let days_en   = ["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
        let days_tr   = ["Pazar","Pazartesi","Salı","Çarşamba","Perşembe","Cuma","Cumartesi"];
        let months_en = ["January","February","March","April","May","June",
                         "July","August","September","October","November","December"];
        let months_tr = ["Ocak","Şubat","Mart","Nisan","Mayıs","Haziran",
                         "Temmuz","Ağustos","Eylül","Ekim","Kasım","Aralık"];
        let wi = now.weekday() as usize % 7;
        let mi = (now.month() as usize).saturating_sub(1).min(11);
        
        let day_en = days_en[wi].to_string();
        let day_tr = days_tr[wi].to_string();
        let month_en = months_en[mi].to_string();
        let month_tr = months_tr[mi].to_string();
        let date_en = format!("{} {} {}", now.day(), month_en, now.year());
        let date_tr = format!("{} {} {}", now.day(), month_tr, now.year());
        
        ClockData {
            time:         now.format("%H:%M").to_string(),
            time_seconds: now.format("%H:%M:%S").to_string(),
            date:         date_en.clone(), // Default to English
            date_short:   now.format("%d.%m.%Y").to_string(),
            day:          day_en.clone(), // Default to English
            month:        month_en.clone(), // Default to English
            year:         now.year() as u32,
            hour:         now.hour(),
            minute:       now.minute(),
            second:       now.second(),
            unix:         now.timestamp(),
            // Language-specific fields
            day_en,
            day_tr,
            month_en,
            month_tr,
            date_en,
            date_tr,
        }
    }

    fn collect_battery(&self) -> BatteryData {
        #[cfg(target_os = "windows")]
        {
            use std::mem::MaybeUninit;

            #[repr(C)]
            #[allow(non_snake_case)]
            struct SYSTEM_POWER_STATUS {
                ACLineStatus: u8,
                BatteryFlag: u8,
                BatteryLifePercent: u8,
                SystemStatusFlag: u8,
                BatteryLifeTime: u32,
                BatteryFullLifeTime: u32,
            }

            extern "system" {
                fn GetSystemPowerStatus(lp: *mut SYSTEM_POWER_STATUS) -> i32;
            }

            let mut status = MaybeUninit::<SYSTEM_POWER_STATUS>::uninit();
            let ok = unsafe { GetSystemPowerStatus(status.as_mut_ptr()) };
            if ok != 0 {
                let s = unsafe { status.assume_init() };
                let level = if s.BatteryLifePercent == 255 { 0.0 } else { s.BatteryLifePercent as f32 };
                let charging = s.ACLineStatus == 1;
                let available = s.BatteryFlag != 128 && s.BatteryFlag != 255; // 128=no battery
                let time_left = if s.BatteryLifeTime == u32::MAX || charging {
                    if charging { "Charging".to_string() } else { "N/A".to_string() }
                } else {
                    let m = s.BatteryLifeTime / 60;
                    if m >= 60 { format!("{}s {}d", m/60, m%60) } else { format!("{}d", m) }
                };
                return BatteryData { available, level, charging, time_left };
            }
        }
        BatteryData { available: false, level: 0.0, charging: false, time_left: "N/A".into() }
    }

    fn collect_gpu(&self) -> GpuData {
        // NVML/WMI — Faz 3'te implement edilecek
        // Şimdilik: nvml-wrapper optional feature olarak
        GpuData { available: false, ..Default::default() }
    }

    fn collect_media(&mut self) -> MediaData {
        // SMTC thumbnail okumak pahalı; sık snapshot'ta tekrar okumayı sınırlıyoruz.
        if self.last_media_at.elapsed() < Duration::from_secs(3) {
            return self.last_media.clone();
        }
        let media = super::media_smtc::get_media_info();
        self.last_media = media.clone();
        self.last_media_at = Instant::now();
        media
    }

    fn collect_audio(&self) -> AudioData {
        // WASAPI — Faz 3
        AudioData { volume: 0.0, muted: false }
    }

    fn collect_sysinfo(&self) -> SysInfoData {
        let hostname   = System::host_name().unwrap_or_else(|| "Unknown".into());
        let username   = std::env::var("USERNAME")
                            .or_else(|_| std::env::var("USER"))
                            .unwrap_or_else(|_| "Unknown".into());
        let os_version = System::long_os_version().unwrap_or_else(|| "Unknown".into());
        let uptime_secs = System::uptime();
        let days  = uptime_secs / 86400;
        let hours = (uptime_secs % 86400) / 3600;
        let mins  = (uptime_secs % 3600)  / 60;
        let uptime = if days > 0 { format!("{}d {}h {}m", days, hours, mins) }
                     else if hours > 0 { format!("{}h {}m", hours, mins) }
                     else { format!("{}m", mins) };
        SysInfoData { hostname, username, os_version, uptime, uptime_secs,
                      boot_time: System::boot_time() as i64 }
    }
}

impl Default for DataCollector { fn default() -> Self { Self::new() } }

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
