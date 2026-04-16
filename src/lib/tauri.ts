import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// ─── Types ──────────────────────────────────────────────────────────────────

export interface InstalledWidget {
  name: string;
  version: string;
  author: string;
  description: string;
  path: string;
  preview: string | null;
  tags: string[];
  is_pro_mode: boolean;
  enabled: boolean;
  instance_id: string | null;
}

export interface RunningWidget {
  id: string;
  name: string;
  path: string;
  version: string;
  author: string;
  enabled: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  is_pro_mode: boolean;
  transparency: boolean;
  hide_on_fullscreen: boolean;
}

export interface GlobalSettings {
  hide_on_fullscreen: boolean;
  autostart: boolean;
  update_interval_ms: number;
  tray_icon: boolean;
  theme: string;
  language: string;
}

export interface SystemSnapshot {
  cpu: {
    usage: number; usage_int: number; cores: number;
    freq_ghz: number; temp: number | null; per_core: number[]; name: string;
  };
  ram: {
    usage: number; used_gb: number; free_gb: number; total_gb: number;
    used_bytes: number; free_bytes: number; total_bytes: number;
  };
  disks: { disks: Array<{ name: string; usage: number; used_gb: number; free_gb: number; total_gb: number; read_mb: number; write_mb: number; }> };
  network: { down_bytes: number; up_bytes: number; down_mb: number; up_mb: number; down_kb: number; up_kb: number; total_down: number; total_up: number; };
  clock: { time: string; time_seconds: string; date: string; date_short: string; day: string; month: string; year: number; hour: number; minute: number; second: number; unix: number; };
  battery: { available: boolean; level: number; charging: boolean; time_left: string; };
  gpu: { available: boolean; name: string; usage: number; vram_used_gb: number; vram_total_gb: number; temp: number | null; clock_mhz: number; };
  media: { title: string; artist: string; album: string; playing: boolean; progress: number; duration_secs: number; position_secs: number; thumbnail: string | null; };
  audio: { volume: number; muted: boolean; };
  sysinfo: { hostname: string; username: string; os_version: string; uptime: string; uptime_secs: number; };
}

export interface MonitorInfo {
  x: number; y: number;
  width: number; height: number;
  scale_factor: number;
  logical_width: number;
  logical_height: number;
  name: string;
}

export interface MarketplaceMetric {
  widget_id: string;
  download_count: number;
  rating_total: number;
  rating_count: number;
}

// ─── Widget Commands ────────────────────────────────────────────────────────

export const listInstalledWidgets = () =>
  invoke<InstalledWidget[]>('list_installed_widgets');

export const listRunningWidgets = () =>
  invoke<RunningWidget[]>('list_running_widgets');

export const launchWidget = (widgetPath: string) =>
  invoke<string>('launch_widget', { widgetPath });

export const closeWidget = (instanceId: string) =>
  invoke<void>('close_widget', { instanceId });

export const updateWidgetPosition = (instanceId: string, x: number, y: number) =>
  invoke<void>('update_widget_position', { instanceId, x, y });

export const updateWidgetSize = (instanceId: string, width: number, height: number) =>
  invoke<void>('update_widget_size', { instanceId, width, height });

export const updateWidgetWindowPrefs = (
  instanceId: string,
  transparency: boolean,
  hideOnFullscreen: boolean
) =>
  invoke<void>('update_widget_window_prefs', { instanceId, transparency, hideOnFullscreen });

export const hideWidget = (instanceId: string) =>
  invoke<void>('hide_widget', { instanceId });

export const showWidget = (instanceId: string) =>
  invoke<void>('show_widget', { instanceId });

export const installWidgetPackage = (packagePath: string) =>
  invoke<string>('install_widget_package', { packagePath });

export const downloadAndInstallWidget = (downloadUrl: string, widgetId: string) =>
  invoke<string>('download_and_install_widget', { downloadUrl, widgetId });

export const listMarketplaceMetrics = () =>
  invoke<MarketplaceMetric[]>('list_marketplace_metrics');

export const rateWidget = (widgetId: string, rating: number) =>
  invoke<void>('rate_widget', { widgetId, rating });

export const reloadWidgetByPath = (widgetPath: string) =>
  invoke<void>('reload_widget_by_path', { widgetPath });

export const uninstallWidget = (widgetPath: string) =>
  invoke<void>('uninstall_widget', { widgetPath });

export const openWidgetFolder = (widgetPath: string) =>
  invoke<void>('open_widget_folder', { widgetPath });

export const getWidgetsDir = () =>
  invoke<string>('get_widgets_dir');

// ─── Monitor / Position ─────────────────────────────────────────────────────

export const getMonitors = () =>
  invoke<MonitorInfo[]>('get_monitors');

export const getWidgetPosition = (instanceId: string) =>
  invoke<{ x: number; y: number; width: number; height: number; scale_factor: number }>(
    'get_widget_position', { instanceId }
  );

// ─── Data Commands ──────────────────────────────────────────────────────────

export const getSystemSnapshot = () =>
  invoke<SystemSnapshot>('get_system_snapshot');

export const getSystemTheme = () =>
  invoke<'light' | 'dark'>('get_system_theme');

// ─── Settings Commands ──────────────────────────────────────────────────────

export const getSettings = () =>
  invoke<GlobalSettings>('get_settings');

export const saveSettings = (settings: GlobalSettings) =>
  invoke<void>('save_settings', { settings });

// ─── Events ────────────────────────────────────────────────────────────────

export const onDataUpdate = (callback: (snap: SystemSnapshot) => void) =>
  listen<SystemSnapshot>('windy://data-update', (e) => callback(e.payload));

export const onRestoreWidget = (
  callback: (data: { widget_path: string; x: number; y: number; width?: number; height?: number }) => void
) =>
  listen<{ widget_path: string; x: number; y: number; width?: number; height?: number }>(
    'windy://restore-widget', (e) => callback(e.payload)
  );

export const onHotReload = (callback: (data: { widget_dir: string }) => void) =>
  listen<{ widget_dir: string }>('windy://hot-reload', (e) => callback(e.payload));
