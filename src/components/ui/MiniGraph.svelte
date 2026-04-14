<script lang="ts">
  let {
    values = [] as number[],
    color  = '#7c6fcd',
    fill   = true,
    height = 40,
    width  = 120,
    max    = 100,
    min    = 0,
  } = $props();

  let canvas: HTMLCanvasElement;
  let lastLen = -1;
  let lastVal = -1;

  $effect(() => {
    // Değer değişmediyse çizme (identity check)
    const curVal = values[values.length - 1] ?? 0;
    if (!canvas || (values.length === lastLen && curVal === lastVal)) return;
    lastLen = values.length;
    lastVal = curVal;

    const ctx = canvas.getContext('2d')!;
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    if (values.length < 2) return;

    const range = max - min || 1;
    const pts = values.map((v, i) => ({
      x: (i / (values.length - 1)) * w,
      y: h - ((v - min) / range) * (h * 0.92),
    }));

    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (let i = 1; i < pts.length; i++) {
      const cpx = (pts[i-1].x + pts[i].x) / 2;
      ctx.bezierCurveTo(cpx, pts[i-1].y, cpx, pts[i].y, pts[i].x, pts[i].y);
    }
    ctx.strokeStyle = color;
    ctx.lineWidth   = 1.5;
    ctx.lineJoin    = 'round';
    ctx.stroke();

    if (fill) {
      ctx.lineTo(w, h);
      ctx.lineTo(0, h);
      ctx.closePath();
      const grad = ctx.createLinearGradient(0, 0, 0, h);
      grad.addColorStop(0, color + '55');
      grad.addColorStop(1, color + '00');
      ctx.fillStyle = grad;
      ctx.fill();
    }
  });
</script>

<canvas
  bind:this={canvas}
  {width}
  {height}
  style="display:block;width:{width}px;height:{height}px;"
></canvas>
