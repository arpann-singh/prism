<p align="center"><img src="docs/images/prism-banner.webp" width="100%" alt="Prism: floating glass islands, Start, Home panel and custom setup"></p>
<h1 align="center">Prism</h1>
<p align="center">A fast, native Rust glass shell for Windows 11, maintained by <a href="https://github.com/arpann-singh">arpann-singh</a>.</p>
<p align="center"><a href="https://github.com/arpann-singh/prism/releases/latest">Download prism.exe</a> · <a href="CHANGELOG.md">Changelog</a> · <a href="docs/DESIGN.md">Architecture</a></p>

Prism replaces the Windows 11 Taskbar, Start menu, `Alt+Tab` window switcher, `Win+V` clipboard, and Quick Settings with a lightweight, native Rust shell rendered directly by the Windows **DirectComposition** compositor. No browser engine, no Electron, no telemetry, and no background account required.

> **Safe trial & taskbar guard:** Run `prism.exe --try` to test Prism alongside your normal Windows taskbar with zero system changes. In full mode, a tiny guard process automatically restores your Windows taskbar if Prism ever exits or is killed (or run `prism.exe --restore`).

![Dark theme: quick settings, home panel and Start above the bar](docs/images/prism-dark-theme.jpg)

---

## Visual Tour

| Custom 5-Step Animated Setup Wizard | Home Panel & Greeting Glance |
|---|---|
| ![5-step animated setup wizard with license agreement and mini-bar preview](docs/images/prism-setup-wizard.png) | ![Home panel with greeting glance, music, timer, stash, to-dos, scratchpad and calendar](docs/images/prism-home-panel.png) |

| Bar & Applications Dock Settings | Discord & Antigravity Alert Settings |
|---|---|
| ![Bar and Applications dock settings](docs/images/prism-bar-settings.png) | ![Discord and Antigravity alert settings](docs/images/prism-discord-antigravity-settings.png) |

| Light Theme & Weather | Clipboard History (`Win+V`) & Screenshot Stash |
|---|---|
| ![Light theme: weather, home panel and Start](docs/images/prism-light-theme.jpg) | ![Clipboard list and screenshot preview in the pill](docs/images/prism-clipboard-stash.jpg) |

---

## Features & Tools

### 1. Floating Bar & Edge-Dockable Applications Dock
- **Applications Dock Place (`Settings → Bar → Apps`):** Separate your Applications dock from the Widgets + Pill bar so pinned apps and widgets never crowd each other out:
  - **Inline:** Classic single-row bar.
  - **Above bar:** Dual-layer bottom bar—Widgets + Pill on the base row, full-width Applications dock floating above it.
  - **Top / Left / Right:** Place the Applications dock centered on the Top, Left (vertical), or Right (vertical) screen edge.
- **Swap Dock & Widgets on Hover & Auto-Hide Delay:** When enabled, hovering the Applications dock edge pops out **only** the Applications dock (with springy edge animation and configurable **Instant / 400 ms / 800 ms** auto-hide delay), while touching the bottom/top edge shows **only** the Widgets + Pill bar. Pressing `Win` automatically reveals the Applications dock and anchors Start beside it.
- **Vertical & Horizontal Dock Magnification:** Smooth pointer magnification wave across both horizontal bars and Left/Right vertical Applications docks.
- **Pinned App Folders & Per-Monitor Compact Mode:** Group pinned apps into expandable **App Folders** (`Settings → Bar → App Folders`), toggle **Compact on this display** per monitor, **Protect pinned apps**, enable **Two-row pinned apps**, or scroll horizontally over the Applications island.
- **Hot Corners & Bar Scroll Gestures:** Top-left (`Alt+Tab`), Top-right (`Home`), Bottom-right (`Show Desktop`), plus scroll on Status/Pill for **Volume**, `Shift+Scroll` for **Screen Brightness**, and `Ctrl+Scroll` to **Switch Virtual Desktops**.

### 2. The Center Pill & Home Panel
- **Greeting Glance (`Settings → Home panel`):** Shows your greeting alongside pending to-do count, unread alerts, and completed Pomodoro focus cycles.
- **Media & Sound Wave:** Live album art, playback controls, audio spectrum visualizer, and middle-click/scroll audio output switching in the pill.
- **Timer, Pomodoro Focus & Quiet Mode:** Built-in countdown presets, natural-language timer (`timer 10`), focus cycle tracking, optional **Focus mode quiet**, and **UI chimes**.
- **Stash, To-Dos, Sticky Scratchpad, Notifications & Calendar:** Drag-and-drop file/text stash, persistent to-do list, auto-saved **Quick Sticky Scratchpad** (`scratchpad.txt`), Windows notification center, and `.ics` calendar with natural-language quick add (e.g. `"Dentist at 3 pm tomorrow"`).

### 3. PrintScreen (`PrtSc`) & Screenshot Suite
Press `PrtSc` to open Prism's glass **Screenshot Menu** (`Shift+PrtSc` repeats your last capture; `Alt+PrtSc` captures the active window):
- **Capture Modes:**
  - **Prism Region:** Native borderless freeze-frame selector with live `W×H` dimensions, `8x` pixel zoom loupe, and `#RRGGBB` hex readout under the cursor.
  - **Full Screen**, **Window**, **All Displays** (panoramic multi-monitor stitch), **3s Snip**, **Scroll** (`PageDown` multi-frame vertical stitch), and **GIF Clip (3s)** (animated GIF89a saved to `Pictures\Prism Captures\`).
- **Capture Preview (`What::Shot`) Tools:**
  - **Live Text & Search:** Clickable offline OCR (`Windows.Media.Ocr`) word boxes, instant search highlighting, 1-click word copy, and clickable detected URLs.
  - **Smart Actions:** **Auto-blur secrets** (emails, API keys, IPv4 addresses), **Extract Palette** (top 5 `#RRGGBB` swatches), **Share-ready Card** (accent gradient frame), **Pin to Screen** (draggable always-on-top floating window), **Before/After Compare**, **Translate (OCR)**, **Copy Markdown**, **Copy Base64 URI**, and **Copy for Discord**.
  - **Auto-Save, Watermark & Cleanup:** Auto-saves to `Pictures\Prism Captures\` with metadata stripped, optional subtle Prism badge (`Settings → Alerts → Screenshot watermark`), and 30-day automatic cleanup.

### 4. System, Developer & Hardware Islands
Enable and reorder any island under **Settings → Bar → Islands** (or drag islands directly on the bar):

| Island | What it shows & does |
|---|---|
| **GPU & VRAM** | Live DXGI video memory usage, budget, and GPU adapter name |
| **Processor (CPU)** | Live CPU load % and 30-sample sparkline chart + top processes |
| **Memory** | RAM utilization ring, used/total bytes, and top memory processes |
| **Disks** | Free space or live disk activity % per drive |
| **Network** | Live download/upload throughput (`↓` / `↑`) |
| **Dev Ports & Containers** | Active local TCP listening ports (`>= 1024`) with 1-click `localhost` launch, plus running **WSL distros** and **Docker containers** |
| **Git** | Live Git branch and uncommitted dirty file count for your configured repository |
| **Virtual Desktops** | Quick previous/next virtual desktop switcher buttons |
| **Custom Command** | In-app command & label editor (`Settings → Bar`), live output on the bar, and **Run & Notify** build completion toast |
| **AI Limits** | Ring gauges & reset countdowns for Antigravity, T3 Code, Claude Code, Codex, and custom feeds + **Recent Antigravity Artifacts** quick-viewer |
| **Discord** | Standalone Discord island with live voice-activity waveform and unread badge |
| **GitHub** | Public GitHub contribution count and 7-day activity squares |
| **Screen Time** | Daily app usage breakdown |
| **Wallpaper** | Quick wallpaper switcher |
| **Privacy Guard & Bluetooth** | Amber Status/Pill alert when mic or camera is active (with 1-click End Task), plus Bluetooth device battery `%` in Quick Settings (`Win+A`) |

### 5. Discord Integrations (`Settings → Alerts → Discord`)
- **Standalone Discord Island & Call Widget:** Separate **Discord** bar island with live voice-activity bars, plus a floating **Discord Call** mini-screen with a live DWM video preview of your Discord window.
- **Voice & Audio Controls:** Inline **Mute**, **Deafen**, and **Video** buttons (`Ctrl+Shift+M/D/V`), plus an embedded **Per-App Discord Volume Slider**.
- **Direct Discord Local IPC (`discord-ipc-0`) & Webhook Quick Message:** Connect directly via your Discord Developer **Client ID**, filter chat alerts (`All`, `DMs & mentions`, `Quiet`), and send quick messages straight from **Discord Call** using `feeds.discord_webhook`.

### 6. Antigravity Integrations (`Settings → Alerts` & `Settings → AI limits`)
- **Antigravity Agent Pill & Artifact Quick-Viewer:** Monitors `%USERPROFILE%\.gemini\antigravity\brain`, shows `Antigravity: Active` in the pill while an agent works, and surfaces recent `.md` / `.png` / `.jpg` artifacts in **AI limits** for 1-click open.
- **Start Search Launcher (`agy`):** Type `agy` (or `agy <filter>`) in Start search to browse and open recent Antigravity conversation workspaces.
- **Antigravity Model Limits:** Reads `%USERPROFILE%\.gemini\antigravity\limits.json` into the **AI limits** island:
  ```json
  {
    "name": "Antigravity",
    "windows": [
      { "label": "Gemini Pro", "used": 35, "of": 100, "resets_at": "2026-12-29" }
    ]
  }
  ```

### 7. Start, Search, Gaming, Backup & System Tools
- **Math, Unit & Developer Conversions:** Type calculations (`2*(3+4)`, `15% of 80`), unit conversions (`100 km to mi`, `72f to c`, `10 kg in lb`, `4 gb to mb`), or hex/decimal (`0xff`, `255 to hex`) directly in Start.
- **Custom Search Bangs & Workspace Profiles:** Built-in bangs (`yt`, `gh`, `wiki`, `maps`) + 1-click workspace profile layouts from Start.
- **`Alt+Tab` Window Switcher, PiP & Quick Snap:** Live window previews with type-to-filter, number shortcuts, `Delete` to close, **Always-on-Top PiP** pin, and 1-click **Snap Left / Maximize / Snap Right** buttons.
- **Gaming & Power:** **Step aside for games** + **Auto power plan for games** (switches to High Performance while a game runs and restores Balanced on exit).
- **Theme Presets, Startup Manager, Backup & Diagnostics:** 1-click theme presets (`OLED Dark`, `Frosted Glass`, `Minimalist`, `Vibrant`), **Startup Apps Manager** (`Settings → General`), **High Priority** startup toggle, **Config Backup & Restore**, and **Live Diagnostics / Crash Viewer** (`Settings → About`).

---

## Keyboard Shortcuts

| Keys | Action |
|---|---|
| `Win` or `Ctrl+Esc` | Open Start & search (centered on your Applications dock) |
| `Win+1` … `Win+9` | Open/switch to that app (`+ Shift` for a new window) |
| `Win+A` | Quick settings (Wi-Fi, Bluetooth, Sound, Brightness, Power, Tray) |
| `Win+N` | Notifications in the Home panel |
| `Win+V` | Clipboard history (text, links, colors, files, images) |
| `Win+Ctrl+V` | Per-app volume mixer & audio output switcher |
| `Win+B` | Focus notification-area tray icons in Quick settings |
| `Win+T` | Cycle keyboard focus through Start, Quick Settings, and Home |
| `PrtSc` | Toggle Prism Screenshot Menu (`Shift+PrtSc` repeats, `Alt+PrtSc` grabs window) |
| `Alt+Tab` | Live window switcher with filter, PiP pin & quick-snap buttons |

*(Each shortcut can be handed back to Windows individually in **Settings → Keys**.)*

---

## Getting Started & CLI Usage

Download **`prism.exe`** from the [latest GitHub Release](https://github.com/arpann-singh/prism/releases/latest):

```powershell
prism.exe --try         # Run safely beside the Windows taskbar (no hotkeys taken)
prism.exe --install     # Install to %LOCALAPPDATA%\Programs\Prism + Start Menu shortcut
prism.exe               # Run as full taskbar replacement
prism.exe --quit        # Quit Prism and restore the Windows taskbar
prism.exe --restore     # Emergency restore of the Windows taskbar
prism.exe --uninstall   # Cleanly uninstall Prism
```

Settings and local data live in `%LOCALAPPDATA%\Prism\config.toml`.

### Building from Source
Requires Windows 11 (x64), [Rust](https://rustup.rs) (1.90+), and the Visual Studio C++ Build Tools:

```powershell
cargo test --workspace
cargo build -p smooth-shell --profile fast   # Fast optimized build -> target\fast\prism.exe
cargo build -p smooth-shell --release        # Full LTO release build -> target\release\prism.exe
```

---

## Codebase Structure

| Crate | Purpose |
|---|---|
| [`crates/motion`](crates/motion) | Interruptible spring physics & motion curves |
| [`crates/shapes`](crates/shapes) | Color math, wallpaper palette extraction, and geometry |
| [`crates/compose`](crates/compose) | DirectComposition glass, shadows, text, and thumbnails |
| [`crates/core`](crates/core) | Pure unit-tested state, config, search, conversions, i18n, and parsers |
| [`crates/platform`](crates/platform) | Win32/WinRT integrations (windows, DXGI, audio, media, Discord IPC, tray) |
| [`crates/shell`](crates/shell) | The `prism.exe` shell, overlay, views, and input loop |

---

## Licence

- **Prism** is free software under the [GNU GPL v3.0](LICENSE) (`GPL-3.0-only`), maintained by [arpann-singh](https://github.com/arpann-singh).
- `motion`, `shapes`, and `compose` crates are dual-licensed under **MIT or Apache-2.0**.
- Weather data by [Open-Meteo](https://open-meteo.com) (CC BY 4.0).
- Independent open-source project, not affiliated with or endorsed by Microsoft or Discord.
