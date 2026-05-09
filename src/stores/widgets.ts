import { writable, derived } from 'svelte/store';
import type { InstalledWidget, RunningWidget } from '../lib/tauri';
import { listInstalledWidgets, listRunningWidgets, launchWidget, closeWidget, closeAllWidgets } from '../lib/tauri';

export const installedWidgets = writable<InstalledWidget[]>([]);
export const runningWidgets = writable<RunningWidget[]>([]);
export const widgetsLoading = writable(false);
export const widgetsError = writable<string | null>(null);

export async function refreshWidgets() {
  widgetsLoading.set(true);
  widgetsError.set(null);
  try {
    const [installed, running] = await Promise.all([
      listInstalledWidgets(),
      listRunningWidgets(),
    ]);
    installedWidgets.set(installed);
    runningWidgets.set(running);
  } catch (e: any) {
    widgetsError.set(e.toString());
  } finally {
    widgetsLoading.set(false);
  }
}

export async function toggleWidget(widget: InstalledWidget) {
  if (widget.enabled && widget.instance_id) {
    await closeWidget(widget.instance_id);
  } else {
    await launchWidget(widget.path);
  }
  await refreshWidgets();
}

export async function closeAllRunningWidgets() {
  await closeAllWidgets();
  await refreshWidgets();
}
