import { downloadAndInstallWidget, listInstalledWidgets } from './tauri';
import { refreshWidgets } from '../stores/widgets';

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
  windy_version_min?: string;
  installed?: boolean;
}

interface RegistryData {
  version: string;
  updated_at: string;
  widgets: HubWidget[];
}

let _cache: HubWidget[] | null = null;
let _cacheTime = 0;
const CACHE_MS = 5 * 60 * 1000;

export async function fetchWidgets(force = false): Promise<{ widgets: HubWidget[]; online: boolean }> {
  const now = Date.now();
  if (_cache && !force && now - _cacheTime < CACHE_MS) {
    return { widgets: _cache, online: true };
  }

  try {
    const [res, installed] = await Promise.all([
      fetch(REGISTRY_URL, {
        signal: AbortSignal.timeout(6000),
        cache: 'no-cache',
      }),
      listInstalledWidgets(),
    ]);

    if (!res.ok) throw new Error(`HTTP ${res.status}`);

    const data: RegistryData = await res.json();
    const installedIds = new Set<string>();
    for (const w of installed) {
      const id = w.path.replace(/\\/g, '/').split('/').pop() || '';
      if (id) installedIds.add(id);
    }

    const merged = data.widgets.map((w) => ({
      ...w,
      installed: installedIds.has(w.id),
    }));

    _cache = merged;
    _cacheTime = now;
    return { widgets: merged, online: true };
  } catch {
    _cache = [];
    _cacheTime = now;
    return { widgets: [], online: false };
  }
}

export async function downloadAndInstall(
  widget: HubWidget,
  onProgress?: (pct: number) => void
): Promise<void> {
  if (!widget.download_url) {
    throw new Error('Widget download URL missing');
  }

  onProgress?.(10);
  await downloadAndInstallWidget(widget.download_url, widget.id);
  onProgress?.(100);
  await refreshWidgets();
}

