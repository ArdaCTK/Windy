<script lang="ts">
  import { onMount } from "svelte";
  import { fetchWidgets, downloadAndInstall } from "../../lib/marketplace";
  import type { HubWidget } from "../../lib/marketplace";
  // Supabase removed — marketplace uses GitHub registry only
  import { settings } from "../../stores/settings";

  let widgets = $state<HubWidget[]>([]);
  let loading = $state(true);
  let online = $state(false);
  let search = $state("");
  let category = $state("all");
  let sort = $state("popular");
  let progress = $state<Record<string, number>>({});
  let error = $state("");

  const i18n = {
    tr: {
      all: "Tümü",
      system: "Sistem",
      clock: "Saat",
      weather: "Hava",
      media: "Medya",
      network: "Ağ",
      prod: "Verimlilik",
      custom: "Özel",
      offline: "⚠ Çevrimdışı mod — önbellekten gösteriliyor",
      refresh: "↻ Yenile",
      searchPh: "Widget veya yazar ara…",
      sortPop: "Popüler",
      sortBest: "En İyi",
      noResults: "Sonuç bulunamadı",
      installed: "✓ Kurulu",
      install: "↓ Kur",
      pubTitle: "Widget yayınlamak ister misin?",
      pubDesc: "Windy Hub'a widget yükle, topluluğa katkı sağla",
      pubBtn: "Yayınla",
    },
    en: {
      all: "All",
      system: "System",
      clock: "Clock",
      weather: "Weather",
      media: "Media",
      network: "Network",
      prod: "Productivity",
      custom: "Custom",
      offline: "⚠ Offline mode — showing from cache",
      refresh: "↻ Refresh",
      searchPh: "Search widgets or authors…",
      sortPop: "Popular",
      sortBest: "Top Rated",
      noResults: "No results found",
      installed: "✓ Installed",
      install: "↓ Install",
      pubTitle: "Want to publish a widget?",
      pubDesc: "Upload widgets to Windy Hub and contribute to the community",
      pubBtn: "Publish",
    },
  };
  const t = $derived(i18n[$settings.language === "tr" ? "tr" : "en"]);

  const cats = $derived([
    { id: "all", label: t.all },
    { id: "system", label: t.system },
    { id: "clock", label: t.clock },
    { id: "weather", label: t.weather },
    { id: "media", label: t.media },
    { id: "network", label: t.network },
    { id: "productivity", label: t.prod },
    { id: "custom", label: t.custom },
  ]);

  const tc: Record<string, string> = {
    system: "#7c6fcd",
    clock: "#52e07c",
    weather: "#4ecdc4",
    media: "#e0b852",
    network: "#e05252",
    battery: "#52b5e0",
    pro: "#a78bfa",
    official: "#f59e0b",
    gpu: "#f97316",
    crypto: "#f59e0b",
    gaming: "#e05252",
    cpu: "#7c6fcd",
  };

  const filtered = $derived(
    widgets
      .filter((w) => {
        const q = search.toLowerCase();
        const mc = category === "all" || w.category === category;
        const mq =
          !q ||
          w.name.toLowerCase().includes(q) ||
          w.author.toLowerCase().includes(q) ||
          w.tags.some((tg) => tg.includes(q));
        return mc && mq;
      })
      .sort((a, b) =>
        sort === "popular"
          ? b.download_count - a.download_count
          : b.rating - a.rating,
      ),
  );

  function stars(r: number) {
    return "★".repeat(Math.round(r)) + "☆".repeat(5 - Math.round(r));
  }
  function fmt(n: number) {
    return n >= 1000 ? (n / 1000).toFixed(1) + "k" : String(n);
  }

  onMount(async () => {
    try {
      const res = await fetchWidgets();
      widgets = res.widgets;
      online = res.online;
    } catch (e: any) {
      error = e.message;
    } finally {
      loading = false;
    }
  });

  async function refresh() {
    loading = true;
    error = "";
    try {
      const res = await fetchWidgets(true);
      widgets = res.widgets;
      online = res.online;
    } catch (e: any) {
      error = e.message;
    } finally {
      loading = false;
    }
  }

  async function install(w: HubWidget) {
    if (w.id in progress) return;
    if (w.installed) {
      const yes = confirm("Bu widget zaten kurulu. Yeniden kurmak istiyor musun?");
      if (!yes) return;
    }
    error = "";
    progress = { ...progress, [w.id]: 0 };
    try {
      await downloadAndInstall(w, (pct) => {
        progress = { ...progress, [w.id]: pct };
      });
      await refresh();
    } catch (e: any) {
      error = `${w.name}: ${e.message || String(e)}`;
    } finally {
      const { [w.id]: _, ...rest } = progress;
      progress = rest;
    }
  }

  function catCount(id: string) {
    return id === "all"
      ? widgets.length
      : widgets.filter((w) => w.category === id).length;
  }
</script>

<div class="mp">
  <!-- Header -->
  <div class="mp-hdr">
    <div>
      <h1 class="mp-title">Marketplace</h1>
      <p class="mp-sub">
        {#if !online}
          {t.offline}
        {:else}
          Windy Hub · GitHub · {widgets.length} widgets
        {/if}
      </p>
    </div>
    <div class="hdr-acts">
      <button class="btn-g" onclick={refresh}>{t.refresh}</button>
      <a
        class="btn-hub"
        href="https://github.com/ArdaCTK/WindyHub"
        target="_blank">Hub ↗</a
      >
    </div>
  </div>

  {#if error}<div class="err-bar">⚠ {error}</div>{/if}

  <!-- Toolbar -->
  <div class="toolbar">
    <div class="sb">
      <span>⌕</span>
      <input
        type="text"
        placeholder={t.searchPh}
        bind:value={search}
        class="sb-in"
      />
      {#if search}<button class="sb-clr" onclick={() => (search = "")}>✕</button
        >{/if}
    </div>
    <div class="sort-tabs">
      {#each [["popular", t.sortPop], ["rating", t.sortBest]] as [v, l]}
        <button
          class="s-btn"
          class:active={sort === v}
          onclick={() => (sort = v)}>{l}</button
        >
      {/each}
    </div>
    <span class="rc">{filtered.length} widgets</span>
  </div>

  <div class="body">
    <!-- Sidebar -->
    <aside class="sidebar">
      {#each cats as cat}
        <button
          class="cb"
          class:active={category === cat.id}
          onclick={() => (category = cat.id)}
        >
          <span>{cat.label}</span>
          <span class="cn">{catCount(cat.id)}</span>
        </button>
      {/each}
    </aside>

    <!-- Grid -->
    <div class="grid-area">
      {#if loading}
        <div class="wgrid">
          {#each Array(8) as _}
            <div class="skel">
              <div class="sk-img"></div>
              <div class="sk-bd">
                <div class="sk-l" style="width:65%"></div>
                <div class="sk-l" style="width:40%"></div>
                <div class="sk-l" style="width:80%"></div>
              </div>
            </div>
          {/each}
        </div>
      {:else if filtered.length === 0}
        <div class="empty">
          <div>◇</div>
          <p>{t.noResults}</p>
        </div>
      {:else}
        <div class="wgrid">
          {#each filtered as w (w.id)}
            {@const pct = progress[w.id]}
            {@const done = !!w.installed}
            <div class="wcard">
              <div class="wcard-img">
                {#if w.preview_url}
                  <img src={w.preview_url} alt={w.name} />
                {:else}
                  <div class="wcard-ph">{w.name[0]}</div>
                {/if}
                <div class="wcard-dl">↓ {fmt(w.download_count)}</div>
              </div>
              <div class="wcard-bd">
                <div class="wcard-top">
                  <span class="wcard-name">{w.name}</span>
                  <span class="wcard-stars">{stars(w.rating)}</span>
                </div>
                <div class="wcard-auth">by {w.author} · v{w.version}</div>
                <div class="wcard-desc">{w.description}</div>
                <div class="tag-row">
                  {#each w.tags.slice(0, 3) as tg}
                    <span
                      class="tag"
                      style="color:{tc[tg] || '#666'};background:{tc[tg] ||
                        '#666'}1a;">{tg}</span
                    >
                  {/each}
                </div>
              </div>
              <div class="wcard-ft">
                {#if done}
                  <button class="btn-done" onclick={() => install(w)}>{t.installed}</button>
                {:else if pct != null}
                  <div class="progress">
                    <div class="prog-bar">
                      <div class="prog-fill" style="width:{pct}%"></div>
                    </div>
                    <span>{pct}%</span>
                  </div>
                {:else}
                  <button class="btn-inst" onclick={() => install(w)}
                    >{t.install}</button
                  >
                {/if}
                <a
                  class="btn-ext"
                  href="https://windywidget.vercel.app/#/hub/widget/{w.id}"
                  target="_blank">↗</a
                >
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>

  <div class="banner">
    <span>◈</span>
    <div>
      <div class="ban-t">{t.pubTitle}</div>
      <div class="ban-s">{t.pubDesc}</div>
    </div>
    <a
      href="https://github.com/ArdaCTK/windyHub"
      target="_blank"
      class="ban-btn">{t.pubBtn}</a
    >
  </div>
</div>

<style>
  .mp {
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .mp-hdr {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    padding: 12px 20px 10px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .mp-title {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 2px;
  }
  .mp-sub {
    font-size: 11px;
    color: var(--text-muted);
  }
  .mp-sub code {
    background: var(--bg-card);
    padding: 1px 4px;
    border-radius: 3px;
    font-family: var(--font-mono);
  }
  .hdr-acts {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .btn-g {
    padding: 4px 9px;
    font-size: 11px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.12s;
  }
  .btn-g:hover {
    color: var(--text-primary);
    border-color: var(--border-focus);
  }
  .btn-hub {
    padding: 4px 10px;
    font-size: 11px;
    border: 1px solid var(--accent-dim);
    border-radius: 5px;
    background: var(--accent-dim);
    color: var(--accent);
    text-decoration: none;
    transition: all 0.12s;
  }
  .btn-hub:hover {
    background: var(--accent);
    color: #fff;
  }
  .config-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 20px;
    background: #1a1a2e;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .cb-icon {
    font-size: 20px;
  }
  .cb-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 3px;
  }
  .cb-desc {
    font-size: 11px;
    color: var(--text-secondary);
  }
  .cb-desc code {
    background: var(--bg-card);
    padding: 1px 4px;
    border-radius: 3px;
    font-family: var(--font-mono);
    font-size: 10px;
  }
  .cb-btn {
    margin-left: auto;
    padding: 5px 12px;
    font-size: 11px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent-dim);
    color: var(--accent);
    text-decoration: none;
    white-space: nowrap;
    transition: all 0.12s;
    flex-shrink: 0;
  }
  .cb-btn:hover {
    background: var(--accent);
    color: #fff;
  }
  .err-bar {
    padding: 6px 20px;
    background: var(--danger-dim);
    color: var(--danger);
    font-size: 12px;
    flex-shrink: 0;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 20px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .sb {
    display: flex;
    align-items: center;
    gap: 5px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 0 8px;
    height: 28px;
    font-size: 13px;
    color: var(--text-muted);
    flex: 1;
    max-width: 260px;
  }
  .sb-in {
    background: none;
    border: none;
    outline: none;
    color: var(--text-primary);
    font-size: 12px;
    flex: 1;
  }
  .sb-in::placeholder {
    color: var(--text-muted);
  }
  .sb-clr {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 10px;
    padding: 0;
  }
  .sort-tabs {
    display: flex;
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: 5px;
    overflow: hidden;
  }
  .s-btn {
    padding: 4px 9px;
    font-size: 11px;
    border: none;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.12s;
  }
  .s-btn.active {
    background: var(--accent-dim);
    color: var(--accent);
  }
  .rc {
    font-size: 11px;
    color: var(--text-muted);
    margin-left: auto;
  }
  .body {
    display: flex;
    flex: 1;
    overflow: hidden;
  }
  .sidebar {
    width: 140px;
    border-right: 1px solid var(--border-subtle);
    padding: 10px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex-shrink: 0;
    overflow-y: auto;
  }
  .cb {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 5px 8px;
    border-radius: 5px;
    border: none;
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 11px;
    transition: all 0.12s;
    width: 100%;
    text-align: left;
  }
  .cb:hover {
    color: var(--text-primary);
    background: var(--bg-card);
  }
  .cb.active {
    color: var(--accent);
    background: var(--accent-dim);
  }
  .cn {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }
  .grid-area {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px;
  }
  .wgrid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 9px;
    align-content: start;
  }
  .wcard {
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    transition:
      border-color 0.15s,
      transform 0.15s;
  }
  .wcard:hover {
    border-color: var(--border-focus);
    transform: translateY(-1px);
  }
  .wcard-img {
    height: 76px;
    background: var(--bg-surface);
    position: relative;
    overflow: hidden;
  }
  .wcard-img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .wcard-ph {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    font-size: 28px;
    color: var(--text-muted);
    opacity: 0.2;
    font-weight: 700;
  }
  .wcard-dl {
    position: absolute;
    bottom: 4px;
    right: 6px;
    font-size: 9px;
    color: #fff;
    background: #0007;
    padding: 1px 5px;
    border-radius: 20px;
  }
  .wcard-bd {
    padding: 8px 10px;
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
  }
  .wcard-top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 4px;
  }
  .wcard-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
    flex: 1;
  }
  .wcard-stars {
    font-size: 9px;
    color: #e0b852;
    letter-spacing: -1px;
  }
  .wcard-auth {
    font-size: 10px;
    color: var(--text-muted);
  }
  .wcard-desc {
    font-size: 10px;
    color: var(--text-secondary);
    line-height: 1.4;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .tag-row {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }
  .tag {
    font-size: 9px;
    padding: 1px 5px;
    border-radius: 20px;
    font-weight: 500;
  }
  .wcard-ft {
    display: flex;
    gap: 5px;
    padding: 6px 10px;
    border-top: 1px solid var(--border-subtle);
  }
  .btn-inst {
    flex: 1;
    padding: 4px;
    font-size: 11px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent-dim);
    color: var(--accent);
    cursor: pointer;
    font-weight: 500;
    transition: all 0.12s;
  }
  .btn-inst:hover {
    background: var(--accent);
    color: #fff;
  }
  .btn-done {
    flex: 1;
    padding: 4px;
    font-size: 11px;
    border: 1px solid var(--success-dim);
    border-radius: 5px;
    background: var(--success-dim);
    color: var(--success);
    cursor: pointer;
    font-weight: 500;
  }
  .progress {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .prog-bar {
    flex: 1;
    height: 4px;
    background: var(--bg-card-hover);
    border-radius: 2px;
    overflow: hidden;
  }
  .prog-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 2px;
    transition: width 0.2s;
  }
  .progress span {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    width: 26px;
    text-align: right;
  }
  .btn-ext {
    width: 26px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: none;
    color: var(--text-muted);
    text-decoration: none;
    font-size: 11px;
    transition: all 0.12s;
  }
  .btn-ext:hover {
    color: var(--text-primary);
    border-color: var(--border-focus);
  }
  .skel {
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    overflow: hidden;
  }
  .sk-img {
    height: 76px;
    background: var(--bg-card-hover);
    animation: pulse 1.4s ease infinite;
  }
  .sk-bd {
    padding: 9px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .sk-l {
    height: 9px;
    background: var(--bg-card-hover);
    border-radius: 3px;
    animation: pulse 1.4s ease infinite;
  }
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 240px;
    gap: 8px;
    color: var(--text-muted);
    font-size: 13px;
  }
  .banner {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 20px;
    background: linear-gradient(90deg, #151520, #131018);
    border-top: 1px solid var(--border-subtle);
    flex-shrink: 0;
  }
  .ban-t {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }
  .ban-s {
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 1px;
  }
  .ban-btn {
    margin-left: auto;
    padding: 5px 12px;
    font-size: 11px;
    border: 1px solid var(--accent);
    border-radius: 5px;
    background: var(--accent-dim);
    color: var(--accent);
    text-decoration: none;
    font-weight: 500;
    flex-shrink: 0;
    transition: all 0.12s;
  }
  .ban-btn:hover {
    background: var(--accent);
    color: #fff;
  }
  @keyframes pulse {
    0%,
    100% {
      opacity: 1;
    }
    50% {
      opacity: 0.4;
    }
  }
</style>
