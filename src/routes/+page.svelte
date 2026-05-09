<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { cpuData, ramData, diskData, networkData, sysInfo, clockData, gpuData, batteryData, mediaData, useCpuHistory, useRamHistory, useNetDownHistory } from '../stores/data';
  import { installedWidgets, runningWidgets } from '../stores/widgets';
  import { settings } from '../stores/settings';
  import StatBar from '../components/ui/StatBar.svelte';
  import MiniGraph from '../components/ui/MiniGraph.svelte';

  const cpuHistory     = useCpuHistory();
  const ramHistory     = useRamHistory();
  const netDownHistory = useNetDownHistory();

  const i18n = {
    tr: { active: "aktif", installed: "kurulu", usage: "Kullanım", core: "Çekirdek", freq: "Frekans", temp: "Sıcaklık", used: "Kullanılan", total: "Toplam", free: "Boş", network: "Ağ", disks: "Diskler", loading: "Yükleniyor…", system: "Sistem", user: "Kullanıcı", pc: "Bilgisayar", runningWidgets: "Aktif Widgetlar" },
    en: { active: "active", installed: "installed", usage: "Usage", core: "Cores", freq: "Freq", temp: "Temp", used: "Used", total: "Total", free: "Free", network: "Network", disks: "Disks", loading: "Loading…", system: "System", user: "User", pc: "Computer", runningWidgets: "Active Widgets" }
  };
  const t = $derived(i18n[$settings.language === 'tr' ? 'tr' : 'en']);
</script>

<div class="dashboard">
  <!-- Header -->
  <div class="page-header">
    <div>
      <h1 class="page-title">Dashboard</h1>
      <p class="page-sub mono">{$sysInfo.hostname || 'Windy'} · {$clockData.time_seconds}</p>
    </div>
    <div class="header-badges">
      <span class="badge success">{$runningWidgets.length} {t.active}</span>
      <span class="badge neutral">{$installedWidgets.length} {t.installed}</span>
    </div>
  </div>

  <div class="stats-grid">
    <!-- CPU Card -->
    <div class="stat-card">
      <div class="card-header">
        <span class="card-title">CPU</span>
        <span class="card-value mono">{$cpuData.usage.toFixed(1)}%</span>
      </div>
      <div class="graph-wrap">
        <MiniGraph values={$cpuHistory} color="#7c6fcd" height={44} width={280} />
      </div>
      <div class="card-body">
        <StatBar label={t.usage} value={$cpuData.usage} color="auto" />
        <div class="chip-row">
          <div class="chip"><span class="chip-label">{t.core}</span><span class="chip-val">{$cpuData.cores}</span></div>
          <div class="chip"><span class="chip-label">{t.freq}</span><span class="chip-val">{$cpuData.freq_ghz.toFixed(2)} GHz</span></div>
          {#if $cpuData.temp}
            <div class="chip"><span class="chip-label">{t.temp}</span><span class="chip-val">{$cpuData.temp.toFixed(0)}°C</span></div>
          {/if}
        </div>
        {#if $cpuData.per_core.length > 1}
          <div class="core-grid">
            {#each $cpuData.per_core as u, i}
              <div class="core-item">
                <span class="core-label">C{i}</span>
                <div class="core-track"><div class="core-fill" style="width:{u.toFixed(0)}%;background:{u>85?'var(--danger)':u>65?'var(--warning)':'var(--accent)'};"></div></div>
                <span class="core-val">{u.toFixed(0)}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </div>

    <!-- RAM Card -->
    <div class="stat-card">
      <div class="card-header">
        <span class="card-title">RAM</span>
        <span class="card-value mono">{$ramData.usage.toFixed(1)}%</span>
      </div>
      <div class="graph-wrap">
        <MiniGraph values={$ramHistory} color="#52e07c" height={44} width={280} />
      </div>
      <div class="card-body">
        <StatBar label={t.usage} value={$ramData.usage} color="#52e07c" />
        <div class="chip-row">
          <div class="chip"><span class="chip-label">{t.used}</span><span class="chip-val">{$ramData.used_gb.toFixed(1)} GB</span></div>
          <div class="chip"><span class="chip-label">{t.total}</span><span class="chip-val">{$ramData.total_gb.toFixed(1)} GB</span></div>
          <div class="chip"><span class="chip-label">{t.free}</span><span class="chip-val">{$ramData.free_gb.toFixed(1)} GB</span></div>
        </div>
      </div>
    </div>

    <!-- Network Card -->
    <div class="stat-card">
      <div class="card-header">
        <span class="card-title">{t.network}</span>
        <span class="card-value mono">↓{$networkData.down_mb.toFixed(2)}</span>
      </div>
      <div class="graph-wrap">
        <MiniGraph values={$netDownHistory} color="#e0b852" height={44} width={280} />
      </div>
      <div class="card-body">
        <div class="net-row">
          <div class="net-item">
            <span class="net-arrow down">↓</span>
            <div>
              <div class="net-val mono">{$networkData.down_mb.toFixed(2)} <span class="net-unit">MB/s</span></div>
              <div class="net-sub">{($networkData.total_down/1048576).toFixed(0)} MB</div>
            </div>
          </div>
          <div class="net-sep"></div>
          <div class="net-item">
            <span class="net-arrow up">↑</span>
            <div>
              <div class="net-val mono">{$networkData.up_mb.toFixed(2)} <span class="net-unit">MB/s</span></div>
              <div class="net-sub">{($networkData.total_up/1048576).toFixed(0)} MB</div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Diskler -->
    <div class="stat-card">
      <div class="card-header"><span class="card-title">{t.disks}</span></div>
      <div class="card-body" style="margin-top:8px">
        {#if $diskData.disks.length === 0}
          <p class="muted-text">{t.loading}</p>
        {:else}
          {#each $diskData.disks as disk}
            <StatBar
              label={disk.name}
              value={disk.usage}
              color="auto"
              secondary="{disk.free_gb.toFixed(1)}GB / {disk.total_gb.toFixed(1)}GB"
            />
          {/each}
        {/if}
      </div>
    </div>

    <!-- Sistem Bilgisi -->
    <div class="stat-card">
      <div class="card-header"><span class="card-title">{t.system}</span></div>
      <div class="card-body" style="margin-top:8px">
        <div class="info-list">
          {#each [
            ['OS',        $sysInfo.os_version],
            [t.user, $sysInfo.username],
            [t.pc,$sysInfo.hostname],
            ['Uptime',    $sysInfo.uptime],
            ['CPU',       $cpuData.name],
          ] as [k, v]}
            <div class="info-row">
              <span class="info-key">{k}</span>
              <span class="info-val trunc">{v || '—'}</span>
            </div>
          {/each}
        </div>
      </div>
    </div>

    <!-- Saat -->
    <div class="stat-card clock-card">
      <div class="clock-time mono">{$clockData.time}</div>
      <div class="clock-date">{$clockData.day}, {$clockData.date}</div>
      <div class="clock-sec mono">{String($clockData.second).padStart(2,'0')}s</div>
    </div>
  </div>

  <!-- Media -->
  {#if $mediaData.title}
    <div class="media-bar">
      <div class="media-info">
        <span class="media-note">{$mediaData.playing ? '▶' : '⏸'}</span>
        <span class="media-title">{$mediaData.title}</span>
        <span class="media-sep">·</span>
        <span class="media-artist">{$mediaData.artist}</span>
      </div>
      <div class="media-prog-wrap">
        <div class="media-prog-fill" style="width:{$mediaData.progress}%"></div>
      </div>
    </div>
  {/if}

  <!-- Aktif widgetlar -->
  {#if $runningWidgets.length > 0}
    <div class="section">
      <h2 class="section-title">{t.runningWidgets}</h2>
      <div class="running-list">
        {#each $runningWidgets as w (w.id)}
          <div class="running-item">
            <div class="dot"></div>
            <span class="running-name">{w.name}</span>
            <span class="running-meta mono">{w.x},{w.y} · {w.width}×{w.height}</span>
            <span class="mode-tag">{w.is_pro_mode ? 'Advanced' : 'Simple'}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
.dashboard{height:100%;overflow-y:auto;padding:18px 22px;display:flex;flex-direction:column;gap:16px;contain:content;}
.page-header{display:flex;justify-content:space-between;align-items:flex-start;}
.page-title{font-size:17px;font-weight:600;color:var(--text-primary);margin-bottom:2px;}
.page-sub{font-size:11px;color:var(--text-muted);}
.header-badges{display:flex;gap:8px;}
.badge{font-size:11px;padding:3px 10px;border-radius:20px;font-weight:500;}
.badge.success{background:var(--success-dim);color:var(--success);}
.badge.neutral{background:var(--bg-card);color:var(--text-secondary);border:1px solid var(--border);}
.stats-grid{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;}
.stat-card{background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius-md);overflow:hidden;contain:layout style;}
.card-header{display:flex;justify-content:space-between;align-items:center;padding:10px 13px 6px;}
.card-title{font-size:10px;font-weight:600;text-transform:uppercase;letter-spacing:.8px;color:var(--text-secondary);}
.card-value{font-size:12px;color:var(--text-primary);}
.graph-wrap{overflow:hidden;line-height:0;}
.card-body{padding:8px 13px 12px;display:flex;flex-direction:column;gap:8px;}
.chip-row{display:flex;gap:5px;flex-wrap:wrap;}
.chip{display:flex;flex-direction:column;gap:1px;background:var(--bg-surface);border:1px solid var(--border-subtle);border-radius:var(--radius-sm);padding:4px 7px;}
.chip-label{font-size:9px;color:var(--text-muted);text-transform:uppercase;letter-spacing:.4px;}
.chip-val{font-size:11px;font-family:var(--font-mono);color:var(--text-primary);}
.core-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(72px,1fr));gap:3px;}
.core-item{display:flex;align-items:center;gap:3px;font-size:10px;font-family:var(--font-mono);}
.core-label{color:var(--text-muted);width:14px;flex-shrink:0;}
.core-track{flex:1;height:3px;background:var(--bg-surface);border-radius:2px;overflow:hidden;}
.core-fill{height:100%;border-radius:2px;transition:width .5s ease;}
.core-val{color:var(--text-secondary);width:18px;text-align:right;}
.net-row{display:flex;align-items:center;gap:10px;}
.net-item{display:flex;align-items:center;gap:7px;flex:1;}
.net-arrow{font-size:15px;font-weight:700;line-height:1;}
.net-arrow.down{color:var(--success);}
.net-arrow.up{color:var(--warning);}
.net-val{font-size:13px;color:var(--text-primary);}
.net-unit{font-size:10px;color:var(--text-muted);}
.net-sub{font-size:10px;color:var(--text-muted);margin-top:1px;}
.net-sep{width:1px;height:28px;background:var(--border);}
.muted-text{font-size:12px;color:var(--text-muted);padding:4px 0;}
.info-list{display:flex;flex-direction:column;gap:6px;}
.info-row{display:flex;justify-content:space-between;align-items:center;gap:8px;}
.info-key{font-size:11px;color:var(--text-muted);flex-shrink:0;}
.info-val{font-size:11px;color:var(--text-primary);text-align:right;max-width:150px;}
.trunc{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
.clock-card{display:flex;flex-direction:column;align-items:center;justify-content:center;padding:22px;gap:4px;background:linear-gradient(135deg,#151520,#131018);}
.media-bar{background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius-md);padding:10px 14px;display:flex;flex-direction:column;gap:6px;}
.media-info{display:flex;align-items:center;gap:7px;font-size:12px;}
.media-note{color:var(--accent);font-size:14px;}
.media-title{color:var(--text-primary);font-weight:500;flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
.media-sep{color:var(--text-muted);}
.media-artist{color:var(--text-secondary);white-space:nowrap;}
.media-prog-wrap{height:2px;background:var(--bg-card-hover);border-radius:1px;overflow:hidden;}
.media-prog-fill{height:100%;background:var(--accent);border-radius:1px;transition:width 1s linear;}
.clock-time{font-size:38px;font-weight:300;color:var(--text-primary);letter-spacing:3px;line-height:1;}
.clock-date{font-size:12px;color:var(--text-secondary);margin-top:4px;}
.clock-sec{font-size:11px;color:var(--text-muted);}
.section{display:flex;flex-direction:column;gap:8px;}
.section-title{font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.8px;color:var(--text-secondary);}
.running-list{display:flex;flex-direction:column;gap:3px;}
.running-item{display:flex;align-items:center;gap:8px;padding:7px 11px;background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius-sm);}
.dot{width:5px;height:5px;border-radius:50%;background:var(--success);box-shadow:0 0 5px var(--success);flex-shrink:0;}
.running-name{color:var(--text-primary);font-size:12px;flex:1;}
.running-meta{color:var(--text-muted);font-size:11px;}
.mode-tag{font-size:10px;padding:2px 6px;border-radius:20px;background:var(--accent-dim);color:var(--accent);}
.mono{font-family:var(--font-mono);}
</style>
