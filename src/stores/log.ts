import { writable, get } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';

export interface LogEntry {
  id: number;
  timestamp: number;
  level: 'error' | 'warn' | 'info' | 'debug';
  widget: string;
  instanceId: string;
  message: string;
}

let _nextId = 1;
const MAX_LOGS = 2000;

export const logEntries = writable<LogEntry[]>([]);

export function addLog(level: LogEntry['level'], widget: string, instanceId: string, message: string) {
  logEntries.update(entries => {
    const next = [...entries, {
      id: _nextId++,
      timestamp: Date.now(),
      level,
      widget,
      instanceId,
      message,
    }];
    // Keep only the last MAX_LOGS entries
    return next.length > MAX_LOGS ? next.slice(-MAX_LOGS) : next;
  });
}

export function clearLogs() {
  logEntries.set([]);
}

export function exportLogs(format: 'txt' | 'json' = 'txt'): string {
  const entries = get(logEntries);
  if (format === 'json') {
    return JSON.stringify(entries, null, 2);
  }
  return entries.map(e => {
    const time = new Date(e.timestamp).toLocaleTimeString();
    return `[${time}] [${e.level.toUpperCase()}] [${e.widget}] ${e.message}`;
  }).join('\n');
}

// Listen for widget log events from Tauri
let _unlisten: (() => void) | null = null;

export async function startLogListener() {
  if (_unlisten) return;
  const unlisten = await listen<{
    level: string;
    widget: string;
    instance_id: string;
    message: string;
  }>('windy://widget-log', (e) => {
    const p = e.payload;
    const lvl = (['error', 'warn', 'info', 'debug'].includes(p.level) ? p.level : 'debug') as LogEntry['level'];
    addLog(lvl, p.widget, p.instance_id, p.message);
  });
  _unlisten = unlisten;
}

export function stopLogListener() {
  if (_unlisten) { _unlisten(); _unlisten = null; }
}
