# Prism Roadmap & Enhancement Ideas

A living checklist of planned enhancements, add-ons, and power-user features for **Prism**.

---

## 1. Productivity & Window Management
- [x] **1-Click Workspace Profiles:** Save favorite app + window-snap layouts (*Dev*, *Gaming*, *Study*) and launch/arrange them in one click from Start.
- [x] **Screenshot OCR (Copy Text from Images):** Use Windows' built-in `Windows.Media.Ocr` API inside the Stash / Screenshot preview to copy text from any screenshot offline.
- [x] **Quick-Note Floating Scratchpad:** Persistent sticky note inside the Home panel (auto-saved to `scratchpad.txt`).
- [x] **Always-on-Top / PiP Window Pin:** Pin any window (video, chat, terminal) as always-on-top directly from `Alt+Tab` or window previews.
- [x] **Hot Corners:** Assign actions to screen corners (e.g., top-left = `Alt+Tab`, top-right = `Notifications`, bottom-right = `Show Desktop`).

## 2. Edge-Dock & Bar Polish
- [x] **Vertical Dock Magnification:** Smooth pointer magnification wave on **Left** and **Right** vertical Applications docks.
- [x] **Dock Auto-Hide Delay:** Configurable delay (`Instant` / `400 ms` / `800 ms`) before the edge dock hides so quick diagonal mouse movements don't dismiss it.
- [x] **One-Click Theme Presets:** Built-in look presets in **Settings → Look** (`OLED Dark`, `Frosted Glass`, `Minimalist`, `Vibrant`) + JSON export/import.
- [x] **Pinned App Folders / Groups:** Group related pinned apps into expandable bar folder tiles (**Settings → Bar → App Folders**).
- [x] **Trackpad / Bar Edge-Swipe Gestures:** Scroll on Status/Pill for volume, `Shift+Scroll` for screen brightness, and `Ctrl+Scroll` to switch virtual desktops.

## 3. Hardware, Audio & Privacy
- [x] **Bluetooth Device Battery %:** Show battery levels for connected Bluetooth devices in Quick Settings (`Win+A` → **Bluetooth**).
- [x] **Audio Output Quick-Switch:** Middle-click or hover-scroll on the Status volume icon to cycle between Headphones and Speakers instantly.
- [x] **Privacy Guard Alert:** Flash an amber ring on the pill whenever a background app accesses your **Camera** or **Microphone**, with 1-click **End Task**.
- [x] **Focus Mode App Quiet:** Silence notification popups while a Pomodoro Focus session is active (**Settings → Alerts → Focus mode quiet**).

## 4. Developer & AI Add-Ons
- [x] **Git Branch & Dirty-State Island:** Watch a project folder and show the current Git branch + uncommitted file count right on the bar.
- [x] **Docker / WSL Quick-Manager:** Extend **Dev Ports & Containers** to show running WSL distros and Docker containers alongside active TCP ports.
- [x] **Long-Running Build Notifier:** Run & watch a command from the **Custom Command** island and pop a completion toast + copy output when it finishes.
- [x] **In-App Editor for Custom Command Island:** Edit `bar.custom_cmd` and `bar.custom_label` directly inside **Settings → Bar** without opening `config.toml`.
- [x] **Antigravity Artifact Quick-Viewer:** Surface recent Antigravity artifacts (`.md`, `.png`, `.jpg`) inside the **AI Limits** widget for 1-click open.

## 5. Discord & Media Enhancements
- [x] **Per-App Discord Volume Slider:** Control Discord's volume directly inside the **Discord Call** widget without opening `Win+Ctrl+V`.
- [x] **Live Voice Activity Waveform:** Pulsing mic ring & audio bars in the `Discord` island when voice audio is active.
- [x] **Quick Message Box (via Webhook):** Send a quick message straight from the **Discord Call** widget using your configured webhook.
- [ ] **Full OAuth2 RPC Voice Channel Info:** Extend `discord-ipc-0` to show the active voice channel name and speaker list.

## 6. Gaming & Fullscreen Experience
- [ ] **Game FPS / Frame-Time Pill:** Lightweight overlay or bar pill showing live FPS/GPU temp while gaming or in borderless windowed mode.
- [x] **Auto-Power-Plan Switcher:** Automatically switch Windows Power Mode to **High Performance** when a game runs and back to **Balanced** on exit (**Settings → General**).
- [x] **One-Click Game Capture / Clip Stash:** Press `Alt+PrtSc` (or **Window** / **GIF Clip** in `PrtSc`) to grab the active window straight into Prism's Stash.

## 7. Security, Backup & Diagnostics
- [x] **Config Backup & Restore:** One-click export/restore of `config.toml`, pins, and todos to a zip/folder or cloud-synced directory.
- [x] **Startup Apps Manager:** View and toggle Windows startup entries (`HKCU\...\Run`) directly inside **Settings → General**.
- [x] **Live Diagnostics / Crash Viewer:** Built-in viewer in **Settings → About** for `%LOCALAPPDATA%\Prism\crash.txt` and live resource usage (CPU/RAM footprint of Prism itself).

## 8. Accessibility, Input & Multi-Monitor
- [x] **Per-Monitor Glass & Bar Settings:** Toggle compact bar height independently per display (**Settings → Bar → Compact on this display**).
- [x] **Keyboard-Only Bar Navigation (`Win+T`):** Cycle through Start, Quick Settings, and Home panels cleanly from the keyboard.
- [x] **Custom Sound Effects Pack:** Optional subtle UI chimes for Focus completion and screenshots (**Settings → Alerts → UI chimes**).

## 9. PrintScreen (`PrtSc`) & Screenshot Menu
- [x] **Custom `PrtSc` Glass Capture Menu:** Hook `PrtSc` to open a sleek glass capture toolbar with **Region**, **Full Screen**, **Window**, **3s / 5s Delay**, and **Clips** modes.
- [x] **One-Click Full Screen & Active Window Capture:** Dedicated **Full Screen** and **Active Window** buttons right inside the `PrtSc` menu alongside **Region** and **Delay (`3s` / `5s`)**.
- [x] **Native Prism Region Selector + Pixel Loupe:** Borderless freeze-frame selector (`Prism Region` in `PrtSc`) with an `8x` zoom loupe, live `W×H` dimensions, and instant `#RRGGBB` hex color under the cursor.
- [x] **Instant Capture Action Bar:** Show 1-click **Copy for Discord**, **Live Text & Search**, **Auto-Blur Secrets**, **Copy Markdown**, **OCR Copy Text**, **Keep/Pin**, **Show in Folder**, **Draw on it**, and **Delete** right on the capture preview.
- [x] **Interactive Text Selection & Search (Live Text):** Overlay recognized OCR word boxes on the screenshot so you can click words to **Copy**, click detected URLs to **Open**, or **Search** matching text directly in the preview.
- [x] **Smart Extractions (URLs & Translate):** Auto-detect URLs in Live Text mode and translate OCR text in one click (`Globe` icon on capture preview).
- [x] **Pin Snip to Screen (Always-on-Top):** Float any captured screenshot as a draggable, always-on-top borderless card over your desktop (`Right-click` or `Esc` to close).
- [x] **Annotation & Redaction Tools:** **Auto-blur secrets** + **Share-ready Gradient Card** export (remaining: Pen/Highlighter, Arrows, Rectangles, Step Numbers).
- [x] **Scrolling / Long Capture:** Auto-scroll the active window (`PageDown` x3) and stitch frames into one tall PNG from the `PrtSc` menu.
- [x] **Auto-Save Screenshots:** Automatically save Full Screen & Window captures to `Pictures\Prism Captures\` with `YYYY-MM-DD_HH-MM-SS_<Mode>.png` naming (toggleable in **Settings → Alerts**).
- [x] **Quick Region GIF Clip:** Record a 3-second animated GIF89a from the `PrtSc` menu and save directly to `Pictures\Prism Captures\`.
- [x] **Before/After Diff & Side-by-Side Compare:** Toggle side-by-side comparison with the previous screenshot directly in the capture preview.
- [x] **Watermark & Privacy Stripper:** Strip EXIF/metadata on PNG save and optionally stamp a subtle Prism badge (**Settings → Alerts → Screenshot watermark**).
- [x] **Repeat Last Capture (`Shift+PrtSc`):** Re-run the last capture mode with one keystroke for iterative UI checks or step-by-step guides.
- [x] **Smart Auto-Blur Sensitive Data:** Detect emails, API keys/tokens, and IPv4 addresses via OCR and offer 1-click auto-redaction before copying.
- [x] **Multi-Monitor Capture (`All Displays`):** Stitch all connected monitors into one panoramic image from the `PrtSc` menu.
- [x] **Screenshot Auto-Cleanup:** Automatically prune unpinned captures in `Pictures\Prism Captures\` older than 30 days on startup.
- [x] **Copy as Markdown & Base64 Data URI:** One-click export as `![screenshot](file:///...)` or `data:image/png;base64,...` from the capture preview.
- [x] **Palette Extractor:** Extract the top 5 dominant `HEX` color swatches from any capture and copy with one click.
