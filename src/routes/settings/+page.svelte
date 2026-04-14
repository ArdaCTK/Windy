<script lang="ts">
  import { settings, persistSettings } from "../../stores/settings";
  import type { GlobalSettings } from "../../lib/tauri";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, onDestroy } from "svelte";
  import LogViewer from "../../components/LogViewer.svelte";
  import { startLogListener, stopLogListener } from "../../stores/log";

  let draft = $state<GlobalSettings>({ ...$settings });
  let saved = $state(false);

  $effect(() => {
    draft = { ...$settings };
  });

  onMount(() => {
    startLogListener();
  });

  onDestroy(() => {
    stopLogListener();
  });

  async function save() {
    await persistSettings(draft);
    try {
      await invoke("set_autostart", { enabled: draft.autostart });
    } catch {}
    saved = true;
    setTimeout(() => (saved = false), 2000);
  }

  function reset() {
    draft = { ...$settings };
  }

  const i18n = {
    tr: {
      title: "Ayarlar",
      general: "Genel",
      hideFullscreen: "Tam Ekranda Gizle",
      hideFullscreenDesc:
        "Oyun veya video tam ekrandayken tüm widgetları gizler",
      autostart: "Windows Başlangıcında Çalıştır",
      autostartDesc: "Windy'yi Windows açılışında arka planda başlatır",
      tray: "Sistem Tepsisi İkonu",
      trayDesc: "Görev çubuğu sistem tepsisinde Windy ikonunu gösterir",
      perf: "Performans",
      updateInterval: "Güncelleme Aralığı",
      updateIntervalDesc:
        "Sistem verilerinin kaç milisaniyede bir güncelleneceği (minimum: 100ms)",
      appearance: "Görünüm",
      language: "Dil",
      languageDesc: "Windy arayüz dili",
      about: "Hakkında",
      aboutDesc: "Modern, açık kaynaklı Windows masaüstü widget motoru",
      docs: "Dokümantasyon",
      hub: "Widget Hub",
      saveHintSaved: "✓ Kaydedildi",
      saveHintUnsaved: "Değişiklikler kaydedilmedi",
      btnRevert: "Geri Al",
      btnSave: "Kaydet",
      logs: "Geliştirici Logları",
      logsDesc: "Widget console.log çıktıları",
    },
    en: {
      title: "Settings",
      general: "General",
      hideFullscreen: "Hide on Fullscreen",
      hideFullscreenDesc:
        "Hides all widgets when a game or video is fullscreen",
      autostart: "Run on Windows Startup",
      autostartDesc: "Starts Windy in the background when Windows boots",
      tray: "System Tray Icon",
      trayDesc: "Shows the Windy icon in the taskbar system tray",
      perf: "Performance",
      updateInterval: "Update Interval",
      updateIntervalDesc:
        "How often system data is refreshed in milliseconds (minimum: 100ms)",
      appearance: "Appearance",
      language: "Language",
      languageDesc: "Windy interface language",
      about: "About",
      aboutDesc: "Modern, open-source Windows desktop widget engine",
      docs: "Documentation",
      hub: "Widget Hub",
      saveHintSaved: "✓ Saved successfully",
      saveHintUnsaved: "Unsaved changes",
      btnRevert: "Revert",
      btnSave: "Save",
      logs: "Developer Logs",
      logsDesc: "Widget console.log outputs",
    },
  };

  const t = $derived(i18n[draft.language === "tr" ? "tr" : "en"]);
</script>

<div class="settings-page">
  <div class="page-header">
    <h1 class="page-title">{t.title}</h1>
  </div>

  <div class="settings-layout">
    <!-- Genel -->
    <section class="settings-section">
      <h2 class="section-title">{t.general}</h2>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">{t.hideFullscreen}</span>
          <span class="setting-desc">{t.hideFullscreenDesc}</span>
        </div>
        <label class="toggle">
          <input type="checkbox" bind:checked={draft.hide_on_fullscreen} />
          <span class="toggle-track"></span>
        </label>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">{t.autostart}</span>
          <span class="setting-desc">{t.autostartDesc}</span>
        </div>
        <label class="toggle">
          <input type="checkbox" bind:checked={draft.autostart} />
          <span class="toggle-track"></span>
        </label>
      </div>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">{t.tray}</span>
          <span class="setting-desc">{t.trayDesc}</span>
        </div>
        <label class="toggle">
          <input type="checkbox" bind:checked={draft.tray_icon} />
          <span class="toggle-track"></span>
        </label>
      </div>
    </section>

    <!-- Performans -->
    <section class="settings-section">
      <h2 class="section-title">{t.perf}</h2>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">{t.updateInterval}</span>
          <span class="setting-desc">{t.updateIntervalDesc}</span>
        </div>
        <div class="input-group">
          <input
            type="number"
            min="100"
            max="60000"
            step="100"
            bind:value={draft.update_interval_ms}
            class="number-input"
          />
          <span class="input-suffix">ms</span>
        </div>
      </div>

      <div class="update-presets">
        {#each [[100, "100ms"], [500, "500ms"], [1000, "1s"], [2000, "2s"], [5000, "5s"]] as [val, label]}
          <button
            class="preset-btn"
            class:active={draft.update_interval_ms === val}
            onclick={() => (draft.update_interval_ms = val as number)}
            >{label}</button
          >
        {/each}
      </div>
    </section>

    <!-- Görünüm -->
    <section class="settings-section">
      <h2 class="section-title">{t.appearance}</h2>

      <div class="setting-row">
        <div class="setting-info">
          <span class="setting-label">{t.language}</span>
          <span class="setting-desc">{t.languageDesc}</span>
        </div>
        <select class="select-input" bind:value={draft.language}>
          <option value="en">English</option>
          <option value="tr">Türkçe</option>
        </select>
      </div>
    </section>

    <!-- Hakkında -->
    <section class="settings-section">
      <h2 class="section-title">{t.about}</h2>
      <div class="about-card">
        <div class="about-logo">≋</div>
        <div class="about-info">
          <div class="about-name">Windy</div>
          <div class="about-ver">v0.1.0 · MIT License</div>
          <div class="about-desc">{t.aboutDesc}</div>
        </div>
      </div>
      <div class="about-links">
        <a
          href="https://github.com/ArdaCTK/Windy"
          class="about-link"
          target="_blank">GitHub</a
        >
        <span class="link-sep">·</span>
        <a
          href="https://windywidget.vercel.app/#/docs"
          class="about-link"
          target="_blank">{t.docs}</a
        >
        <span class="link-sep">·</span>
        <a
          href="https://windywidget.vercel.app/#/hub"
          class="about-link"
          target="_blank">{t.hub}</a
        >
      </div>
    </section>

    <!-- Logs -->
    <section class="settings-section">
      <h2 class="section-title">{t.logs}</h2>
      <div style="margin-top: 4px;">
        <LogViewer />
      </div>
    </section>
  </div>

  <!-- Save bar -->
  <div class="save-bar">
    <span class="save-hint">{saved ? t.saveHintSaved : t.saveHintUnsaved}</span>
    <div class="save-actions">
      <button class="btn-ghost" onclick={reset}>{t.btnRevert}</button>
      <button class="btn-primary" onclick={save}>{t.btnSave}</button>
    </div>
  </div>
</div>

<style>
  .settings-page {
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .page-header {
    padding: 16px 24px 12px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .page-title {
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
  }

  /* Changed max-width to 800px and added margin: 0 auto to center it and occupy more space, fixing the empty right side bug */
  .settings-layout {
    flex: 1;
    overflow-y: auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 32px;
    max-width: 800px;
    width: 100%;
    margin: 0 auto;
  }

  .settings-section {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .section-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: var(--text-muted);
    margin-bottom: 10px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 0;
    border-bottom: 1px solid var(--border-subtle);
    gap: 16px;
  }
  .setting-row:last-of-type {
    border-bottom: none;
  }

  .setting-info {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
  }
  .setting-label {
    font-size: 13px;
    color: var(--text-primary);
  }
  .setting-desc {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  /* Toggle */
  .toggle {
    position: relative;
    display: inline-flex;
    cursor: pointer;
  }
  .toggle input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .toggle-track {
    width: 36px;
    height: 20px;
    background: var(--bg-card-hover);
    border: 1px solid var(--border);
    border-radius: 10px;
    transition: all var(--t-normal);
    position: relative;
  }
  .toggle-track::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--text-muted);
    transition: all var(--t-normal);
  }
  .toggle input:checked + .toggle-track {
    background: var(--accent);
    border-color: var(--accent);
  }
  .toggle input:checked + .toggle-track::after {
    left: 18px;
    background: #fff;
  }

  /* Number input */
  .input-group {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .number-input {
    width: 80px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 5px 10px;
    color: var(--text-primary);
    font-size: 13px;
    font-family: var(--font-mono);
    outline: none;
    text-align: right;
  }
  .number-input:focus {
    border-color: var(--accent);
  }
  .input-suffix {
    font-size: 12px;
    color: var(--text-muted);
  }

  .update-presets {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    padding: 8px 0 4px;
  }
  .preset-btn {
    padding: 4px 10px;
    font-size: 11px;
    border: 1px solid var(--border);
    border-radius: 20px;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    transition: all var(--t-fast);
  }
  .preset-btn:hover {
    color: var(--text-primary);
    border-color: var(--border-focus);
  }
  .preset-btn.active {
    background: var(--accent-dim);
    color: var(--accent);
    border-color: var(--accent);
  }

  /* Select */
  .select-input {
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 5px 10px;
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
    cursor: pointer;
  }
  .select-input:focus {
    border-color: var(--accent);
  }

  /* About */
  .about-card {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 14px;
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
  }
  .about-logo {
    font-size: 32px;
    color: var(--accent);
  }
  .about-name {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }
  .about-ver {
    font-size: 11px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    margin-top: 2px;
  }
  .about-desc {
    font-size: 12px;
    color: var(--text-secondary);
    margin-top: 4px;
  }
  .about-links {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 0;
  }
  .about-link {
    font-size: 12px;
    color: var(--accent);
    text-decoration: none;
  }
  .about-link:hover {
    text-decoration: underline;
  }
  .link-sep {
    color: var(--text-muted);
  }

  /* Save bar */
  .save-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 24px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    flex-shrink: 0;
  }
  .save-hint {
    font-size: 12px;
    color: var(--text-muted);
  }
  .save-actions {
    display: flex;
    gap: 8px;
  }
  .btn-ghost {
    padding: 6px 14px;
    font-size: 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    transition: all var(--t-fast);
  }
  .btn-ghost:hover {
    color: var(--text-primary);
    border-color: var(--border-focus);
  }
  .btn-primary {
    padding: 6px 16px;
    font-size: 12px;
    border: none;
    border-radius: var(--radius-sm);
    background: var(--accent);
    color: #fff;
    cursor: pointer;
    font-weight: 500;
  }
  .btn-primary:hover {
    background: var(--accent-hover);
  }
</style>
