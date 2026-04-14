<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { page } from '$app/stores';

  import { settings } from '../stores/settings';

  const appWindow = getCurrentWindow();
  let maximized = false;

  async function toggleMaximize() {
    maximized = await appWindow.isMaximized();
    if (maximized) {
      await appWindow.unmaximize();
    } else {
      await appWindow.maximize();
    }
    maximized = !maximized;
  }

  const routes = $derived([
    { path: '/',             label: 'Dashboard',   icon: '◈' },
    { path: '/widgets',      label: $settings.language === 'tr' ? 'Widgetlar' : 'Widgets',   icon: '⊞' },
    { path: '/marketplace',  label: 'Marketplace', icon: '◇' },
    { path: '/settings',     label: $settings.language === 'tr' ? 'Ayarlar' : 'Settings',     icon: '⚙' },
  ]);
</script>

<header class="titlebar" data-tauri-drag-region>
  <!-- Logo -->
  <div class="logo" data-tauri-drag-region>
    <span class="logo-icon">≋</span>
    <span class="logo-text">Windy</span>
  </div>

  <!-- Nav tabs -->
  <nav class="nav" data-tauri-drag-region>
    {#each routes as route}
      <a
        href={route.path}
        class="nav-item"
        class:active={$page.url.pathname === route.path}
      >
        <span class="nav-icon">{route.icon}</span>
        <span class="nav-label">{route.label}</span>
      </a>
    {/each}
  </nav>

  <!-- Window controls -->
  <div class="controls">
    <button class="ctrl minimize" on:click={() => appWindow.minimize()} title="Küçült">
      <svg width="10" height="2" viewBox="0 0 10 2"><rect width="10" height="2" fill="currentColor"/></svg>
    </button>
    <button class="ctrl maximize" on:click={toggleMaximize} title="Büyüt">
      <svg width="10" height="10" viewBox="0 0 10 10"><rect x="1" y="1" width="8" height="8" rx="1" stroke="currentColor" stroke-width="1.5" fill="none"/></svg>
    </button>
    <button class="ctrl close" on:click={() => appWindow.hide()} title="Gizle">
      <svg width="10" height="10" viewBox="0 0 10 10">
        <line x1="1" y1="1" x2="9" y2="9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
        <line x1="9" y1="1" x2="1" y2="9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
      </svg>
    </button>
  </div>
</header>

<style>
  .titlebar {
    display: flex;
    align-items: center;
    height: var(--titlebar-h);
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-subtle);
    padding: 0 12px 0 16px;
    gap: 0;
    flex-shrink: 0;
    position: relative;
    z-index: 100;
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-right: 20px;
    flex-shrink: 0;
  }

  .logo-icon {
    font-size: 18px;
    color: var(--accent);
    line-height: 1;
  }

  .logo-text {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    letter-spacing: 0.5px;
  }

  .nav {
    display: flex;
    align-items: center;
    gap: 2px;
    flex: 1;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 12px;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
    text-decoration: none;
    font-size: 12px;
    font-weight: 500;
    transition: color var(--t-fast), background var(--t-fast);
    cursor: pointer;
  }

  .nav-item:hover {
    color: var(--text-primary);
    background: var(--bg-card);
  }

  .nav-item.active {
    color: var(--accent);
    background: var(--accent-dim);
  }

  .nav-icon {
    font-size: 14px;
    line-height: 1;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-left: auto;
    flex-shrink: 0;
  }

  .ctrl {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    transition: background var(--t-fast), color var(--t-fast);
  }

  .ctrl:hover {
    background: var(--bg-card);
    color: var(--text-primary);
  }

  .ctrl.close:hover {
    background: var(--danger-dim);
    color: var(--danger);
  }
</style>
