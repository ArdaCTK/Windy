<script lang="ts">
  import { installedWidgets, runningWidgets, refreshWidgets, toggleWidget, closeAllRunningWidgets } from '../../stores/widgets';
  import { openWidgetFolder, uninstallWidget, getWidgetsDir } from '../../lib/tauri';
  import type { RunningWidget } from '../../lib/tauri';
  import WidgetPanel from '../../components/WidgetPanel.svelte';
  import { settings } from '../../stores/settings';

  let search        = $state('');
  let filter        = $state<'all'|'active'|'simple'|'advanced'>('all');
  let confirmDelete = $state<string|null>(null);
  let selectedRun   = $state<RunningWidget|null>(null);

  const filtered = $derived(
    $installedWidgets.filter(w => {
      const q  = search.toLowerCase();
      const ms = !q || w.name.toLowerCase().includes(q) || w.tags.some(t => t.includes(q));
      const mf = filter==='all'    ? true
               : filter==='active' ? w.enabled
               : filter==='simple' ? !w.is_pro_mode
               : w.is_pro_mode;
      return ms && mf;
    })
  );

  async function openFolder() {
    const dir = await getWidgetsDir();
    await openWidgetFolder(dir);
  }

  async function handleCloseAll() {
    await closeAllRunningWidgets();
    selectedRun = null;
  }

  async function del(path: string) {
    await uninstallWidget(path);
    confirmDelete = null;
    await refreshWidgets();
  }

  async function handleToggle(w: typeof $installedWidgets[0]) {
    const wasEnabled = w.enabled;
    await toggleWidget(w);
    if (wasEnabled && selectedRun?.id === w.instance_id) {
      selectedRun = null;
    }
  }

  function selectWidget(w: typeof $installedWidgets[0]) {
    if (w.instance_id) {
      const run = $runningWidgets.find(r => r.id === w.instance_id);
      selectedRun = run ?? null;
    } else {
      selectedRun = null;
    }
  }

  const tagColors: Record<string,string> = {
    system:'#7c6fcd',clock:'#52e07c',weather:'#4ecdc4',media:'#e0b852',
    network:'#e05252',battery:'#52b5e0',advanced:'#7c6fcd',official:'#f59e0b',
  };
  const tc = (t: string) => tagColors[t] || '#666';

  const i18n = {
    tr: { title: "Widgetlar", search: "Ara…", all: "Tümü", active: "Aktif", folder: "⊡ Klasör", emptyNoWidgets: "Henüz widget yok", emptyNoResults: "Sonuç bulunamadı", openFolder: "Klasörü Aç", statusActive: "Aktif", by: "by", stop: "■ Durdur", start: "▶ Başlat", hint: "Aktif bir widget seçin<br/>konumunu ayarlayın", delTitle: "Widgetı Sil", delP: "Tüm dosyaları kalıcı olarak silinecek.", cancel: "İptal", del: "Sil" },
    en: { title: "Widgets", search: "Search…", all: "All", active: "Active", folder: "⊡ Folder", emptyNoWidgets: "No widgets yet", emptyNoResults: "No results found", openFolder: "Open Folder", statusActive: "Active", by: "by", stop: "■ Stop", start: "▶ Start", hint: "Select an active widget<br/>to adjust its position", delTitle: "Delete Widget", delP: "All files will be permanently deleted.", cancel: "Cancel", del: "Delete" }
  };
  const t = $derived(i18n[$settings.language === 'tr' ? 'tr' : 'en']);
</script>

<div class="page">
  <!-- Toolbar -->
  <div class="toolbar">
    <div class="toolbar-left">
      <h1 class="title">{t.title}</h1>
      <span class="count">{$installedWidgets.length}</span>
    </div>
    <div class="toolbar-right">
      <div class="search-box">
        <span class="si">⌕</span>
        <input type="text" placeholder={t.search} bind:value={search} class="si-input"/>
        {#if search}<button class="si-clear" onclick={()=>search=''}>✕</button>{/if}
      </div>
      <div class="ftabs">
        {#each (['all','active','simple','advanced'] as const) as f}
          <button class="ftab" class:active={filter===f} onclick={()=>filter=f}>
            {f==='all' ? t.all : f==='active' ? t.active : f==='simple' ? 'Simple' : 'Advanced'}
          </button>
        {/each}
      </div>
      <button class="btn-warn" onclick={handleCloseAll}>{$settings.language === 'tr' ? 'Tümünü Kapat' : 'Close All'}</button>
      <button class="btn-g" onclick={openFolder}>{t.folder}</button>
      <button class="btn-g" onclick={refreshWidgets}>↻</button>
    </div>
  </div>

  <div class="body">
    <!-- Sol: Widget kartları -->
    <div class="list-area">
      {#if filtered.length === 0}
        <div class="empty">
          <div class="empty-icon">⊞</div>
          <p>{$installedWidgets.length===0 ? t.emptyNoWidgets : t.emptyNoResults}</p>
          {#if $installedWidgets.length===0}
            <button class="btn-p" onclick={openFolder}>{t.openFolder}</button>
          {/if}
        </div>
      {:else}
        <div class="wgrid">
          {#each filtered as w (w.path)}
            <div
              class="wcard"
              class:active={w.enabled}
              class:selected={selectedRun && w.instance_id === selectedRun.id}
              onclick={() => selectWidget(w)}
              role="button" tabindex="0"
              onkeydown={(e)=>e.key==='Enter'&&selectWidget(w)}
            >
              <!-- Preview -->
              <div class="wcard-img">
                {#if w.preview}
                  <img src={w.preview} alt={w.name}/>
                {:else}
                  <div class="wcard-ph">
                    <span>{w.is_pro_mode ? '⟨/⟩' : '≋'}</span>
                  </div>
                {/if}
                {#if w.enabled}
                  <div class="badge-active">● {t.statusActive}</div>
                {/if}
                <div class="badge-mode" class:advanced={w.is_pro_mode}>{w.is_pro_mode?'Advanced':'Simple'}</div>
              </div>

              <!-- Info -->
              <div class="wcard-body">
                <div class="wcard-name">{w.name}</div>
                <div class="wcard-meta">{t.by} {w.author||'—'} · v{w.version}</div>
                {#if w.description}
                  <div class="wcard-desc">{w.description}</div>
                {/if}
                <div class="tag-row">
                  {#each w.tags.slice(0,3) as tg}
                    <span class="tag" style="color:{tc(tg)};background:{tc(tg)}1a;">{tg}</span>
                  {/each}
                </div>
              </div>

              <!-- Actions -->
              <div class="wcard-foot">
                <button class="btn-toggle" class:on={w.enabled} onclick={(e)=>{e.stopPropagation();handleToggle(w);}}>
                  {w.enabled ? t.stop : t.start}
                </button>
                <button class="btn-icon" onclick={(e)=>{e.stopPropagation();openWidgetFolder(w.path);}}>⊡</button>
                <button class="btn-icon danger" onclick={(e)=>{e.stopPropagation();confirmDelete=w.path;}}>✕</button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Sağ: Widget kontrolü paneli (Rainmeter benzeri) -->
    {#if selectedRun}
      <WidgetPanel
        widget={selectedRun}
        onClose={() => selectedRun = null}
      />
    {:else}
      <div class="panel-hint">
        <span>{@html t.hint}</span>
      </div>
    {/if}
  </div>

  <!-- Delete confirm -->
  {#if confirmDelete}
    <div class="dialog-bg" role="dialog">
      <div class="dialog">
        <h3>{t.delTitle}</h3>
        <p>{t.delP}</p>
        <div class="dialog-btns">
          <button class="btn-g" onclick={()=>confirmDelete=null}>{t.cancel}</button>
          <button class="btn-danger" onclick={()=>del(confirmDelete!)}>{t.del}</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
.page{height:100%;display:flex;flex-direction:column;overflow:hidden;}
.toolbar{display:flex;align-items:center;justify-content:space-between;padding:12px 20px 10px;border-bottom:1px solid var(--border-subtle);flex-shrink:0;gap:10px;}
.toolbar-left{display:flex;align-items:center;gap:8px;}
.title{font-size:15px;font-weight:600;color:var(--text-primary);}
.count{font-size:11px;padding:2px 7px;border-radius:20px;background:var(--bg-card);color:var(--text-muted);border:1px solid var(--border);}
.toolbar-right{display:flex;align-items:center;gap:6px;}
.search-box{display:flex;align-items:center;gap:5px;background:var(--bg-input);border:1px solid var(--border);border-radius:5px;padding:0 8px;height:28px;font-size:13px;color:var(--text-muted);}
.si-input{background:none;border:none;outline:none;color:var(--text-primary);font-size:12px;width:120px;}
.si-input::placeholder{color:var(--text-muted);}
.si-clear{background:none;border:none;color:var(--text-muted);cursor:pointer;font-size:10px;padding:0;}
.ftabs{display:flex;background:var(--bg-card);border:1px solid var(--border);border-radius:5px;overflow:hidden;}
.ftab{padding:4px 9px;font-size:11px;border:none;background:none;color:var(--text-secondary);cursor:pointer;transition:all .12s;}
.ftab.active{background:var(--accent-dim);color:var(--accent);}
.btn-g{padding:4px 9px;font-size:11px;border:1px solid var(--border);border-radius:5px;background:none;color:var(--text-secondary);cursor:pointer;transition:all .12s;}
.btn-g:hover{color:var(--text-primary);border-color:var(--border-focus);}
.btn-warn{padding:4px 9px;font-size:11px;border:1px solid var(--danger-dim);border-radius:5px;background:var(--danger-dim);color:var(--danger);cursor:pointer;transition:all .12s;}
.btn-warn:hover{background:var(--danger);color:#fff;border-color:var(--danger);}
.body{display:flex;flex:1;overflow:hidden;}
.list-area{flex:1;overflow-y:auto;padding:14px 18px;}
.wgrid{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:10px;align-content:start;}
.wcard{background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius-md);overflow:hidden;display:flex;flex-direction:column;cursor:pointer;transition:border-color .15s,transform .15s;}
.wcard:hover{border-color:var(--border-focus);transform:translateY(-1px);}
.wcard.active{border-color:var(--accent);}
.wcard.selected{border-color:var(--accent);box-shadow:0 0 0 2px var(--accent-dim);}
.wcard-img{height:90px;background:var(--bg-surface);position:relative;overflow:hidden;}
.wcard-img img{width:100%;height:100%;object-fit:cover;}
.wcard-ph{display:flex;align-items:center;justify-content:center;height:100%;font-size:22px;color:var(--text-muted);}
.badge-active{position:absolute;top:7px;left:7px;font-size:10px;padding:2px 6px;border-radius:20px;background:#1a2e1a;color:var(--success);border:1px solid var(--success-dim);}
.badge-mode{position:absolute;top:7px;right:7px;font-size:10px;padding:2px 6px;border-radius:20px;background:var(--bg-overlay);color:var(--text-secondary);border:1px solid var(--border);}
.badge-mode.advanced{background:var(--accent-dim);color:var(--accent);border-color:var(--accent-glow);}
.wcard-body{padding:10px 12px;display:flex;flex-direction:column;gap:4px;flex:1;}
.wcard-name{font-size:12px;font-weight:600;color:var(--text-primary);}
.wcard-meta{font-size:10px;color:var(--text-muted);}
.wcard-desc{font-size:11px;color:var(--text-secondary);line-height:1.4;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;}
.tag-row{display:flex;flex-wrap:wrap;gap:3px;}
.tag{font-size:9px;padding:1px 5px;border-radius:20px;font-weight:500;}
.wcard-foot{display:flex;gap:5px;padding:8px 12px;border-top:1px solid var(--border-subtle);}
.btn-toggle{flex:1;padding:4px;font-size:11px;border:1px solid var(--border);border-radius:5px;background:none;color:var(--text-secondary);cursor:pointer;transition:all .12s;font-weight:500;}
.btn-toggle:hover{border-color:var(--accent);color:var(--accent);background:var(--accent-dim);}
.btn-toggle.on{background:var(--accent-dim);color:var(--accent);border-color:var(--accent);}
.btn-toggle.on:hover{background:var(--danger-dim);color:var(--danger);border-color:var(--danger);}
.btn-icon{width:28px;height:28px;display:flex;align-items:center;justify-content:center;border:1px solid var(--border);border-radius:5px;background:none;color:var(--text-muted);cursor:pointer;font-size:12px;transition:all .12s;}
.btn-icon:hover{color:var(--text-primary);background:var(--bg-card-hover);}
.btn-icon.danger:hover{color:var(--danger);background:var(--danger-dim);}
.empty{display:flex;flex-direction:column;align-items:center;justify-content:center;height:280px;gap:10px;color:var(--text-muted);}
.empty-icon{font-size:36px;}
.empty p{font-size:14px;color:var(--text-secondary);}
.btn-p{padding:7px 14px;font-size:12px;border:none;border-radius:5px;background:var(--accent);color:#fff;cursor:pointer;margin-top:6px;}
.panel-hint{width:220px;border-left:1px solid var(--border-subtle);display:flex;align-items:center;justify-content:center;flex-shrink:0;}
.panel-hint span{font-size:12px;color:var(--text-muted);text-align:center;line-height:1.6;padding:20px;}
.dialog-bg{position:fixed;inset:0;background:#00000070;display:flex;align-items:center;justify-content:center;z-index:999;backdrop-filter:blur(4px);}
.dialog{background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius-lg);padding:22px;width:320px;display:flex;flex-direction:column;gap:14px;box-shadow:var(--shadow-lg);}
.dialog h3{font-size:14px;font-weight:600;color:var(--text-primary);}
.dialog p{font-size:12px;color:var(--text-secondary);}
.dialog-btns{display:flex;gap:8px;justify-content:flex-end;}
.btn-danger{padding:6px 14px;font-size:12px;border:none;border-radius:5px;background:var(--danger);color:#fff;cursor:pointer;}
</style>
