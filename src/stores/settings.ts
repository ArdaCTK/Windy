import { writable } from 'svelte/store';
import type { GlobalSettings } from '../lib/tauri';
import { getSettings, saveSettings } from '../lib/tauri';

export const settings = writable<GlobalSettings>({
  hide_on_fullscreen: true,
  autostart: false,
  update_interval_ms: 1000,
  tray_icon: true,
  theme: 'dark',
  language: 'tr',
});

export const settingsLoaded = writable(false);

export async function loadSettings() {
  const s = await getSettings();
  settings.set(s);
  settingsLoaded.set(true);
}

export async function persistSettings(s: GlobalSettings) {
  await saveSettings(s);
  settings.set(s);
}
