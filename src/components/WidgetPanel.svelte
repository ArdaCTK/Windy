<script lang="ts">
  import type { RunningWidget } from "../lib/tauri";
  import { invoke } from "@tauri-apps/api/core";
  import {
    updateWidgetPosition,
    closeWidget,
    showWidget,
    hideWidget,
    getWidgetPosition,
    updateWidgetWindowPrefs,
  } from "../lib/tauri";
  import { refreshWidgets } from "../stores/widgets";
  import { runningWidgets } from "../stores/widgets";
  import { settings } from "../stores/settings";

  let { widget, onClose }: { widget: RunningWidget; onClose: () => void } =
    $props();

  let x = $state(widget.x);
  let y = $state(widget.y);
  let w = $state(widget.width);
  let h = $state(widget.height);

  let xInput = $state(String(widget.x));
  let yInput = $state(String(widget.y));
  let editingX = $state(false);
  let editingY = $state(false);

  let hidden = $state(false);
  let transparency = $state(widget.transparency);
  let hideOnFullscreen = $state(widget.hide_on_fullscreen);
  let saving = $state(false);
  let gridStep = $state(20);
  let layoutGap = $state(12);

  $effect(() => {
    x = widget.x;
    y = widget.y;
    w = widget.width;
    h = widget.height;
    transparency = widget.transparency;
    hideOnFullscreen = widget.hide_on_fullscreen;

    if (!editingX) xInput = String(widget.x);
    if (!editingY) yInput = String(widget.y);
  });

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

          if (!editingX) xInput = String(pos.x);
          if (!editingY) yInput = String(pos.y);
        }
      } catch {}
      if (alive) setTimeout(poll, 500);
    };

    poll();
    return () => {
      alive = false;
    };
  });

  interface Monitor {
    x: number;
    y: number;
    width: number;
    height: number;
    scale_factor: number;
  }
  let monitors = $state<Monitor[]>([]);

  async function loadMonitors() {
    try {
      monitors = (await invoke<Monitor[]>("get_monitors")) ?? [];
    } catch {
      monitors = [];
    }
  }

  $effect(() => {
    loadMonitors();
  });

  function getPrimaryMonitor(): Monitor {
    if (monitors.length === 0) {
      return {
        x: 0,
        y: 0,
        width: window.screen.width,
        height: window.screen.height,
        scale_factor: 1,
      };
    }
    const mon = monitors.find(
      (m) => x >= m.x && x < m.x + m.width && y >= m.y && y < m.y + m.height,
    );
    return mon ?? monitors[0];
  }

  async function applyPositionFromInputs() {
    const parsedX = Number.parseInt(xInput, 10);
    const parsedY = Number.parseInt(yInput, 10);
    if (!Number.isFinite(parsedX) || !Number.isFinite(parsedY)) {
      xInput = String(x);
      yInput = String(y);
      return;
    }

    x = parsedX;
    y = parsedY;

    saving = true;
    try {
      await updateWidgetPosition(widget.id, Math.round(x), Math.round(y));
    } finally {
      saving = false;
    }
  }

  async function nudge(dx: number, dy: number) {
    x = Math.round(x + dx);
    y = Math.round(y + dy);
    xInput = String(x);
    yInput = String(y);

    saving = true;
    try {
      await updateWidgetPosition(widget.id, x, y);
    } finally {
      saving = false;
    }
  }

  async function snapTo(
    pos: "tl" | "tr" | "bl" | "br" | "center" | "tc" | "bc" | "lc" | "rc",
  ) {
    const mon = getPrimaryMonitor();
    const margin = 16;

    const positions: Record<string, [number, number]> = {
      tl: [mon.x + margin, mon.y + margin],
      tc: [mon.x + Math.round((mon.width - w) / 2), mon.y + margin],
      tr: [mon.x + mon.width - w - margin, mon.y + margin],
      lc: [mon.x + margin, mon.y + Math.round((mon.height - h) / 2)],
      center: [
        mon.x + Math.round((mon.width - w) / 2),
        mon.y + Math.round((mon.height - h) / 2),
      ],
      rc: [
        mon.x + mon.width - w - margin,
        mon.y + Math.round((mon.height - h) / 2),
      ],
      bl: [mon.x + margin, mon.y + mon.height - h - margin],
      bc: [
        mon.x + Math.round((mon.width - w) / 2),
        mon.y + mon.height - h - margin,
      ],
      br: [mon.x + mon.width - w - margin, mon.y + mon.height - h - margin],
    };

    [x, y] = positions[pos];
    xInput = String(x);
    yInput = String(y);

    await updateWidgetPosition(widget.id, x, y);
  }

  async function snapCurrentToGrid() {
    const step = Math.max(4, gridStep);
    x = Math.round(x / step) * step;
    y = Math.round(y / step) * step;
    xInput = String(x);
    yInput = String(y);

    saving = true;
    try {
      await updateWidgetPosition(widget.id, x, y);
      await refreshWidgets();
    } finally {
      saving = false;
    }
  }

  async function arrangeActiveWidgets() {
    const mon = getPrimaryMonitor();
    const gap = Math.max(0, layoutGap);
    const active = [...$runningWidgets].sort((a, b) => (a.y - b.y) || (a.x - b.x));
    if (active.length === 0) return;

    saving = true;
    try {
      const rects = await Promise.all(
        active.map(async (run) => {
          try {
            const pos = await getWidgetPosition(run.id);
            return { run, width: pos.width || run.width, height: pos.height || run.height };
          } catch {
            return { run, width: run.width, height: run.height };
          }
        }),
      );

      let cursorX = mon.x + gap;
      let cursorY = mon.y + gap;
      let rowH = 0;

      for (const item of rects) {
        if (cursorX > mon.x + gap && cursorX + item.width > mon.x + mon.width - gap) {
          cursorX = mon.x + gap;
          cursorY += rowH + gap;
          rowH = 0;
        }

        await updateWidgetPosition(item.run.id, Math.round(cursorX), Math.round(cursorY));
        if (item.run.id === widget.id) {
          x = Math.round(cursorX);
          y = Math.round(cursorY);
          xInput = String(x);
          yInput = String(y);
        }

        cursorX += item.width + gap;
        rowH = Math.max(rowH, item.height);
      }

      await refreshWidgets();
    } finally {
      saving = false;
    }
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
      await refreshWidgets();
    } finally {
      saving = false;
    }
  }

  const i18n = {
    tr: {
      position: "Konum",
      x: "X",
      y: "Y",
      apply: "Uygula",
      nudge: "Ince Kaydir",
      snap: "Hizli Konum",
      layout: "Düzen Yardımı",
      grid: "Grid",
      gap: "Boşluk",
      snapGrid: "Grid'e Yapıştır",
      arrange: "Aktifleri Diz",
      tl: "Sol Ust",
      tc: "Ust Orta",
      tr: "Sag Ust",
      lc: "Sol Orta",
      center: "Merkez",
      rc: "Sag Orta",
      bl: "Sol Alt",
      bc: "Alt Orta",
      br: "Sag Alt",
      opts: "Secenekler",
      hide: "Gizle",
      transparency: "Seffaf Pencere",
      hideFs: "Tam Ekranda Gizle",
      close: "Widgeti Kapat",
    },
    en: {
      position: "Position",
      x: "X",
      y: "Y",
      apply: "Apply",
      nudge: "Nudge",
      snap: "Quick Snap",
      layout: "Layout Assist",
      grid: "Grid",
      gap: "Gap",
      snapGrid: "Snap to Grid",
      arrange: "Arrange Active",
      tl: "Top Left",
      tc: "Top Center",
      tr: "Top Right",
      lc: "Left Center",
      center: "Center",
      rc: "Right Center",
      bl: "Bottom Left",
      bc: "Bottom Center",
      br: "Bottom Right",
      opts: "Options",
      hide: "Hide",
      transparency: "Transparent Window",
      hideFs: "Hide On Fullscreen",
      close: "Close Widget",
    },
  };
  const t = $derived(i18n[$settings.language === "tr" ? "tr" : "en"]);
</script>

<div class="panel">
  <div class="ph">
    <div>
      <div class="pname">{widget.name}</div>
      <div class="pmeta">
        v{widget.version} · {widget.is_pro_mode ? "Pro" : "Simple"}
      </div>
    </div>
    <button class="px" onclick={onClose}>×</button>
  </div>

  <section class="sec">
    <div class="slbl">{t.position}</div>

    <div class="coord-grid">
      <div class="field">
        <span class="flbl">{t.x}</span>
        <input
          class="ci"
          type="text"
          inputmode="numeric"
          bind:value={xInput}
          onfocus={() => (editingX = true)}
          onblur={async () => {
            editingX = false;
            await applyPositionFromInputs();
          }}
          onkeydown={async (e) => {
            if (e.key === "Enter") {
              editingX = false;
              await applyPositionFromInputs();
            }
          }}
          aria-label="X"
        />
      </div>

      <div class="field">
        <span class="flbl">{t.y}</span>
        <input
          class="ci"
          type="text"
          inputmode="numeric"
          bind:value={yInput}
          onfocus={() => (editingY = true)}
          onblur={async () => {
            editingY = false;
            await applyPositionFromInputs();
          }}
          onkeydown={async (e) => {
            if (e.key === "Enter") {
              editingY = false;
              await applyPositionFromInputs();
            }
          }}
          aria-label="Y"
        />
      </div>
    </div>

    <button class="apply-btn" onclick={applyPositionFromInputs}
      >{t.apply}</button
    >

    <div class="snap-lbl">{t.nudge}</div>
    <div class="nudge-row">
      <button class="nud" onclick={() => nudge(-10, 0)}>← 10</button>
      <button class="nud" onclick={() => nudge(0, -10)}>↑ 10</button>
      <button class="nud" onclick={() => nudge(0, 10)}>↓ 10</button>
      <button class="nud" onclick={() => nudge(10, 0)}>10 →</button>
    </div>

    <div class="snap-lbl">{t.snap}</div>
    <div class="snap9">
      <button class="s9" onclick={() => snapTo("tl")} title={t.tl}>↖</button>
      <button class="s9" onclick={() => snapTo("tc")} title={t.tc}>↑</button>
      <button class="s9" onclick={() => snapTo("tr")} title={t.tr}>↗</button>
      <button class="s9" onclick={() => snapTo("lc")} title={t.lc}>←</button>
      <button
        class="s9 center"
        onclick={() => snapTo("center")}
        title={t.center}>⊕</button
      >
      <button class="s9" onclick={() => snapTo("rc")} title={t.rc}>→</button>
      <button class="s9" onclick={() => snapTo("bl")} title={t.bl}>↙</button>
      <button class="s9" onclick={() => snapTo("bc")} title={t.bc}>↓</button>
      <button class="s9" onclick={() => snapTo("br")} title={t.br}>↘</button>
    </div>

    {#if monitors.length > 0}
      <div class="mon-info">
        {monitors[0].width}×{monitors[0].height} · ×{monitors[0].scale_factor} DPI
      </div>
    {/if}

    <div class="snap-lbl">{t.layout}</div>
    <div class="layout-controls">
      <label class="mini-field">
        <span>{t.grid}</span>
        <input type="number" min="4" max="120" step="4" bind:value={gridStep} />
      </label>
      <label class="mini-field">
        <span>{t.gap}</span>
        <input type="number" min="0" max="80" step="2" bind:value={layoutGap} />
      </label>
    </div>
    <div class="layout-actions">
      <button class="nud" onclick={snapCurrentToGrid}>{t.snapGrid}</button>
      <button class="nud" onclick={arrangeActiveWidgets}>{t.arrange}</button>
    </div>
  </section>

  <section class="sec">
    <div class="slbl">{t.opts}</div>
    <div class="opts">
      <label class="opt-card">
        <div class="opt-text"><span class="opt-title">{t.hide}</span></div>
        <span class="switch">
          <input
            type="checkbox"
            bind:checked={hidden}
            onchange={async () => {
              try {
                if (hidden) await hideWidget(widget.id);
                else await showWidget(widget.id);
              } catch {
                hidden = !hidden;
              }
            }}
          />
          <span class="slider"></span>
        </span>
      </label>
      <label class="opt-card">
        <div class="opt-text">
          <span class="opt-title">{t.transparency}</span>
        </div>
        <span class="switch">
          <input
            type="checkbox"
            bind:checked={transparency}
            onchange={applyWindowPrefs}
          />
          <span class="slider"></span>
        </span>
      </label>
      <label class="opt-card">
        <div class="opt-text"><span class="opt-title">{t.hideFs}</span></div>
        <span class="switch">
          <input
            type="checkbox"
            bind:checked={hideOnFullscreen}
            onchange={applyWindowPrefs}
          />
          <span class="slider"></span>
        </span>
      </label>
    </div>
  </section>

  <section class="sec" style="border-bottom:none">
    <button class="btn-close-widget" onclick={handleClose}>{t.close}</button>
  </section>

  {#if saving}<div class="saving"></div>{/if}
</div>

<style>
  .panel {
    width: 200px;
    background: var(--bg-card);
    border-left: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    overflow-y: auto;
    position: relative;
  }
  .ph {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 10px 10px 7px;
    border-bottom: 1px solid var(--border-subtle);
  }
  .pname {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }
  .pmeta {
    font-size: 10px;
    color: var(--text-muted);
    margin-top: 2px;
  }
  .px {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 12px;
    padding: 2px 4px;
    border-radius: 4px;
  }
  .px:hover {
    color: var(--danger);
    background: var(--danger-dim);
  }

  .sec {
    padding: 9px 10px;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .slbl {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.6px;
    color: var(--text-muted);
  }

  .coord-grid {
    display: grid;
    grid-template-columns: repeat(2, 56px);
    gap: 5px;
    justify-content: start;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .flbl {
    font-size: 10px;
    color: var(--text-muted);
  }
  .ci {
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 4px 6px;
    min-width: 0;
    color: var(--text-primary);
    font-size: 10px;
    font-family: var(--font-mono);
    outline: none;
  }
  .ci:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-dim);
  }

  .apply-btn {
    border: 1px solid var(--accent);
    background: var(--accent-dim);
    color: var(--accent);
    border-radius: 7px;
    padding: 6px 7px;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .apply-btn:hover {
    background: var(--accent);
    color: #fff;
  }

  .snap-lbl {
    font-size: 10px;
    color: var(--text-muted);
  }
  .nudge-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 5px;
  }
  .nud {
    padding: 5px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 11px;
  }
  .nud:hover {
    background: var(--bg-card-hover);
    color: var(--text-primary);
    border-color: var(--border-focus);
  }

  .snap9 {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 3px;
  }
  .s9 {
    padding: 5px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 13px;
    transition: all 0.12s;
    text-align: center;
    line-height: 1;
  }
  .s9:hover {
    background: var(--accent-dim);
    color: var(--accent);
    border-color: var(--accent);
  }
  .s9.center {
    color: var(--accent);
    border-color: var(--accent-dim);
  }
  .mon-info {
    font-size: 9px;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }
  .layout-controls {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 5px;
  }
  .mini-field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    color: var(--text-muted);
    font-size: 9px;
  }
  .mini-field input {
    width: 100%;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text-primary);
    font: 10px var(--font-mono);
    padding: 4px 5px;
    outline: none;
  }
  .mini-field input:focus {
    border-color: var(--accent);
  }
  .layout-actions {
    display: grid;
    grid-template-columns: 1fr;
    gap: 5px;
  }

  .opts {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .opt-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 9px;
    border: 1px solid var(--border);
    background: var(--bg-input);
    border-radius: 8px;
    padding: 6px 8px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .opt-card:hover {
    border-color: var(--border-focus);
    background: var(--bg-card-hover);
  }
  .opt-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .opt-title {
    font-size: 10px;
    color: var(--text-primary);
  }

  .switch {
    position: relative;
    display: inline-block;
    width: 34px;
    height: 20px;
    flex-shrink: 0;
  }
  .switch input {
    opacity: 0;
    width: 0;
    height: 0;
  }
  .slider {
    position: absolute;
    inset: 0;
    border-radius: 999px;
    background: #44465a;
    transition: 0.15s;
    border: 1px solid #5a5d74;
  }
  .slider:before {
    content: "";
    position: absolute;
    left: 2px;
    top: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #cfd2ee;
    transition: 0.15s;
  }
  .switch input:checked + .slider {
    background: var(--accent-dim);
    border-color: var(--accent);
  }
  .switch input:checked + .slider:before {
    transform: translateX(14px);
    background: var(--accent);
  }

  .btn-close-widget {
    padding: 6px;
    border: 1px solid var(--danger-dim);
    border-radius: 6px;
    background: none;
    color: var(--danger);
    cursor: pointer;
    font-size: 11px;
    width: 100%;
    transition: all 0.12s;
  }
  .btn-close-widget:hover {
    background: var(--danger-dim);
  }
  .saving {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    animation: blink 1s ease infinite;
  }

  @keyframes blink {
    0%,
    100% {
      opacity: 1;
    }
    50% {
      opacity: 0.2;
    }
  }
</style>
