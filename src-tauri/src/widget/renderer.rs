use super::config::*;
use uuid::Uuid;

/// widget.toml → tam HTML. data: URL olarak WebView'a beslenir.
pub fn render_simple_mode(config: &WidgetConfig) -> String {
    let theme            = &config.theme;
    let bg               = &theme.background;
    let border_col       = &theme.border;
    let br               = theme.border_radius;
    let font             = &theme.font_family;
    let accent           = &theme.accent;
    let components_html  = config.components.iter()
        .map(|c| render_component(c, theme))
        .collect::<Vec<_>>()
        .join("\n");

    format!(r#"<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<style>
*{{margin:0;padding:0;box-sizing:border-box;}}
html,body{{width:100%;height:100%;background:transparent;overflow:hidden;
  font-family:'{font}','Segoe UI',sans-serif;-webkit-font-smoothing:antialiased;}}
.wr{{width:100%;height:100%;background:{bg};border:1px solid {border_col};
  border-radius:{br}px;position:relative;overflow:hidden;--accent:{accent};}}
.wt{{position:absolute;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;
  line-height:1;user-select:none;}}
.wb-track{{position:absolute;overflow:hidden;border-radius:inherit;}}
.wb-fill{{height:100%;width:0%;transition:width .45s cubic-bezier(.4,0,.2,1),height .45s cubic-bezier(.4,0,.2,1);}}
.wc-wrap{{position:absolute;}}
.wg-wrap{{position:absolute;}}
.wclk{{position:absolute;}}
</style>
</head>
<body>
<div class="wr">
{components_html}
</div>
<script>
(function() {{
  // __windy__ initialization_script ile yüklendi.
  // API hazır değilse bekle.
  function init() {{
    const windy = window.__windy__;
    if (!windy) {{ setTimeout(init, 30); return; }}

    const graphBufs = {{}};

    // ─── Template çözümleyici ─────────────────────────────────────────────
    function resolve(tpl, data) {{
      // Kısa alan alias'ları: net → network, sys → sysinfo
      var aliasData = Object.assign({{}}, data, {{
        net:  data.network  || {{}},
        sys:  data.sysinfo  || {{}},
        disk: data.disks    || {{}},
      }});
      return tpl.replace(/\{{{{([^}}]+)\}}}}/g, (_, path) => {{
        const parts = path.trim().split('.');
        let v = aliasData;
        for (const p of parts) {{
          if (v == null) return '';
          // disk.C.usage → data.disks.disks array içinde ara
          if (p.match(/^[A-Z]$/) && Array.isArray(v?.disks)) {{
            const d = v.disks.find(x => x.name && x.name.toUpperCase().startsWith(p));
            v = d || null; continue;
          }}
          v = v[p];
        }}
        if (v == null) return '';
        if (typeof v === 'boolean') return v ? 'evet' : 'hayır';
        if (typeof v === 'number') return Number.isInteger(v) ? String(v) : v.toFixed(1);
        return String(v);
      }});
    }}

    function resolveNum(tpl, data) {{
      return parseFloat(resolve(tpl, data)) || 0;
    }}

    // ─── Güncelleme ───────────────────────────────────────────────────────
    function update(data) {{
      // Metin elemanları
      document.querySelectorAll('[data-tpl]').forEach(el => {{
        el.textContent = resolve(el.dataset.tpl, data);
      }});

      // Bar elemanları
      document.querySelectorAll('[data-bar]').forEach(el => {{
        const v   = resolveNum(el.dataset.bar, data);
        const mn  = parseFloat(el.dataset.mn  || '0');
        const mx  = parseFloat(el.dataset.mx  || '100');
        const pct = Math.max(0, Math.min(100, (v - mn) / (mx - mn) * 100));
        const fill = el.querySelector('.wb-fill');
        if (!fill) return;
        if (el.dataset.vert === '1') {{
          fill.style.width = '100%'; fill.style.height = pct + '%';
        }} else {{
          fill.style.width = pct + '%';
        }}
      }});

      // Circle elemanları
      document.querySelectorAll('[data-circ]').forEach(el => {{
        const v   = resolveNum(el.dataset.circ, data);
        const mn  = parseFloat(el.dataset.mn  || '0');
        const mx  = parseFloat(el.dataset.mx  || '100');
        const pct = Math.max(0, Math.min(1, (v - mn) / (mx - mn)));
        const r   = parseFloat(el.dataset.r   || '35');
        const sw  = parseFloat(el.dataset.sw  || '6');
        const sweep = parseFloat(el.dataset.sweep || '360');
        const circ = 2 * Math.PI * r;
        const arc  = el.querySelector('.arc-fill');
        if (arc) arc.style.strokeDasharray = `${{(pct * sweep / 360) * circ}} ${{circ}}`;
        const lbl = el.querySelector('[data-tpl]');
        if (lbl) lbl.textContent = resolve(lbl.dataset.tpl, data);
      }});

      // Graph elemanları
      document.querySelectorAll('[data-graph]').forEach(el => {{
        const id   = el.dataset.gid;
        const v    = resolveNum(el.dataset.graph, data);
        const mn   = parseFloat(el.dataset.mn  || '0');
        const mx   = parseFloat(el.dataset.mx  || '100');
        const hist = parseInt(el.dataset.hist  || '60');
        if (!graphBufs[id]) graphBufs[id] = [];
        graphBufs[id].push(Math.max(0, Math.min(1, (v - mn) / (mx - mn))));
        if (graphBufs[id].length > hist) graphBufs[id].shift();
        drawGraph(el, graphBufs[id]);
      }});

      // Analog saat
      document.querySelectorAll('[data-aclock]').forEach(el => {{
        const h = data.clock?.hour   % 12 || 0;
        const m = data.clock?.minute || 0;
        const s = data.clock?.second || 0;
        drawClock(el, h, m, s);
      }});
    }}

    function drawGraph(el, pts) {{
      const canvas = el.querySelector('canvas');
      if (!canvas) return;
      const w = canvas.width, h = canvas.height;
      const ctx = canvas.getContext('2d');
      ctx.clearRect(0, 0, w, h);
      if (pts.length < 2) return;
      const color = el.dataset.color || '#7c6fcd';
      const lw    = parseFloat(el.dataset.lw || '1.5');
      ctx.beginPath();
      ctx.strokeStyle = color;
      ctx.lineWidth   = lw;
      ctx.lineJoin    = 'round';
      pts.forEach((v, i) => {{
        const x = (i / (pts.length - 1)) * w;
        const y = h - v * h * .92;
        i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
      }});
      ctx.stroke();
      ctx.lineTo(w, h); ctx.lineTo(0, h); ctx.closePath();
      const grad = ctx.createLinearGradient(0, 0, 0, h);
      grad.addColorStop(0, color + '44'); grad.addColorStop(1, color + '00');
      ctx.fillStyle = grad; ctx.fill();
    }}

    function drawClock(el, h, m, s) {{
      const canvas = el.querySelector('canvas');
      if (!canvas) return;
      const size = canvas.width;
      const cx = size / 2, cy = size / 2, r = size / 2 - 4;
      const ctx = canvas.getContext('2d');
      ctx.clearRect(0, 0, size, size);
      const face = el.dataset.face || '#ffffff10';
      const hand = el.dataset.hand || '#ffffffcc';
      const rim  = el.dataset.rim  || '#ffffff30';
      ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI*2);
      ctx.fillStyle = face; ctx.fill();
      ctx.strokeStyle = rim; ctx.lineWidth = 1.5; ctx.stroke();
      for (let i = 0; i < 12; i++) {{
        const a = (i/12)*Math.PI*2 - Math.PI/2;
        ctx.beginPath();
        ctx.moveTo(cx + Math.cos(a)*(r-3), cy + Math.sin(a)*(r-3));
        ctx.lineTo(cx + Math.cos(a)*(r-7), cy + Math.sin(a)*(r-7));
        ctx.strokeStyle = hand; ctx.lineWidth = 1; ctx.stroke();
      }}
      const drawHand = (angle, len, lw, col) => {{
        ctx.save(); ctx.translate(cx, cy); ctx.rotate(angle);
        ctx.beginPath(); ctx.moveTo(0, 4); ctx.lineTo(0, -len);
        ctx.strokeStyle = col; ctx.lineWidth = lw; ctx.lineCap = 'round'; ctx.stroke();
        ctx.restore();
      }};
      drawHand((h/12 + m/720)*Math.PI*2 - Math.PI/2, r*.5,  2.5, hand);
      drawHand((m/60  + s/3600)*Math.PI*2 - Math.PI/2, r*.7, 1.5, hand);
      if (el.dataset.secs === '1') drawHand((s/60)*Math.PI*2 - Math.PI/2, r*.8, 1, '#e05252');
      ctx.beginPath(); ctx.arc(cx, cy, 3, 0, Math.PI*2);
      ctx.fillStyle = hand; ctx.fill();
    }}

    // Önce hemen bir kez veri çek — template'ler boş görünmesin
    windy.data.get('all').then(data => update(data)).catch(() => {{}});
    // Sonra canlı stream'e bağlan
    windy.data.subscribe('all', update);
  }}

  window.__windyInit = init;
  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', init);
  }} else {{
    init();
  }}
}})();
</script>
</body>
</html>"#)
}

// ─── Bileşen render ─────────────────────────────────────────────────────────

fn render_component(c: &Component, theme: &ThemeConfig) -> String {
    match c {
        Component::Text(c)   => render_text(c, theme),
        Component::Bar(c)    => render_bar(c, theme),
        Component::Circle(c) => render_circle(c, theme),
        Component::Image(c)  => render_image(c),
        Component::Shape(c)  => render_shape(c, theme),
        Component::Graph(c)  => render_graph(c, theme),
        Component::Clock(c)  => render_clock_analog(c, theme),
        Component::Icon(c)   => render_icon(c),
    }
}

// ─── X / Y CSS ──────────────────────────────────────────────────────────────

fn x_css(val: &Option<serde_json::Value>) -> String {
    match val {
        Some(serde_json::Value::Number(n)) => format!("left:{}px;", n.as_i64().unwrap_or(0)),
        Some(serde_json::Value::String(s)) => {
            if let Some(rv) = s.strip_prefix("right-") {
                format!("right:{}px;", rv)
            } else if s == "center" {
                "left:50%;transform:translateX(-50%);".into()
            } else {
                format!("left:{};", s)
            }
        }
        _ => "left:0;".into(),
    }
}

fn y_css(val: &Option<serde_json::Value>) -> String {
    match val {
        Some(serde_json::Value::Number(n)) => format!("top:{}px;", n.as_i64().unwrap_or(0)),
        Some(serde_json::Value::String(s)) => {
            if let Some(bv) = s.strip_prefix("bottom-") { format!("bottom:{}px;", bv) }
            else { format!("top:{};", s) }
        }
        _ => "top:0;".into(),
    }
}

fn hidden_css(h: bool) -> &'static str { if h { "display:none;" } else { "" } }

fn id_attr(id: &str) -> String {
    if id.is_empty() { String::new() } else { format!(" id=\"{}\"", id) }
}

fn escape_attr(s: &str) -> String { s.replace('"', "&quot;").replace('\'', "&#39;") }

// ─── Text ────────────────────────────────────────────────────────────────────

fn render_text(c: &TextComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let col  = if c.color.is_empty() { &theme.font_color } else { &c.color };
    let ff   = if c.font_family.is_empty() { &theme.font_family } else { &c.font_family };
    let fw   = if c.font_weight.is_empty() { "normal" } else { &c.font_weight };
    let align= if c.align.is_empty() { "left" } else { &c.align };
    let ls   = if c.letter_spacing > 0.0 { format!("letter-spacing:{}px;", c.letter_spacing) } else { String::new() };
    let mw   = c.max_width.map(|w| format!("max-width:{}px;", w)).unwrap_or_default();
    format!(
        "<div{id} class=\"wt\" data-tpl=\"{tpl}\" style=\"{x}{y}font-size:{fs}px;font-weight:{fw};font-family:'{ff}',sans-serif;color:{col};text-align:{align};{ls}{mw}{hid}z-index:{z};\">…</div>",
        id  = id_attr(&c.base.id),
        tpl = escape_attr(&c.value),
        fs  = c.font_size,
        hid = hidden_css(c.base.hidden),
        z   = c.base.z_index,
    )
}

// ─── Bar ─────────────────────────────────────────────────────────────────────

fn render_bar(c: &BarComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let col = if c.color.is_empty() { &theme.accent } else { &c.color };
    let bg  = if c.background_color.is_empty() { "#ffffff15" } else { &c.background_color };
    format!(
        "<div class=\"wb-track\" data-bar=\"{val}\" data-mn=\"{mn}\" data-mx=\"{mx}\" data-vert=\"{vert}\" \
         style=\"{x}{y}width:{w}px;height:{h}px;background:{bg};border-radius:{br}px;{hid}z-index:{z};\"> \
         <div class=\"wb-fill\" style=\"background:{col};border-radius:{br}px;\"></div></div>",
        val = escape_attr(&c.value), mn = c.min, mx = c.max,
        vert = if c.vertical { "1" } else { "0" },
        w = c.width, h = c.height, br = c.border_radius,
        hid = hidden_css(c.base.hidden), z = c.base.z_index,
    )
}

// ─── Circle ──────────────────────────────────────────────────────────────────

fn render_circle(c: &CircleComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let col = if c.color.is_empty() { &theme.accent } else { &c.color };
    let bg  = if c.background_color.is_empty() { "#ffffff15" } else { &c.background_color };
    let fc  = if c.font_color.is_empty() { &theme.font_color } else { &c.font_color };
    let sz  = (c.radius * 2 + c.stroke_width * 2) as f32;
    let r   = c.radius as f32;
    let sw  = c.stroke_width as f32;
    let circ = 2.0 * std::f32::consts::PI * r;
    let cx  = sz / 2.0; let cy = sz / 2.0;
    let lbl = if !c.label.is_empty() {
        format!("<div data-tpl=\"{tpl}\" style=\"position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);font-size:{fs}px;color:{fc};text-align:center;white-space:nowrap;\">…</div>",
            tpl=escape_attr(&c.label), fs=c.font_size)
    } else { String::new() };
    format!(
        "<div class=\"wc-wrap\" data-circ=\"{val}\" data-mn=\"{mn}\" data-mx=\"{mx}\" data-r=\"{r}\" data-sw=\"{sw}\" data-sweep=\"{sweep}\" \
         style=\"{x}{y}width:{sz}px;height:{sz}px;position:absolute;{hid}z-index:{z};\"> \
         <svg width=\"{sz}\" height=\"{sz}\" viewBox=\"0 0 {sz} {sz}\" style=\"position:absolute;top:0;left:0;\"> \
         <circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"none\" stroke=\"{bg}\" stroke-width=\"{sw}\"/> \
         <circle class=\"arc-fill\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{sw}\" \
         stroke-dasharray=\"0 {circ}\" stroke-linecap=\"round\" transform=\"rotate(-90 {cx} {cy})\"/> \
         </svg>{lbl}</div>",
        val=escape_attr(&c.value), mn=c.min, mx=c.max, sweep=c.sweep,
        hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}

// ─── Graph ───────────────────────────────────────────────────────────────────

fn render_graph(c: &GraphComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let col  = if c.color.is_empty() { theme.accent.as_str() } else { &c.color };
    let bg   = if c.background_color.is_empty() { "transparent" } else { &c.background_color };
    let gid  = if c.base.id.is_empty() {
        let uid = Uuid::new_v4().to_string().replace('-', "");
        format!("g{}", &uid[..8])
    } else { c.base.id.clone() };
    format!(
        "<div class=\"wg-wrap\" data-graph=\"{val}\" data-mn=\"{mn}\" data-mx=\"{mx}\" data-gid=\"{gid}\" \
         data-hist=\"{hist}\" data-color=\"{col}\" data-lw=\"{lw}\" \
         style=\"{x}{y}width:{w}px;height:{h}px;background:{bg};{hid}z-index:{z};\"> \
         <canvas width=\"{w}\" height=\"{h}\" style=\"display:block;\"></canvas></div>",
        val=escape_attr(&c.value), mn=c.min, mx=c.max, hist=c.history, lw=c.line_width,
        w=c.width, h=c.height, hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}

// ─── Clock ───────────────────────────────────────────────────────────────────

fn render_clock_analog(c: &ClockComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let hand = if c.hand_color.is_empty() { theme.font_color.as_str() } else { &c.hand_color };
    let face = if c.face_color.is_empty() { "#ffffff10" } else { &c.face_color };
    let rim  = if c.color.is_empty() { "#ffffff30" } else { &c.color };
    let sz   = c.size;
    let secs = if c.show_seconds { "1" } else { "0" };
    format!(
        "<div class=\"wclk\" data-aclock data-face=\"{face}\" data-hand=\"{hand}\" data-rim=\"{rim}\" data-secs=\"{secs}\" \
         style=\"{x}{y}width:{sz}px;height:{sz}px;position:absolute;{hid}z-index:{z};\"> \
         <canvas width=\"{sz}\" height=\"{sz}\"></canvas></div>",
        hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}

// ─── Image ───────────────────────────────────────────────────────────────────

fn render_image(c: &ImageComponent) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let fit = if c.object_fit.is_empty() { "cover" } else { &c.object_fit };
    let op  = c.opacity.map(|o| format!("opacity:{};", o)).unwrap_or_default();
    format!(
        "<img src=\"{}\" style=\"position:absolute;{x}{y}width:{}px;height:{}px;border-radius:{}px;object-fit:{fit};{op}{hid}z-index:{z};\"/>",
        c.src, c.width, c.height, c.border_radius,
        hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}

// ─── Shape ───────────────────────────────────────────────────────────────────

fn render_shape(c: &ShapeComponent, theme: &ThemeConfig) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let col = if c.color.is_empty() { theme.accent.as_str() } else { &c.color };
    let bc  = if c.border.is_empty() { "transparent" } else { &c.border };
    let op  = c.opacity.map(|o| format!("opacity:{};", o)).unwrap_or_default();
    let br  = match c.shape.as_str() {
        "circle"|"ellipse" => "border-radius:50%;".to_string(),
        _ => format!("border-radius:{}px;", c.border_radius),
    };
    let w = c.width.map(|v| format!("width:{}px;", v)).unwrap_or_default();
    let h = c.height.map(|v| format!("height:{}px;", v)).unwrap_or_default();
    format!(
        "<div style=\"position:absolute;{x}{y}{w}{h}background:{col};border:{}px solid {bc};{br}{op}{hid}z-index:{z};\"></div>",
        c.border_width, hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}

// ─── Icon ────────────────────────────────────────────────────────────────────

fn render_icon(c: &IconComponent) -> String {
    let x = x_css(&c.base.x); let y = y_css(&c.base.y);
    let op = c.opacity.map(|o| format!("opacity:{};", o)).unwrap_or_default();
    format!(
        "<img src=\"{}\" style=\"position:absolute;{x}{y}width:{s}px;height:{s}px;{op}{hid}z-index:{z};\"/>",
        c.src, s=c.size, hid=hidden_css(c.base.hidden), z=c.base.z_index,
    )
}
