<script lang="ts">
  let {
    label = '',
    value = 0,
    max = 100,
    unit = '%',
    color = 'var(--accent)',
    secondary = '',
  } = $props();

  const pct = $derived(Math.max(0, Math.min(100, (value / max) * 100)));

  function barColor(p: number, c: string) {
    if (c !== 'auto') return c;
    if (p >= 85) return 'var(--danger)';
    if (p >= 65) return 'var(--warning)';
    return 'var(--accent)';
  }
</script>

<div class="stat-bar">
  <div class="stat-row">
    <span class="stat-label">{label}</span>
    <span class="stat-value">
      {typeof value === 'number' ? value.toFixed(value < 10 ? 1 : 0) : value}{unit}
      {#if secondary}<span class="stat-secondary">{secondary}</span>{/if}
    </span>
  </div>
  <div class="track">
    <div class="fill" style="width:{pct}%; background:{barColor(pct, color)};"></div>
  </div>
</div>

<style>
  .stat-bar { display: flex; flex-direction: column; gap: 5px; }

  .stat-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  .stat-label {
    font-size: 11px;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.6px;
    font-weight: 500;
  }

  .stat-value {
    font-size: 12px;
    font-family: var(--font-mono);
    color: var(--text-primary);
  }

  .stat-secondary {
    color: var(--text-muted);
    font-size: 11px;
    margin-left: 4px;
  }

  .track {
    height: 3px;
    background: var(--bg-card-hover);
    border-radius: 2px;
    overflow: hidden;
  }

  .fill {
    height: 100%;
    border-radius: 2px;
    transition: width 0.4s cubic-bezier(0.4,0,0.2,1);
  }
</style>
