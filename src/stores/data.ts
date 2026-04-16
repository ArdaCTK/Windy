import { writable, derived, get } from 'svelte/store';
import type { SystemSnapshot } from '../lib/tauri';
import { getSystemSnapshot, onDataUpdate } from '../lib/tauri';

// ─── Varsayılan değerler ───────────────────────────────────────────────────
const defaultSnap: SystemSnapshot = {
  cpu:     { usage: 0, usage_int: 0, cores: 0, freq_ghz: 0, temp: null, per_core: [], name: '' },
  ram:     { usage: 0, used_gb: 0, free_gb: 0, total_gb: 0, used_bytes: 0, free_bytes: 0, total_bytes: 0 },
  disks:   { disks: [] },
  network: { down_bytes: 0, up_bytes: 0, down_mb: 0, up_mb: 0, down_kb: 0, up_kb: 0, total_down: 0, total_up: 0 },
  clock:   { time: '00:00', time_seconds: '00:00:00', date: '', date_short: '', day: '', month: '', year: 0, hour: 0, minute: 0, second: 0, unix: 0 },
  battery: { available: false, level: 0, charging: false, time_left: '' },
  gpu:     { available: false, name: '', usage: 0, vram_used_gb: 0, vram_total_gb: 0, temp: null, clock_mhz: 0 },
  sysinfo: { hostname: '', username: '', os_version: '', uptime: '', uptime_secs: 0 },
  media:   { title: '', artist: '', album: '', playing: false, progress: 0, duration_secs: 0, position_secs: 0, thumbnail: null },
  audio:   { volume: 0, muted: false },
};

// ─── Ana store — ham veri, bileşenler direkt buna subscribe etmez ──────────
const _rawData = writable<SystemSnapshot>(defaultSnap);

// ─── Bileşenler bu derived store'ları kullanır (throttled) ────────────────
// Sistem istatistikleri: 1s'de bir render'a izin ver, RAF ile senkronize
let _pendingSnap: SystemSnapshot | null = null;
let _rafPending = false;

// Gerçek store'lar — sadece RAF callback'inde güncellenir
export const cpuData    = writable(_defaultSnap().cpu);
export const ramData    = writable(_defaultSnap().ram);
export const diskData   = writable(_defaultSnap().disks);
export const networkData= writable(_defaultSnap().network);
export const gpuData    = writable(_defaultSnap().gpu);
export const sysInfo    = writable(_defaultSnap().sysinfo);
export const batteryData= writable(_defaultSnap().battery);

// Saat ayrı — her saniye güncellenir ama sadece string, hafif
export const clockData  = writable(_defaultSnap().clock);

// Uyumluluk için tam snapshot (dashboard dışı bileşenler için)
export const systemData = writable<SystemSnapshot>(defaultSnap);

function _defaultSnap() { return defaultSnap; }

function flushToStores(snap: SystemSnapshot) {
  cpuData.set(snap.cpu);
  ramData.set(snap.ram);
  diskData.set(snap.disks);
  networkData.set(snap.network);
  gpuData.set(snap.gpu);
  sysInfo.set(snap.sysinfo);
  batteryData.set(snap.battery);
  clockData.set(snap.clock);
  if (snap.media) mediaData.set(snap.media);
  systemData.set(snap);
}

function scheduleFlush(snap: SystemSnapshot) {
  _pendingSnap = snap;
  if (!_rafPending) {
    _rafPending = true;
    requestAnimationFrame(() => {
      _rafPending = false;
      if (_pendingSnap) {
        flushToStores(_pendingSnap);
        _pendingSnap = null;
      }
    });
  }
}

let _unlisten: (() => void) | null = null;

export async function startDataStream() {
  if (_unlisten) {
    _unlisten();
    _unlisten = null;
  }
  try {
    const snap = await getSystemSnapshot();
    flushToStores(snap);
  } catch { /* ilk yükleme başarısız olabilir */ }

  const unlisten = await onDataUpdate((snap) => {
    scheduleFlush(snap);
  });
  _unlisten = unlisten;
}

export function stopDataStream() {
  if (_unlisten) { _unlisten(); _unlisten = null; }
}

// ─── Geçmiş veriler (ring buffer) — sadece ihtiyaç duyanlar kullanır ──────
const HIST_LEN = 60;

function makeHistory(store: ReturnType<typeof writable<number>>) {
  const buf: number[] = Array(HIST_LEN).fill(0);
  store.subscribe(v => {
    buf.push(v);
    if (buf.length > HIST_LEN) buf.shift();
  });
  return { get: () => [...buf] };
}

// Geçmiş veriye ihtiyaç duyan bileşenler bu fonksiyonları kullanır
export function useCpuHistory()     { return makeBufStore(cpuData); }
export function useRamHistory()     { return makeBufStore(ramData,  (d) => (d as any).usage); }
export function useNetDownHistory() { return makeBufStore(networkData, (d) => (d as any).down_mb); }

function makeBufStore(
  source: ReturnType<typeof writable>,
  extractor?: (v: any) => number
) {
  const buf = writable<number[]>(Array(HIST_LEN).fill(0));
  let arr: number[] = Array(HIST_LEN).fill(0);
  source.subscribe((v: any) => {
    const val = extractor ? extractor(v) : (typeof v === 'number' ? v : v?.usage ?? 0);
    arr = [...arr.slice(-(HIST_LEN - 1)), val];
    buf.set(arr);
  });
  return buf;
}

// Media store - media widget ve lyrics için
export const mediaData = writable(defaultSnap.media);
