/**
 * Windy Marketplace — GitHub Registry
 * Widget listesi GitHub raw URL'den çekilir.
 * Supabase gerektirmez, tamamen ücretsiz.
 *
 * Registry repo: https://github.com/YOUR_USERNAME/windy-hub
 * Ayarlamak için REGISTRY_URL sabitini güncelleyin.
 */

import { installWidgetPackage } from './tauri';
import { refreshWidgets } from '../stores/widgets';

// ─── Ayarlanacak tek değer ────────────────────────────────────────────────
// GitHub reponuzu oluşturduktan sonra aşağıdaki URL'yi güncelleyin:
// "https://raw.githubusercontent.com/YOUR_USERNAME/windy-hub/main/registry.json"
export const REGISTRY_URL =
  'https://raw.githubusercontent.com/ArdaCTK/WindyHub/main/registry.json';

export interface HubWidget {
  id: string;
  name: string;
  slug: string;
  author: string;
  description: string;
  version: string;
  tags: string[];
  category: string;
  preview_url: string;
  download_url: string;
  download_count: number;
  rating: number;
  rating_count: number;
  windy_version_min?: string;
}

interface RegistryData {
  version: string;
  updated_at: string;
  widgets: HubWidget[];
}

// ─── Offline fallback ─────────────────────────────────────────────────────
const FALLBACK: HubWidget[] = [
  {
    id: 'catppuccin-clock', name: 'Catppuccin Clock', slug: 'catppuccin-clock',
    author: 'windy-team', description: 'Analog + dijital saat, Catppuccin Mocha.',
    version: '1.0.0', tags: ['clock', 'catppuccin', 'official'], category: 'clock',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-system', name: 'Catppuccin System', slug: 'catppuccin-system',
    author: 'windy-team', description: 'CPU, RAM, Disk, Ağ monitörü — Catppuccin.',
    version: '1.0.0', tags: ['system', 'cpu', 'ram', 'catppuccin', 'official'], category: 'system',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-lyrics', name: 'Catppuccin Lyrics', slug: 'catppuccin-lyrics',
    author: 'windy-team', description: 'LRCLib API ile senkronize şarkı sözleri.',
    version: '1.0.0', tags: ['lyrics', 'media', 'catppuccin', 'pro', 'official'], category: 'media',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-media', name: 'Catppuccin Media', slug: 'catppuccin-media',
    author: 'windy-team', description: 'Now Playing — albüm kapağı, kontroller.',
    version: '1.0.0', tags: ['media', 'music', 'catppuccin', 'official'], category: 'media',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-weather', name: 'Catppuccin Weather Pro', slug: 'catppuccin-weather',
    author: 'windy-team', description: '7 günlük tahmin grafiği — Open-Meteo.',
    version: '1.0.0', tags: ['weather', 'chart', 'catppuccin', 'pro', 'official'], category: 'weather',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-pomodoro', name: 'Catppuccin Pomodoro', slug: 'catppuccin-pomodoro',
    author: 'windy-team', description: 'Pomodoro — istatistikler, bildirim, streak.',
    version: '1.0.0', tags: ['pomodoro', 'productivity', 'catppuccin', 'official'], category: 'productivity',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-visualizer', name: 'Catppuccin Visualizer', slug: 'catppuccin-visualizer',
    author: 'windy-team', description: 'Web Audio API ses görselleştirici.',
    version: '1.0.0', tags: ['visualizer', 'audio', 'catppuccin', 'pro', 'official'], category: 'custom',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-todo', name: 'Catppuccin Todo', slug: 'catppuccin-todo',
    author: 'windy-team', description: 'Yapılacaklar — öncelik, filtre, kalıcı.',
    version: '1.0.0', tags: ['todo', 'productivity', 'catppuccin', 'official'], category: 'productivity',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
  {
    id: 'catppuccin-launcher', name: 'Catppuccin Launcher', slug: 'catppuccin-launcher',
    author: 'windy-team', description: 'App + site kısayolları, sürükle-bırak.',
    version: '1.0.0', tags: ['launcher', 'apps', 'catppuccin', 'official'], category: 'custom',
    preview_url: '', download_url: '', download_count: 0, rating: 5, rating_count: 1
  },
];

// ─── Cache ────────────────────────────────────────────────────────────────
let _cache: HubWidget[] | null = null;
let _cacheTime = 0;
const CACHE_MS = 10 * 60 * 1000; // 10 dakika

export async function fetchWidgets(force = false): Promise<{ widgets: HubWidget[]; online: boolean }> {
  const now = Date.now();
  if (_cache && !force && now - _cacheTime < CACHE_MS) {
    return { widgets: _cache, online: true };
  }

  try {
    const res = await fetch(REGISTRY_URL, {
      signal: AbortSignal.timeout(6000),
      cache: 'no-cache',
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data: RegistryData = await res.json();
    _cache = data.widgets;
    _cacheTime = now;
    return { widgets: data.widgets, online: true };
  } catch {
    _cache = FALLBACK;
    _cacheTime = now;
    return { widgets: FALLBACK, online: false };
  }
}

// ─── Download + Install ───────────────────────────────────────────────────
export async function downloadAndInstall(
  widget: HubWidget,
  onProgress?: (pct: number) => void
): Promise<void> {
  if (!widget.download_url) {
    // Demo / offline widget — simüle et
    for (let i = 0; i <= 100; i += 25) {
      onProgress?.(i);
      await new Promise(r => setTimeout(r, 100));
    }
    return;
  }

  onProgress?.(5);
  const res = await fetch(widget.download_url);
  if (!res.ok) throw new Error(`İndirme başarısız: ${res.status}`);

  const total = Number(res.headers.get('content-length') || 0);
  const reader = res.body!.getReader();
  const chunks: Uint8Array[] = [];
  let received = 0;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    received += value.length;
    if (total > 0) onProgress?.(5 + Math.round(received / total * 85));
  }

  onProgress?.(90);
  const blob = new Blob(chunks);
  const arrBuf = await blob.arrayBuffer();
  const { tempDir } = await import('@tauri-apps/api/path');
  const { writeFile } = await import('@tauri-apps/plugin-fs');
  const tmpPath = (await tempDir()) + `windy_${widget.id}.windy`;
  await writeFile(tmpPath, new Uint8Array(arrBuf));
  onProgress?.(95);
  await installWidgetPackage(tmpPath);
  onProgress?.(100);
  await refreshWidgets();
}
