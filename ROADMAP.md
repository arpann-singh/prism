# Prism Roadmap & Enhancement Ideas

A living checklist of planned enhancements, add-ons, and power-user features for **Prism**.

---

## 1. Productivity & Window Management
- [x] **1-Click Workspace Profiles:** Save favorite app + window-snap layouts (*Dev*, *Gaming*, *Study*) and launch/arrange them in one click from Start.
- [x] **Screenshot OCR (Copy Text from Images):** Use Windows' built-in `Windows.Media.Ocr` API inside the Stash / Screenshot preview to copy text from any screenshot offline.
- [ ] **Quick-Note Floating Scratchpad:** Persistent sticky note inside the Home panel (`Ctrl+Shift+N`) for fast jotting without opening another app.
- [x] **Always-on-Top / PiP Window Pin:** Pin any window (video, chat, terminal) as always-on-top directly from `Alt+Tab` or window previews.
- [x] **Hot Corners:** Assign actions to screen corners (e.g., top-left = `Alt+Tab`, top-right = `Notifications`, bottom-right = `Show Desktop`).

## 2. Edge-Dock & Bar Polish
- [ ] **Vertical Dock Magnification:** Smooth pointer magnification wave on **Left** and **Right** vertical Applications docks.
- [ ] **Dock Auto-Hide Delay:** Configurable delay (`300ms` / `500ms` / `1s`) before the edge dock hides so quick diagonal mouse movements don't dismiss it.
- [x] **One-Click Theme Presets:** Built-in look presets in **Settings → Look** (`OLED Dark`, `Frosted Glass`, `Minimalist`, `Vibrant`) + JSON export/import.
- [ ] **Pinned App Folders / Groups:** Group related pinned apps (*Dev*, *Social*, *Media*) into expandable bar tiles.
- [ ] **Trackpad / Bar Edge-Swipe Gestures:** Scroll or swipe on the Status/Pill area to switch virtual desktops or adjust screen brightness.

## 3. Hardware, Audio & Privacy
- [ ] **Bluetooth Device Battery %:** Show battery levels for connected Bluetooth headphones, mice, and controllers in Quick Settings (`Win+A`) and Status.
- [x] **Audio Output Quick-Switch:** Middle-click or hover-scroll on the Status volume icon to cycle between Headphones and Speakers instantly.
- [x] **Privacy Guard Alert:** Flash an amber ring on the pill whenever a background app accesses your **Camera** or **Microphone**, with 1-click **End Task**.
- [ ] **Focus Mode App Quiet:** Optionally mute or minimize distracting apps while a Pomodoro Focus session is active.

## 4. Developer & AI Add-Ons
- [x] **Git Branch & Dirty-State Island:** Watch a project folder and show the current Git branch + uncommitted file count right on the bar.
- [ ] **Docker / WSL Quick-Manager:** Extend **Dev Ports** to show running WSL distros or Docker containers with 1-click shell launch or stop.
- [ ] **Long-Running Build Notifier:** Monitor a build/script and pop a completion toast + chime in the center pill when it finishes.
- [ ] **In-App Editors for Custom Bangs & Commands:** Add UI rows in **Settings → Search** and **Settings → Bar** to edit `search.bangs` and `bar.custom_cmd` without opening `config.toml`.
- [ ] **Antigravity Artifact Quick-Viewer:** Surface newly generated Antigravity artifacts and reports in Prism's Stash tab for instant drag-and-drop.

## 5. Discord & Media Enhancements
- [ ] **Per-App Discord Volume Slider:** Control Discord's volume directly inside the **Discord Call** widget without opening `Win+Ctrl+V`.
- [ ] **Live Voice Activity Waveform:** Pulsing mic ring / audio wave in `Discord Voice` when voice audio is active.
- [ ] **Quick Message Box (via Webhook):** Send a quick message straight from the **Discord Call** widget using your configured webhook.
- [ ] **Full OAuth2 RPC Voice Channel Info:** Extend `discord-ipc-0` to show the active voice channel name and speaker list.

## 6. Gaming & Fullscreen Experience
- [ ] **Game FPS / Frame-Time Pill:** Lightweight overlay or bar pill showing live FPS/GPU temp while gaming or in borderless windowed mode.
- [ ] **Auto-Power-Plan Switcher:** Automatically switch Windows Power Mode to **Best Performance** when launching a Steam/listed game and back to **Balanced** on exit.
- [ ] **One-Click Game Capture / Clip Stash:** Bind a shortcut to grab the last screenshot or trigger Xbox Game Bar capture straight into Prism's Stash.

## 7. Security, Backup & Diagnostics
- [x] **Config Backup & Restore:** One-click export/restore of `config.toml`, pins, and todos to a zip/folder or cloud-synced directory.
- [ ] **Startup Apps Manager:** View and toggle Windows startup entries directly inside **Settings → General**.
- [x] **Live Diagnostics / Crash Viewer:** Built-in viewer in **Settings → About** for `%LOCALAPPDATA%\Prism\crash.txt` and live resource usage (CPU/RAM footprint of Prism itself).

## 8. Accessibility, Input & Multi-Monitor
- [ ] **Per-Monitor Glass & Bar Settings:** Customize bar edge, compact mode, and accent tint independently per display.
- [ ] **Keyboard-Only Bar Navigation (`Win+T`):** Step through every island and pinned app with arrow keys and `Enter` / `Menu`.
- [ ] **Custom Sound Effects Pack:** Optional subtle mechanical/glass UI chimes for Focus complete, notifications, and dock reveal.

## 9. PrintScreen (`PrtSc`) & Screenshot Menu
- [x] **Custom `PrtSc` Glass Capture Menu:** Hook `PrtSc` to open a sleek glass capture toolbar with **Region**, **Window**, **Full Screen**, and **Delayed (3s / 5s)** modes.
- [ ] **Instant Capture Action Bar:** Show 1-click **Copy**, **Save**, **Pin to Screen**, **OCR Copy Text**, **Annotate**, and **Send to Discord** right on the capture preview.
- [ ] **Interactive Text Selection & Search (Live Text):** Overlay recognized OCR word boxes on the screenshot so you can drag-select specific text, **Copy** it, or **Search** the selected text directly in your browser or Start.
- [ ] **Pin Snip to Screen (Always-on-Top):** Float any captured screenshot as a resizable, always-on-top reference card over your desktop.
- [ ] **Annotation & Redaction Tools:** Add **Blur / Pixelate** (hide tokens/emails), **Arrows**, **Rectangles**, **Step Numbers (1, 2, 3)**, and **Text** to the screenshot editor.
- [ ] **Auto-Save & Format Picker:** Automatically save captures to `Pictures\Prism Captures\` in `PNG`, `WEBP`, or `JPG` with app-name timestamps.
- [ ] **Quick Region GIF / Video Clip:** Toggle from Screenshot to quick region recording in the `PrtSc` menu and drop the clip straight into Prism's Stash.
