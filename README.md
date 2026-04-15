# ≋ Windy
[![EN](https://img.shields.io/badge/lang-English-blue)](README.md)
[![TR](https://img.shields.io/badge/lang-Türkçe-red)](README_TR.md) 

**Modern, open-source Windows desktop widget engine**

Inspired by Rainmeter, a high-performance widget platform written from scratch with modern technologies. Each widget is an independent transparent window.

> *"You can do anything, but you don't have to do everything."*

---

## Features

- **Two user modes** — Easy `widget.toml` or full HTML/CSS/JS freedom
- **Unlimited customization** — Any web technology can be used in Advanced Mode, including CDNs
- **Live system data** — CPU, RAM, Disk, Network, GPU, Battery, Media, Clock
- **External API support** — Widgets can fetch any HTTP endpoint
- **Inter-widget IPC** — Widgets can communicate with each other via event bus
- **Persistent storage** — SQLite-based key-value storage for each widget
- **Fullscreen hiding** — Widgets automatically hide when games/videos are open
- **Marketplace** — Download and share widgets via Windy Hub

---

## Installation

### Requirements

| Tool | Version |
|------|----------|
| Rust | ≥ 1.77 |
| Node.js | ≥ 20 |
| WebView2 | Comes pre-installed on Windows 10/11 |

### Development Mode

```bash
git clone https://github.com/ArdaCTK/windy
cd windy
npm install
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
# Output: src-tauri/target/release/bundle/
```

---

## Widget Development

Each widget is a folder. Place widgets in this directory:
```
%APPDATA%\Roaming\Windy\widgets\<widget-folder>\
```

### Simple Mode — widget.toml

```toml
[widget]
name    = "System Monitor"
version = "1.0.0"
author  = "ArdaCTK"
tags    = ["system", "minimal"]

[window]
width              = 220
height             = 140
x                  = 40
y                  = 40
transparency       = true
hide_on_fullscreen = true

[theme]
background    = "#1a1a2e90"
border_radius = 12
accent        = "#7c6fcd"

[update]
interval = 1000

[data]
sources = ["cpu", "ram", "clock"]

[[components]]
type      = "text"
value     = "CPU  {{cpu.usage}}%"
x         = 16
y         = 20
font_size = 12
color     = "#ffffffcc"

[[components]]
type             = "bar"
value            = "{{cpu.usage}}"
x                = 16
y                = 36
width            = 188
height           = 4
color            = "#7c6fcd"
background_color = "#ffffff15"
border_radius    = 2
```

### Advanced Mode — index.html

```html
<!DOCTYPE html>
<html>
<head>
  <style>
    body { background: transparent; overflow: hidden; }
  </style>
</head>
<body>
  <div id="cpu">0%</div>
  <script type="module">
    const windy = window.__windy__;

    // Live data
    windy.data.subscribe('cpu', (data) => {
      document.getElementById('cpu').textContent = data.usage.toFixed(1) + '%';
    });

    // External API
    const weather = await windy.http.get('https://api.open-meteo.com/v1/forecast', {
      params: { latitude: 38.4, longitude: 27.1, current_weather: true }
    });

    // Persistent storage
    await windy.storage.set('last_temp', weather.current_weather.temperature);
  </script>
</body>
</html>
```

---

## Template Variables

| Variable | Description |
|----------|-------------|
| `{{cpu.usage}}` | CPU usage % |
| `{{cpu.cores}}` | Core count |
| `{{ram.usage}}` | RAM usage % |
| `{{ram.used_gb}}` / `{{ram.total_gb}}` | RAM GB |
| `{{disk.C.usage}}` | C drive usage % |
| `{{disk.C.free_gb}}` | C drive free GB |
| `{{net.down_mb}}` / `{{net.up_mb}}` | Network MB/s |
| `{{gpu.usage}}` / `{{gpu.temp}}` | GPU |
| `{{battery.level}}` / `{{battery.charging}}` | Battery |
| `{{clock.time}}` / `{{clock.date}}` / `{{clock.day}}` | Clock/date |
| `{{media.title}}` / `{{media.artist}}` | Playing music |
| `{{sys.hostname}}` / `{{sys.uptime}}` | System info |

---

## Windy JS API

```js
// Data
const cpu = await windy.data.get('cpu');
const unsub = windy.data.subscribe('ram', (d) => console.log(d.usage));

// HTTP
const data = await windy.http.get('https://api.example.com/data');

// Widget control
windy.widget.setSize(300, 200);
windy.widget.setPosition(100, 50);
windy.widget.setOpacity(0.8);

// Storage
await windy.storage.set('key', 'value');
const val = await windy.storage.get('key');

// System
windy.system.openUrl('https://example.com');
windy.system.notify('Title', 'Message');
const theme = await windy.system.getTheme(); // 'dark' | 'light'

// Events
windy.on('fullscreen-enter', () => { /* ... */ });
windy.on('theme-change',     (t) => { /* ... */ });

// Inter-widget IPC
windy.ipc.emit('my-event', { data: 'hello' });
windy.ipc.on('my-event',   (d) => console.log(d));

// Media control
windy.media.play();
windy.media.next();
windy.media.setVolume(75);
```

---

## Widget Packaging

```bash
# Create .windy file (ZIP format)
cd my-widget && zip -r ../my-widget-1.0.0.windy .

# Installation: Windy Manager → Widgets → Install
# or double-click the file
```

---

## Project Structure

```
windy/
├── src-tauri/src/
│   ├── core/       Error types, SQLite settings
│   ├── data/       System data (CPU/RAM/Disk/Net/GPU/Clock...)
│   ├── widget/     Config parser, HTML renderer, manager
│   ├── system/     Fullscreen detection, tray
│   └── commands/   Tauri command handlers
├── src/            Svelte Manager UI
│   ├── routes/     Dashboard · Widgets · Marketplace · Settings
│   ├── components/ UI components
│   └── stores/     State management
└── widgets/        Example widgets
    ├── windy-clock/
    ├── windy-system/
    ├── windy-network/   ← Advanced Mode example
    ├── windy-battery/
    └── windy-date/
```

---

## Contributing

```bash
git checkout -b feature/amazing-feature
git commit -m "feat: amazing feature added"
git push origin feature/amazing-feature
# → Open Pull Request
```

---

## License

MIT © Windy Contributors
