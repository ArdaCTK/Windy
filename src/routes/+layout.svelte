<script lang="ts">
  import "../app.css";
  import TitleBar from "../components/TitleBar.svelte";
  import { onMount } from "svelte";
  import { startDataStream } from "../stores/data";
  import { startLogListener } from "../stores/log";
  import { loadSettings } from "../stores/settings";
  import { refreshWidgets } from "../stores/widgets";
  import { onRestoreWidget, launchWidget, reloadWidgetByPath } from "../lib/tauri";
  import { listen } from "@tauri-apps/api/event";

  let { children } = $props();

  onMount(() => {
    let unRestore: (() => void) | null = null;
    let unHotReload: (() => void) | null = null;
    let unWidgetsUpdated: (() => void) | null = null;
    const preventWebviewContextMenu = (e: MouseEvent) => {
      e.preventDefault();
    };

    document.addEventListener("contextmenu", preventWebviewContextMenu);

    (async () => {
      await Promise.all([loadSettings(), refreshWidgets()]);
      await startDataStream();
      await startLogListener();

      // Önceki oturum widget restore - duplicate prevention
      const launched = new Set<string>();
      unRestore = await onRestoreWidget(async ({ widget_path }) => {
        if (launched.has(widget_path)) return;
        launched.add(widget_path);
        try {
          await launchWidget(widget_path);
        } catch {}
      });

      // Hot reload — widget dosyası değişince o widget'ı reload et
      unHotReload = await listen<{ widget_dir: string }>(
        "windy://hot-reload",
        async (e) => {
          try {
            await reloadWidgetByPath(e.payload.widget_dir);
          } catch {}
          await refreshWidgets();
        },
      );

      // Event dinleyicisi: pozisyon vs. değiştiğinde güncel ayarları al
      unWidgetsUpdated = await listen("windy://widgets-updated", async () => {
        await refreshWidgets();
      });
    })();

    return () => {
      document.removeEventListener("contextmenu", preventWebviewContextMenu);
      unRestore?.();
      unHotReload?.();
      unWidgetsUpdated?.();
    };
  });
</script>

<div class="app-shell">
  <!-- Arkaplan efekti -->
  <div class="bg-glow" aria-hidden="true"></div>

  <!-- Titlebar -->
  <TitleBar />

  <!-- İçerik -->
  <main class="content">
    {@render children()}
  </main>
</div>

<style>
  .app-shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--bg-base);
    border: 1px solid var(--border);
    border-radius: 10px;
    overflow: hidden;
    position: relative;
  }

  .bg-glow {
    position: absolute;
    top: -120px;
    right: -80px;
    width: 400px;
    height: 400px;
    background: radial-gradient(circle, #7c6fcd18 0%, transparent 70%);
    pointer-events: none;
    z-index: 0;
  }

  .content {
    flex: 1;
    overflow: hidden;
    position: relative;
    z-index: 1;
  }
</style>
