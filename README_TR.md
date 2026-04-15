# ≋ Windy

**Modern, açık kaynaklı Windows masaüstü widget motoru**

Rainmeter'dan ilham alan, sıfırdan modern teknolojilerle yazılmış performanslı bir widget platformu. Her widget bağımsız bir şeffaf penceredir.

> *"Her şeyi yapabilirsin, ama yapmak zorunda değilsin."*

---

## Özellikler

- **İki kullanıcı modu** — Kolay `widget.toml` veya tam HTML/CSS/JS özgürlüğü
- **Sınırsız özelleştirme** — Gelişmiş modda CDN dahil her web teknolojisi kullanılabilir
- **Canlı sistem verisi** — CPU, RAM, Disk, Ağ, GPU, Batarya, Medya, Saat
- **Harici API desteği** — Widgetlar dilediğiniz HTTP endpoint'ini çekebilir
- **Widget-arası IPC** — Event bus ile widgetlar birbirleriyle haberleşebilir
- **Kalıcı storage** — Her widget için SQLite tabanlı key-value depolama
- **Tam ekran gizleme** — Oyun/video açıkken widgetlar otomatik gizlenir
- **Marketplace** — Windy Hub üzerinden widget indirme ve paylaşma

---

## Kurulum

### Gereksinimler

| Araç | Versiyon |
|------|----------|
| Rust | ≥ 1.77 |
| Node.js | ≥ 20 |
| WebView2 | Windows 10/11'de yüklü gelir |

### Geliştirme Modu

```bash
git clone https://github.com/ArdaCTK/windy
cd windy
npm install
npm run tauri dev
```

### Üretim Derlemesi

```bash
npm run tauri build
# Çıktı: src-tauri/target/release/bundle/
```

---

## Widget Geliştirme

Her widget bir klasördür. Widgetları şu dizine koyun:
```
%APPDATA%\Roaming\Windy\widgets\<widget-klasörü>\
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

    // Canlı veri
    windy.data.subscribe('cpu', (data) => {
      document.getElementById('cpu').textContent = data.usage.toFixed(1) + '%';
    });

    // Harici API
    const weather = await windy.http.get('https://api.open-meteo.com/v1/forecast', {
      params: { latitude: 38.4, longitude: 27.1, current_weather: true }
    });

    // Kalıcı storage
    await windy.storage.set('last_temp', weather.current_weather.temperature);
  </script>
</body>
</html>
```

---

## Şablon Değişkenleri

| Değişken | Açıklama |
|----------|----------|
| `{{cpu.usage}}` | CPU kullanımı % |
| `{{cpu.cores}}` | Çekirdek sayısı |
| `{{ram.usage}}` | RAM kullanımı % |
| `{{ram.used_gb}}` / `{{ram.total_gb}}` | RAM GB |
| `{{disk.C.usage}}` | C diski kullanım % |
| `{{disk.C.free_gb}}` | C diski boş GB |
| `{{net.down_mb}}` / `{{net.up_mb}}` | Ağ MB/s |
| `{{gpu.usage}}` / `{{gpu.temp}}` | GPU |
| `{{battery.level}}` / `{{battery.charging}}` | Batarya |
| `{{clock.time}}` / `{{clock.date}}` / `{{clock.day}}` | Saat/tarih |
| `{{media.title}}` / `{{media.artist}}` | Çalan müzik |
| `{{sys.hostname}}` / `{{sys.uptime}}` | Sistem bilgisi |

---

## Windy JS API

```js
// Veri
const cpu = await windy.data.get('cpu');
const unsub = windy.data.subscribe('ram', (d) => console.log(d.usage));

// HTTP
const data = await windy.http.get('https://api.example.com/data');

// Widget kontrolü
windy.widget.setSize(300, 200);
windy.widget.setPosition(100, 50);
windy.widget.setOpacity(0.8);

// Storage
await windy.storage.set('key', 'value');
const val = await windy.storage.get('key');

// Sistem
windy.system.openUrl('https://example.com');
windy.system.notify('Başlık', 'Mesaj');
const theme = await windy.system.getTheme(); // 'dark' | 'light'

// Olaylar
windy.on('fullscreen-enter', () => { /* ... */ });
windy.on('theme-change',     (t) => { /* ... */ });

// Widget-arası IPC
windy.ipc.emit('my-event', { data: 'hello' });
windy.ipc.on('my-event',   (d) => console.log(d));

// Medya kontrolü
windy.media.play();
windy.media.next();
windy.media.setVolume(75);
```

---

## Widget Paketleme

```bash
# .windy dosyası oluştur (ZIP formatı)
cd my-widget && zip -r ../my-widget-1.0.0.windy .

# Kurulum: Windy Manager → Widgetlar → Yükle
# veya dosyaya çift tıkla
```

---

## Proje Yapısı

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
│   ├── components/ UI bileşenleri
│   └── stores/     State yönetimi
└── widgets/        Örnek widgetlar
    ├── windy-clock/
    ├── windy-system/
    ├── windy-network/   ← Advanced Mode örneği
    ├── windy-battery/
    └── windy-date/
```

---

## Katkı

```bash
git checkout -b feature/harika-ozellik
git commit -m "feat: harika özellik eklendi"
git push origin feature/harika-ozellik
# → Pull Request aç
```

---

## Lisans

MIT © Windy Contributors
