<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Prism: floating glass islands and dynamic center pill over Windows 11 wallpapers"></p>
<h1 align="center">Prism</h1>
<p align="center">A fast, native Rust glass shell for Windows 11 — custom fork of <a href="https://github.com/fursonek/smooth">Smooth</a>, maintained by <a href="https://github.com/arpann-singh">arpann-singh</a>.</p>
<p align="center"><a href="https://github.com/arpann-singh/prism/releases/latest">Download prism.exe</a> · <a href="CHANGELOG.md">Changelog</a> · <a href="docs/DESIGN.md">Architecture</a></p>

Prism replaces the Windows 11 Taskbar, Start menu, `Alt+Tab` window switcher, `Win+V` clipboard, and Quick Settings with a lightweight, native Rust shell rendered directly by the Windows **DirectComposition** compositor. No browser engine, no Electron, no telemetry, and no background account required.

> **Safe trial & taskbar guard:** Run `prism.exe --try` to test Prism alongside your normal Windows taskbar with zero system changes. In full mode, a tiny guard process automatically restores your Windows taskbar if Prism ever exits or is killed (or run `prism.exe --restore`).

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

---

## Visual Tour

| Custom 4-Step Animated Setup Wizard | Home Panel & Greeting Glance |
|---|---|
| ![4-step animated setup wizard with live mini-bar preview](docs/images/setup.png) | ![Home panel with greeting glance, music, timer, stash, to-dos and calendar](docs/images/home-panel.png) |

| Bar & Applications Dock Settings | Discord & Antigravity Alert Settings |
|---|---|
| ![Bar and Applications dock settings](docs/images/settings-bar.png) | ![Discord and Antigravity alert settings](docs/images/settings-alerts.png) |

| Light Theme & Weather | Clipboard History (`Win+V`) & Screenshot Stash |
|---|---|
| ![Light theme: weather, home panel and Start](docs/images/light.jpg) | ![Clipboard list and screenshot preview in the pill](docs/images/clipboard.jpg) |

---

## Features & Tools

### 1. Floating Bar & Edge-Dockable Applications Dock
- **Applications Dock Place (`Settings → Bar → Apps`):** Separate your Applications dock from the Widgets + Pill bar so pinned apps and widgets never crowd each other out:
  - **Inline:** Classic single-row bar.
  - **Above bar:** Dual-layer bottom bar—Widgets + Pill on the base row, full-width Applications dock floating above it.
  - **Top / Left / Right:** Place the Applications dock centered on the Top, Left (vertical), or Right (vertical) screen edge.
- **Swap Dock & Widgets on Hover:** When enabled, hovering the Applications dock edge pops out **only** the Applications dock (with springy edge animation), while hovering the Widgets bar shows **only** the Widgets + Pill bar. Pressing the `Win` key automatically reveals the Applications dock and centers Start right beside it.
- **Full-View Pinned Apps Controls:**
  - **Protect pinned apps:** Reserves space for pinned apps before optional widgets crowd them out.
  - **Two-row pinned apps:** Stacks pinned apps in 2 compact rows inside the bar height, doubling visible apps.
  - **Horizontal mouse-wheel scroll** over the Applications island + a **5-column Applications launcher widget** showing all pinned and running apps with window counts.

### 2. The Center Pill & Home Panel
- **Greeting Glance (`Settings → Home panel`):** Shows your greeting alongside pending to-do count, unread alerts, and completed Pomodoro focus cycles.
- **Media & Sound Wave:** Live album art, playback controls, and audio spectrum visualizer in the pill.
- **Timer & Pomodoro Focus:** Built-in countdown presets, natural-language timer (`timer 10`), and focus cycle tracking.
- **Stash, To-Dos, Notifications & Calendar:** Drag-and-drop file/text stash, persistent to-do list, Windows notification center, and `.ics` calendar with natural-language quick add (e.g. `"Dentist at 3 pm tomorrow"`).

### 3. System & Developer Islands
Enable and reorder any island under **Settings → Bar → Islands** (or drag islands directly on the bar):

| Island | What it shows & does |
|---|---|
| **GPU & VRAM** | Live DXGI video memory usage, budget, and GPU adapter name |
| **Processor (CPU)** | Live CPU load % and 30-sample sparkline chart + top processes |
| **Memory** | RAM utilization ring, used/total bytes, and top memory processes |
| **Disks** | Free space or live disk activity % per drive |
| **Network** | Live download/upload throughput (`↓` / `↑`) |
| **Dev Ports** | Lists active local TCP listening ports (`>= 1024`) with process names and 1-click `http://localhost:<port>` launch |
| **Virtual Desktops** | Quick previous/next virtual desktop switcher buttons |
| **Custom Command** | Runs `bar.custom_cmd` from `config.toml` and displays its live output on the bar |
| **AI Limits** | Ring gauges & reset countdowns for Antigravity, T3 Code, Claude Code, Codex, and custom JSON/HTTPS feeds |
| **GitHub** | Public GitHub contribution count and 7-day activity squares |
| **Screen Time** | Daily app usage breakdown |
| **Wallpaper** | Quick wallpaper switcher |

### 4. Discord Integrations (`Settings → Alerts → Discord`)
- **Discord Voice Pill & Live Call Video Widget:** Automatically detects when Discord uses your microphone, displays a **Discord Voice** pill with inline **Mute**, **Deafen**, and **Video** buttons, and opens a floating **Discord Call** mini-screen with a live DWM video preview of your Discord window.
- **Direct Discord Local IPC (`discord-ipc-0`):** Enter your Discord Developer Application **Client ID** in **Settings → Alerts → Discord** to connect directly to your running Discord client over Windows named pipes.
- **Configurable Discord Keybinds:** Customize **Mute** (`Ctrl+Shift+M`), **Deafen** (`Ctrl+Shift+D`), and **Video** (`Ctrl+Shift+V`) shortcuts.
- **Chat Alert Filter & Unread Badge:** Filter Discord notifications in the pill (`All`, `DMs & mentions`, or `Quiet`) and highlight Discord's bar icon when unread alerts arrive.
- **Screenshot Helper & Webhook Quick-Send:** 1-click **"Copy for Discord"** on screenshot previews, plus optional `feeds.discord_webhook` support to send copied snippets straight from the Stash.

### 5. Antigravity Integrations (`Settings → Alerts` & `Settings → AI limits`)
- **Antigravity Agent Pill:** Monitors `%USERPROFILE%\.gemini\antigravity\brain` and displays `Antigravity: Active` in the center pill while an agent is working.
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

### 6. Start, Search, Conversions & Window Management
- **Math, Unit & Developer Conversions:** Type calculations (`2*(3+4)`, `15% of 80`), unit conversions (`100 km to mi`, `72f to c`, `10 kg in lb`, `4 gb to mb`), or hex/decimal (`0xff`, `255 to hex`) directly in Start.
- **Custom Search Bangs:** Use built-in bangs (`yt`, `gh`, `wiki`, `maps`) or define your own in `config.toml` under `[search.bangs]`.
- **`Alt+Tab` Window Switcher & Quick Snap:** Live window previews with type-to-filter, number shortcuts, `Delete` to close, and 1-click **Snap Left / Maximize / Snap Right** buttons on the selected window.
- **Appearance Controls (`Settings → Look`):** Dark/Light/Auto themes, Live/Wallpaper/Solid glass, Tint slider, **Corner radius** override (`Auto`, `Sharp`, `Soft`, `Round`), **Compact bar** mode, and Springy/Calm motion styles.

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
| `Alt+Tab` | Live window switcher with filter & quick-snap buttons |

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

Settings and local data live in `%LOCALAPPDATA%\Prism\config.toml` (with upstream `fursonek/smooth` auto-updates disabled in this fork).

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

## Licence & Attribution

- **Prism** is free software under the [GNU GPL v3.0](LICENSE) (`GPL-3.0-only`), forked from [fursonek/smooth](https://github.com/fursonek/smooth) and maintained by [arpann-singh](https://github.com/arpann-singh).
- `motion`, `shapes`, and `compose` crates are dual-licensed under **MIT or Apache-2.0**.
- Weather data by [Open-Meteo](https://open-meteo.com) (CC BY 4.0).
- Independent open-source project, not affiliated with or endorsed by Microsoft or Discord.
