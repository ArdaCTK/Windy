<script lang="ts">
  import { logEntries, clearLogs, exportLogs } from '../stores/log';
  import { settings } from '../stores/settings';

  let levelFilter = $state<'all' | 'error' | 'warn' | 'info' | 'debug'>('all');
  let search = $state('');
  let autoScroll = $state(true);
  let listRef: HTMLDivElement | null = null;

  const filtered = $derived(
    $logEntries.filter(e => {
      if (levelFilter !== 'all' && e.level !== levelFilter) return false;
      if (search) {
        const q = search.toLowerCase();
        return e.message.toLowerCase().includes(q) || e.widget.toLowerCase().includes(q);
      }
      return true;
    })
  );

  $effect(() => {
    if (autoScroll && listRef && filtered.length > 0) {
      requestAnimationFrame(() => {
        if (listRef) listRef.scrollTop = listRef.scrollHeight;
      });
    }
  });

  function fmtTime(ts: number) {
    const d = new Date(ts);
    return d.toLocaleTimeString('en-GB', { hour12: false }) + '.' + String(d.getMilliseconds()).padStart(3, '0');
  }

  function handleExport() {
    const txt = exportLogs('txt');
    const blob = new Blob([txt], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `windy-logs-${Date.now()}.txt`;
    a.click();
    URL.revokeObjectURL(url);
  }

  const i18n = {
    tr: {
      title: "Widget Logları", all: "Tümü", clear: "Temizle", export: "Dışa Aktar", 
      search: "Log ara…", empty: "Henüz log yok", autoScroll: "Otomatik kaydır",
      count: "kayıt",
    },
    en: {
      title: "Widget Logs", all: "All", clear: "Clear", export: "Export",
      search: "Search logs…", empty: "No logs yet", autoScroll: "Auto scroll",
      count: "entries",
    }
  };
  const t = $derived(i18n[$settings.language === 'tr' ? 'tr' : 'en']);

  const levelColors: Record<string, string> = {
    error: '#e05252',
    warn:  '#e0b852',
    info:  '#52b5e0',
    debug: '#55555f',
  };

  const levelBg: Record<string, string> = {
    error: '#e0525215',
    warn:  '#e0b85215',
    info:  '#52b5e015',
    debug: 'transparent',
  };
</script>

<div class="log-viewer">
  <div class="log-header">
    <div class="log-title-row">
      <span class="log-title">{t.title}</span>
      <span class="log-count">{filtered.length} {t.count}</span>
    </div>
    <div class="log-toolbar">
      <div class="log-filters">
        {#each (['all','error','warn','info','debug'] as const) as lvl}
          <button
            class="log-ftab"
            class:active={levelFilter === lvl}
            style={lvl !== 'all' ? `--lvl-color: ${levelColors[lvl]}` : ''}
            onclick={() => levelFilter = lvl}
          >
            {lvl === 'all' ? t.all : lvl.toUpperCase()}
          </button>
        {/each}
      </div>
      <div class="log-search">
        <input type="text" placeholder={t.search} bind:value={search} class="log-si" />
      </div>
      <label class="log-auto">
        <input type="checkbox" bind:checked={autoScroll} />
        <span>{t.autoScroll}</span>
      </label>
      <button class="log-btn" onclick={handleExport}>{t.export}</button>
      <button class="log-btn danger" onclick={clearLogs}>{t.clear}</button>
    </div>
  </div>

  <div class="log-list" bind:this={listRef}>
    {#if filtered.length === 0}
      <div class="log-empty">{t.empty}</div>
    {:else}
      {#each filtered as entry (entry.id)}
        <div class="log-entry" style="background:{levelBg[entry.level]}">
          <span class="log-time">{fmtTime(entry.timestamp)}</span>
          <span class="log-level" style="color:{levelColors[entry.level]}">{entry.level.toUpperCase().padEnd(5)}</span>
          <span class="log-widget">{entry.widget}</span>
          <span class="log-msg">{entry.message}</span>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .log-viewer { display:flex; flex-direction:column; border:1px solid var(--border); border-radius:var(--radius-md); background:var(--bg-card); overflow:hidden; max-height:360px; }
  .log-header { padding:10px 13px; border-bottom:1px solid var(--border-subtle); display:flex; flex-direction:column; gap:8px; flex-shrink:0; }
  .log-title-row { display:flex; justify-content:space-between; align-items:center; }
  .log-title { font-size:11px; font-weight:600; text-transform:uppercase; letter-spacing:.8px; color:var(--text-muted); }
  .log-count { font-size:10px; color:var(--text-muted); font-family:var(--font-mono); }
  .log-toolbar { display:flex; align-items:center; gap:6px; flex-wrap:wrap; }
  .log-filters { display:flex; background:var(--bg-surface); border:1px solid var(--border); border-radius:5px; overflow:hidden; }
  .log-ftab { padding:3px 7px; font-size:10px; border:none; background:none; color:var(--text-secondary); cursor:pointer; transition:all .12s; font-weight:500; }
  .log-ftab.active { background:var(--accent-dim); color:var(--accent); }
  .log-ftab:not(.active):hover { color:var(--text-primary); }
  .log-search { flex:1; min-width:100px; }
  .log-si { width:100%; background:var(--bg-input); border:1px solid var(--border); border-radius:5px; padding:3px 8px; color:var(--text-primary); font-size:11px; outline:none; }
  .log-si:focus { border-color:var(--accent); }
  .log-si::placeholder { color:var(--text-muted); }
  .log-auto { display:flex; align-items:center; gap:4px; font-size:10px; color:var(--text-muted); cursor:pointer; white-space:nowrap; }
  .log-auto input { accent-color:var(--accent); }
  .log-btn { padding:3px 8px; font-size:10px; border:1px solid var(--border); border-radius:5px; background:none; color:var(--text-secondary); cursor:pointer; transition:all .12s; white-space:nowrap; }
  .log-btn:hover { color:var(--text-primary); border-color:var(--border-focus); }
  .log-btn.danger { color:var(--danger); border-color:var(--danger-dim); }
  .log-btn.danger:hover { background:var(--danger-dim); }
  .log-list { flex:1; overflow-y:auto; font-family:var(--font-mono); font-size:11px; min-height:100px; }
  .log-empty { padding:24px; text-align:center; color:var(--text-muted); font-size:12px; font-family:var(--font-ui); }
  .log-entry { display:flex; gap:8px; padding:3px 10px; border-bottom:1px solid var(--border-subtle); line-height:1.5; align-items:baseline; }
  .log-entry:hover { background:var(--bg-card-hover); }
  .log-time { color:var(--text-muted); flex-shrink:0; font-size:10px; }
  .log-level { flex-shrink:0; font-size:10px; font-weight:600; width:38px; }
  .log-widget { color:var(--text-secondary); flex-shrink:0; max-width:100px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; font-size:10px; }
  .log-msg { color:var(--text-primary); flex:1; word-break:break-all; font-size:10px; }
</style>
