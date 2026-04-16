<script lang="ts">
  import type { RunningWidget } from '../lib/tauri';
  import { invoke } from '@tauri-apps/api/core';
  import { updateWidgetPosition, updateWidgetSize, closeWidget, showWidget, hideWidget, getWidgetPosition, updateWidgetWindowPrefs, reloadWidgetByPath } from '../lib/tauri';
  import { refreshWidgets } from '../stores/widgets';
  import { settings } from '../stores/settings';

  let { widget, onClose }: { widget: RunningWidget; onClose: () => void } = $props();

  let x      = $state(widget.x);
  let y      = $state(widget.y);
  let w      = $state(widget.width);
  let h      = $state(widget.height);
  let hidden = $state(false);
  let transparency = $state(widget.transparency);
  let hideOnFullscreen = $state(widget.hide_on_fullscreen);
  let saving = $state(false);

  // Sync when a different widget is selected
  $effect(() => {
    x = widget.x;
    y = widget.y;
    w = widget.width;
    h = widget.height;
    transparency = widget.transparency;
    hideOnFullscreen = widget.hide_on_fullscreen;
  });

  // Poll real-time position every 500ms while panel is open
  $effect(() => {
    const id = widget.id;
    let alive = true;
    const poll = async () => {
      if (!alive) return;
      try {
        const pos = await getWidgetPosition(id);
        if (pos && alive) {
          x = pos.x;
          y = pos.y;
          w = pos.width;
          h = pos.height;
        }
      } catch {}
      if (alive) setTimeout(poll, 500);
    };
    poll();
    return () => { alive = false; };
  });

  interface Monitor { x:number; y:number; width:number; height:number; scale_factor:number; }
  let monitors = $state<Monitor[]>([]);

  async function loadMonitors() {
    try {
      monitors = await invoke<Monitor[]>('get_monitors') ?? [];
    } catch { monitors = []; }
  }

  $effect(() => { loadMonitors(); });

  function getPrimaryMonitor(): Monitor {
    if (monitors.length === 0) {
      return { x:0, y:0, width: window.screen.width, height: window.screen.height, scale_factor:1 };
    }
    const mon = monitors.find(m =>
      x >= m.x && x < m.x + m.width &&
      y >= m.y && y < m.y + m.height
    );
    return mon ?? monitors[0];
  }

  async function applyPosition() {
    saving = true;
    try { await updateWidgetPosition(widget.id, Math.round(x), Math.round(y)); }
    finally { saving = false; }
  }

  async function applySize() {
    saving = true;
    try { await updateWidgetSize(widget.id, Math.round(w), Math.round(h)); }
    finally { saving = false; }
  }

  async function toggleHide() {
    hidden = !hidden;
    try {
      if (hidden) await hideWidget(widget.id);
      else        await showWidget(widget.id);
    } catch {
      hidden = !hidden;
    }
  }

  async function snapTo(pos: 'tl'|'tr'|'bl'|'br'|'center'|'tc'|'bc'|'lc'|'rc') {
    const mon = getPrimaryMonitor();
    const M = 16; 

    const positions: Record<string, [number,number]> = {
      tl:     [mon.x + M,                          mon.y + M],
      tc:     [mon.x + Math.round((mon.width-w)/2),mon.y + M],
      tr:     [mon.x + mon.width  - w - M,         mon.y + M],
      lc:     [mon.x + M,                          mon.y + Math.round((mon.height-h)/2)],
      center: [mon.x + Math.round((mon.width-w)/2),mon.y + Math.round((mon.height-h)/2)],
      rc:     [mon.x + mon.width  - w - M,         mon.y + Math.round((mon.height-h)/2)],
      bl:     [mon.x + M,                          mon.y + mon.height - h - M],
      bc:     [mon.x + Math.round((mon.width-w)/2),mon.y + mon.height - h - M],
      br:     [mon.x + mon.width  - w - M,         mon.y + mon.height - h - M],
    };

    [x, y] = positions[pos];
    await updateWidgetPosition(widget.id, Math.round(x), Math.round(y));
  }

  async function handleClose() {
    await closeWidget(widget.id);
    await refreshWidgets();
    onClose();
  }

  async function applyWindowPrefs() {
    saving = true;
    try {
      await updateWidgetWindowPrefs(widget.id, transparency, hideOnFullscreen);
      // transparency değişimi bir sonraki launch/reload'da uygulanır
      await reloadWidgetByPath(widget.path);
      await refreshWidgets();
    } finally {
      saving = false;
    }
  }

  const i18n = {
    tr: {
      position: "Konum (piksel)", X: "X", Y: "Y", snap: "Ekrana Yapıştır", tl: "Sol Üst", tc: "Üst Orta", tr: "Sağ Üst", lc: "Sol Orta", center: "Merkez", rc: "Sağ Orta", bl: "Sol Alt", bc: "Alt Orta", br: "Sağ Alt", size: "Boyut (piksel)", W: "G", H: "Y", opts: "Seçenekler", hide: "Gizle", transparency: "Şeffaf Pencere", hideFs: "Tam Ekranda Gizle", close: "✕ Widgetı Kapat"
    },
    en: {
      position: "Position (px)", X: "X", Y: "Y", snap: "Snap to Edge", tl: "Top Left", tc: "Top Center", tr: "Top Right", lc: "Left Center", center: "Center", rc: "Right Center", bl: "Bottom Left", bc: "Bottom Center", br: "Bottom Right", size: "Size (px)", W: "W", H: "H", opts: "Options", hide: "Hide", transparency: "Transparent Window", hideFs: "Hide On Fullscreen", close: "✕ Close Widget"
    }
  };
  const t = $derived(i18n[$settings.language === 'tr' ? 'tr' : 'en']);
</script>

<div class="panel">
  <div class="ph">
    <div>
      <div class="pname">{widget.name}</div>
      <div class="pmeta">v{widget.version} · {widget.is_pro_mode ? 'Pro' : 'Simple'}</div>
    </div>
    <button class="px" onclick={onClose}>✕</button>
  </div>

  <!-- Konum -->
  <section class="sec">
    <div class="slbl">{t.position}</div>
    <div class="coord-row">
      <div class="cg"><label class="cl">{t.X}</label><input type="number" class="ci" bind:value={x} onchange={applyPosition}/></div>
      <div class="cg"><label class="cl">{t.Y}</label><input type="number" class="ci" bind:value={y} onchange={applyPosition}/></div>
    </div>

    <!-- 3x3 snap grid -->
    <div class="snap-lbl">{t.snap}</div>
    <div class="snap9">
      <button class="s9" onclick={() => snapTo('tl')}  title={t.tl}>↖</button>
      <button class="s9" onclick={() => snapTo('tc')}  title={t.tc}>↑</button>
      <button class="s9" onclick={() => snapTo('tr')}  title={t.tr}>↗</button>
      <button class="s9" onclick={() => snapTo('lc')}  title={t.lc}>←</button>
      <button class="s9 center" onclick={() => snapTo('center')} title={t.center}>⊕</button>
      <button class="s9" onclick={() => snapTo('rc')}  title={t.rc}>→</button>
      <button class="s9" onclick={() => snapTo('bl')}  title={t.bl}>↙</button>
      <button class="s9" onclick={() => snapTo('bc')}  title={t.bc}>↓</button>
      <button class="s9" onclick={() => snapTo('br')}  title={t.br}>↘</button>
    </div>

    {#if monitors.length > 0}
      <div class="mon-info">{monitors[0].width}×{monitors[0].height} · ×{monitors[0].scale_factor} DPI</div>
    {/if}
  </section>

  <!-- Boyut -->
  <section class="sec">
    <div class="slbl">{t.size}</div>
    <div class="coord-row">
      <div class="cg"><label class="cl">{t.W}</label><input type="number" min="50" class="ci" bind:value={w} onchange={applySize}/></div>
      <div class="cg"><label class="cl">{t.H}</label><input type="number" min="30" class="ci" bind:value={h} onchange={applySize}/></div>
    </div>
  </section>

  <!-- Seçenekler -->
  <section class="sec">
    <div class="slbl">{t.opts}</div>
    <div class="opts">
      <label class="opt-card">
        <div class="opt-text"><span class="opt-title">{t.hide}</span></div>
        <span class="switch">
          <input type="checkbox" bind:checked={hidden} onchange={async () => {
            try {
              if (hidden) await hideWidget(widget.id);
              else await showWidget(widget.id);
            } catch {
              hidden = !hidden;
            }
          }}/>
          <span class="slider"></span>
        </span>
      </label>
      <label class="opt-card">
        <div class="opt-text"><span class="opt-title">{t.transparency}</span></div>
        <span class="switch">
          <input type="checkbox" bind:checked={transparency} onchange={applyWindowPrefs}/>
          <span class="slider"></span>
        </span>
      </label>
      <label class="opt-card">
        <div class="opt-text"><span class="opt-title">{t.hideFs}</span></div>
        <span class="switch">
          <input type="checkbox" bind:checked={hideOnFullscreen} onchange={applyWindowPrefs}/>
          <span class="slider"></span>
        </span>
      </label>
    </div>
  </section>

  <!-- Kapat -->
  <section class="sec" style="border-bottom:none">
    <button class="btn-close-widget" onclick={handleClose}>{t.close}</button>
  </section>

  {#if saving}<div class="saving"></div>{/if}
</div>

<style>
  .panel{width:220px;background:var(--bg-card);border-left:1px solid var(--border);display:flex;flex-direction:column;flex-shrink:0;overflow-y:auto;position:relative;}
  .ph{display:flex;align-items:flex-start;justify-content:space-between;padding:13px 13px 9px;border-bottom:1px solid var(--border-subtle);}
  .pname{font-size:12px;font-weight:600;color:var(--text-primary);}
  .pmeta{font-size:10px;color:var(--text-muted);margin-top:2px;}
  .px{background:none;border:none;color:var(--text-muted);cursor:pointer;font-size:12px;padding:2px 4px;border-radius:4px;}
  .px:hover{color:var(--danger);background:var(--danger-dim);}
  .sec{padding:10px 13px;border-bottom:1px solid var(--border-subtle);display:flex;flex-direction:column;gap:7px;}
  .slbl{font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:.6px;color:var(--text-muted);}
  .coord-row{display:flex;gap:7px;}
  .cg{display:flex;align-items:center;gap:5px;flex:1;}
  .cl{font-size:10px;color:var(--text-muted);width:10px;flex-shrink:0;}
  .ci{flex:1;background:var(--bg-input);border:1px solid var(--border);border-radius:5px;padding:4px 7px;color:var(--text-primary);font-size:12px;font-family:var(--font-mono);outline:none;width:0;}
  .ci:focus{border-color:var(--accent);}
  .snap-lbl{font-size:10px;color:var(--text-muted);}
  .snap9{display:grid;grid-template-columns:repeat(3,1fr);gap:3px;}
  .s9{padding:6px;border:1px solid var(--border);border-radius:5px;background:none;color:var(--text-secondary);cursor:pointer;font-size:14px;transition:all .12s;text-align:center;line-height:1;}
  .s9:hover{background:var(--accent-dim);color:var(--accent);border-color:var(--accent);}
  .s9.center{color:var(--accent);border-color:var(--accent-dim);}
  .mon-info{font-size:9px;color:var(--text-muted);font-family:var(--font-mono);}
  .opts{display:flex;flex-direction:column;gap:7px;}
  .opt-card{
    display:flex;align-items:center;justify-content:space-between;gap:10px;
    border:1px solid var(--border);background:var(--bg-input);
    border-radius:8px;padding:7px 9px;cursor:pointer;transition:all .12s;
  }
  .opt-card:hover{border-color:var(--border-focus);background:var(--bg-card-hover);}
  .opt-text{display:flex;flex-direction:column;gap:1px;}
  .opt-title{font-size:11px;color:var(--text-primary);}
  .switch{position:relative;display:inline-block;width:34px;height:20px;flex-shrink:0;}
  .switch input{opacity:0;width:0;height:0;}
  .slider{
    position:absolute;inset:0;border-radius:999px;background:#44465a;transition:.15s;
    border:1px solid #5a5d74;
  }
  .slider:before{
    content:\"\";position:absolute;left:2px;top:2px;width:14px;height:14px;border-radius:50%;
    background:#cfd2ee;transition:.15s;
  }
  .switch input:checked + .slider{background:var(--accent-dim);border-color:var(--accent);}
  .switch input:checked + .slider:before{transform:translateX(14px);background:var(--accent);}
  .btn-close-widget{padding:7px;border:1px solid var(--danger-dim);border-radius:6px;background:none;color:var(--danger);cursor:pointer;font-size:12px;width:100%;transition:all .12s;}
  .btn-close-widget:hover{background:var(--danger-dim);}
  .saving{position:absolute;top:8px;right:8px;width:6px;height:6px;border-radius:50%;background:var(--accent);animation:blink 1s ease infinite;}
  @keyframes blink{0%,100%{opacity:1}50%{opacity:.2}}
</style>
