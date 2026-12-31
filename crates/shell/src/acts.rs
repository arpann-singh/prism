//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{quickadd, Rect};
use smooth_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floating_panels && panel_owner(&w).is_some() || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| *p != id);
                if on {
                    v.push(id);
                }
                self.set(|c| c.bar.start_pins = Some(v));
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::Snap(h, side) => {
                self.close(false);
                wins::snap(h, side);
            }
            Act::PinTop(h) => {
                let on = wins::toggle_topmost(h);
                self.say(if on { "Pinned on top" } else { "Unpinned from top" }, "");
            }
            Act::Desktop(dir) => wins::switch_desktop(dir),
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                wins::close(h);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                if let Some(link) = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::NextOutput => {
                if self.st.sound.devices.len() > 1 {
                    let cur = self.st.sound.devices.iter().position(|d| d.id == self.st.sound.device).unwrap_or(0);
                    let next = &self.st.sound.devices[(cur + 1) % self.st.sound.devices.len()];
                    let id = next.id.clone();
                    let name = next.name.clone();
                    self.st.sound.device.clone_from(&id);
                    let _ = self.to.audio.send(audio::Cmd::Device(id));
                    self.dirty |= topic::SOUND;
                    self.say("Audio output", &name);
                }
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.say(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| c.ai.claude = to != Claude::Off);
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::DiscordMute => wins::send_combo(&self.st.cfg.alerts.discord_mute_key),
            Act::DiscordDeafen => wins::send_combo(&self.st.cfg.alerts.discord_deafen_key),
            Act::DiscordVideo => wins::send_combo(&self.st.cfg.alerts.discord_video_key),
            Act::DiscordFocus => {
                if let Some(w) = self.st.wins.iter().find(|w| {
                    let id = self.st.owner.get(&w.hwnd).map(|s| s.as_str()).unwrap_or("");
                    self.st.app_name(id).to_ascii_lowercase().contains("discord") || w.title.to_ascii_lowercase().contains("discord")
                }) {
                    wins::activate(w.hwnd);
                } else if let Some(a) = self.st.apps.iter().find(|a| a.name.to_ascii_lowercase().contains("discord")) {
                    let id = a.id.clone();
                    self.launch(id, false);
                }
            }
            Act::DiscordSend(id) => {
                let url = self.st.cfg.feeds.discord_webhook.trim().to_string();
                if url.is_empty() {
                    self.say("Set Discord webhook in Settings → Feeds", "");
                    return;
                }
                if let Some(item) = self.st.stash.get(id) {
                    let text = match &item.kind {
                        smooth_core::stash::StashKind::Text(t) => t.clone(),
                        smooth_core::stash::StashKind::Code { code, .. } => code.clone(),
                        _ => format!("Shared from Prism: {}", item.face().unwrap_or("file")),
                    };
                    let body = serde_json::json!({ "content": text }).to_string();
                    util::thread("discord_webhook", move || {
                        let _ = smooth_platform::web::post_json(&url, &body);
                    });
                    self.say("Sent to Discord", "");
                }
            }
            Act::OcrCopy(path) => {
                let link = self.link.clone();
                util::thread("ocr", move || {
                    let txt = smooth_platform::image::ocr_file(std::path::Path::new(&path));
                    link.send(crate::jobs::Msg::OcrDone(txt));
                });
            }
            Act::Workspace(idx) => {
                self.close(false);
                if let Some(ws) = self.st.cfg.bar.workspaces.get(idx).cloned() {
                    for app_id in ws.apps {
                        self.launch(app_id, false);
                    }
                    self.say(&format!("Workspace: {}", ws.name), "");
                }
            }
            Act::BackupConfig => {
                let dir = util::data_dir();
                let src = dir.join("config.toml");
                let dst = dir.join("config.backup.toml");
                if std::fs::copy(&src, &dst).is_ok() {
                    self.say("Config backed up", "config.backup.toml");
                }
            }
            Act::Capture(delay) => {
                self.st.last_capture = Some(Act::Capture(delay));
                self.expect();
                self.close(false);
                util::thread("delay_snip", move || {
                    let ms = if delay > 0 { delay as u64 * 1000 } else { 140 };
                    std::thread::sleep(std::time::Duration::from_millis(ms));
                    smooth_platform::keys::mark_snip();
                    let _ = util::open("ms-screenclip:");
                });
            }
            Act::CaptureNative => {
                self.st.last_capture = Some(Act::CaptureNative);
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_native", move || {
                    std::thread::sleep(std::time::Duration::from_millis(160));
                    if let Some(px) = smooth_platform::image::capture_region_native() {
                        link.send(crate::jobs::Msg::ShotCaptured(px, "Region".into()));
                    }
                });
            }
            Act::CaptureFull(delay) => {
                self.st.last_capture = Some(Act::CaptureFull(delay));
                let mon = at.monitor;
                let (mx, my, mw, mh) = self.screen(mon).map_or((0, 0, 1920, 1080), |s| (s.m.x, s.m.y, s.m.w, s.m.h));
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_full", move || {
                    let ms = if delay > 0 { delay as u64 * 1000 } else { 180 };
                    std::thread::sleep(std::time::Duration::from_millis(ms));
                    if let Some(px) = smooth_platform::image::capture_rect(mx, my, mw, mh) {
                        link.send(crate::jobs::Msg::ShotCaptured(px, "Screen".into()));
                    }
                });
            }
            Act::CaptureAll => {
                self.st.last_capture = Some(Act::CaptureAll);
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_all", move || {
                    std::thread::sleep(std::time::Duration::from_millis(180));
                    if let Some(px) = smooth_platform::image::capture_all_monitors() {
                        link.send(crate::jobs::Msg::ShotCaptured(px, "AllDisplays".into()));
                    }
                });
            }
            Act::CaptureWindow => {
                self.st.last_capture = Some(Act::CaptureWindow);
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_win", move || {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    if let Some(px) = smooth_platform::image::capture_active_window() {
                        link.send(crate::jobs::Msg::ShotCaptured(px, "Window".into()));
                    }
                });
            }
            Act::CaptureScroll => {
                self.st.last_capture = Some(Act::CaptureScroll);
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_scroll", move || {
                    std::thread::sleep(std::time::Duration::from_millis(240));
                    if let Some(px) = smooth_platform::image::capture_scroll(3) {
                        link.send(crate::jobs::Msg::ShotCaptured(px, "Scroll".into()));
                    }
                });
            }
            Act::CaptureClip => {
                let mon = at.monitor;
                let (mx, my, mw, mh) = self.screen(mon).map_or((0, 0, 1920, 1080), |s| (s.m.x, s.m.y, s.m.w, s.m.h));
                let link = self.link.clone();
                self.close(false);
                util::thread("capture_gif", move || {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    let mut frames = Vec::new();
                    for _ in 0..12 {
                        if let Some(px) = smooth_platform::image::capture_rect(mx, my, mw, mh) {
                            frames.push(px);
                        }
                        std::thread::sleep(std::time::Duration::from_millis(220));
                    }
                    if let Some(u) = std::env::var_os("USERPROFILE") {
                        let dir = std::path::PathBuf::from(u).join("Pictures").join("Prism Captures");
                        let _ = std::fs::create_dir_all(&dir);
                        let now = util::local_now();
                        let d = smooth_core::date::Date::of(now);
                        let t = now.rem_euclid(86400);
                        let path = dir.join(format!("{:04}-{:02}-{:02}_{:02}-{:02}-{:02}_Clip.gif", d.y, d.m, d.d, t / 3600, (t % 3600) / 60, t % 60));
                        if smooth_platform::image::save_gif(&path, &frames, 22).is_ok() {
                            let p = path.to_string_lossy().into_owned();
                            let _ = util::open(&p);
                            link.send(crate::jobs::Msg::OcrDone(Some(p)));
                        }
                    }
                });
            }
            Act::RunNotify(cmd) => {
                let c = cmd.trim().to_string();
                if c.is_empty() {
                    self.say("Set a command in Settings → Bar", "");
                    return;
                }
                let link = self.link.clone();
                self.say("Running command…", &c);
                util::thread("run_notify", move || {
                    let out = smooth_platform::stats::run_custom_cmd(&c);
                    let msg = if out.is_empty() { format!("Finished: {c}") } else { format!("{c}: {out}") };
                    link.send(crate::jobs::Msg::OcrDone(Some(msg)));
                });
            }
            Act::ToggleStartup(name, on) => {
                crate::install::set_startup_app(&name, on);
                self.dirty |= topic::VIEW;
            }
            Act::ShotTranslate(path) => {
                let link = self.link.clone();
                util::thread("shot_translate", move || {
                    if let Some(txt) = smooth_platform::image::ocr_file(std::path::Path::new(&path)) {
                        let enc: String = txt.bytes().take(400).map(|b| format!("%{b:02X}")).collect();
                        let _ = util::open(&format!("https://translate.google.com/?sl=auto&tl=en&text={enc}"));
                    } else {
                        link.send(crate::jobs::Msg::OcrDone(None));
                    }
                });
            }
            Act::ShotCompare => {
                self.st.shot_compare ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::ShotOcrToggle => {
                self.st.shot_ocr_on ^= true;
                if self.st.shot_ocr_on {
                    self.st.drafts.entry(Field::ShotSearch).or_default();
                    self.set_field(Some(Field::ShotSearch));
                    if let Some(shot) = self.st.shot {
                        let needs = self.st.shot_ocr.as_ref().is_none_or(|(id, _, _)| *id != shot.id);
                        if needs {
                            if let Some(path) = self.st.stash.get(shot.id).and_then(|i| i.face()).map(String::from) {
                                let link = self.link.clone();
                                util::thread("shot_ocr", move || {
                                    let res = smooth_platform::image::ocr_words(std::path::Path::new(&path));
                                    link.send(crate::jobs::Msg::ShotOcr(shot.id, res));
                                });
                            }
                        }
                    }
                } else if self.st.field == Some(Field::ShotSearch) {
                    self.set_field(None);
                }
                self.dirty |= topic::VIEW;
            }
            Act::ShotRedact => {
                let Some(shot) = self.st.shot else { return };
                let Some(path) = self.st.stash.get(shot.id).and_then(|i| i.face()).map(String::from) else { return };
                let mut boxes = Vec::new();
                if let Some((id, _, words)) = &self.st.shot_ocr {
                    if *id == shot.id {
                        for w in words {
                            if is_sensitive_word(&w.text) {
                                boxes.push((w.x, w.y, w.w, w.h));
                            }
                        }
                    }
                }
                if boxes.is_empty() {
                    if let Some((_, words)) = smooth_platform::image::ocr_words(std::path::Path::new(&path)) {
                        for w in &words {
                            if is_sensitive_word(&w.text) {
                                boxes.push((w.x, w.y, w.w, w.h));
                            }
                        }
                    }
                }
                if boxes.is_empty() {
                    self.say("No sensitive text found", "No emails, IPs or keys detected");
                } else if let Some(px) = smooth_platform::image::redact_boxes(std::path::Path::new(&path), &boxes) {
                    let count = boxes.len();
                    let _ = smooth_platform::image::save_png(std::path::Path::new(&path), &px);
                    let _ = clipboard::write(self.link_host(), &clipboard::Clip::Image(px));
                    self.st.icons.borrow_mut().clear();
                    self.dirty |= topic::ICONS | topic::VIEW;
                    self.say("Redacted sensitive data", &format!("{count} item(s) blurred & copied"));
                }
            }
            Act::ShotCopyText(t) => {
                let _ = self.copy(&t);
                self.say("Copied from screenshot", &t);
            }
            Act::ShotCopyMd(id) => {
                if let Some(p) = self.st.stash.get(id).and_then(|i| i.face()) {
                    let md = format!("![screenshot](file:///{})", p.replace('\\', "/"));
                    let _ = self.copy(&md);
                    self.say("Markdown copied", &md);
                }
            }
            Act::ShotCopyBase64(id) => {
                if let Some(p) = self.st.stash.get(id).and_then(|i| i.face()) {
                    if let Some(uri) = smooth_platform::image::file_data_uri(std::path::Path::new(p)) {
                        let _ = self.copy(&uri);
                        self.say("Base64 Data URI copied", &format!("{} chars", uri.len()));
                    }
                }
            }
            Act::ShotCard(id) => {
                if let Some(p) = self.st.stash.get(id).and_then(|i| i.face()).map(String::from) {
                    let c = self.st.accent;
                    let rgb = ((c.r * 255.0) as u32) << 16 | ((c.g * 255.0) as u32) << 8 | ((c.b * 255.0) as u32);
                    if let Some(px) = smooth_platform::image::card_export(std::path::Path::new(&p), rgb) {
                        let _ = clipboard::write(self.link_host(), &clipboard::Clip::Image(px));
                        self.say("Share-ready card copied", "Gradient frame applied");
                    }
                }
            }
            Act::ShotPalette(id) => {
                if self.st.shot_palette.as_ref().is_some_and(|(sid, _)| *sid == id) {
                    self.st.shot_palette = None;
                } else if let Some(p) = self.st.stash.get(id).and_then(|i| i.face()) {
                    let cols = smooth_platform::image::palette_hex(std::path::Path::new(p));
                    self.st.shot_palette = Some((id, cols));
                }
                self.dirty |= topic::VIEW;
            }
            Act::ShotPinScreen(id) => {
                if let Some(p) = self.st.stash.get(id).and_then(|i| i.face()) {
                    if let Ok(bytes) = std::fs::read(p) {
                        if let Ok(px) = smooth_platform::image::decode(&bytes, 0) {
                            smooth_platform::image::pin_to_screen(px);
                            self.close(false);
                        }
                    }
                }
            }
            Act::AgreeSetup => {
                self.st.setup_agreed ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::InstallAndStart => {
                let _ = crate::install::install();
                self.close(false);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips | Field::Scratchpad => {}
            Field::ShotSearch => {
                let q = text.trim().to_ascii_lowercase();
                if let Some((_, full, words)) = &self.st.shot_ocr {
                    let picked = if q.is_empty() { full.clone() } else { words.iter().filter(|w| w.text.to_ascii_lowercase().contains(&q)).map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ") };
                    if !picked.is_empty() {
                        let _ = self.copy(&picked);
                        self.say("Copied matching text", &picked);
                    }
                }
            }
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::Name
            | Field::Font
            | Field::Github
            | Field::DiscordWebhook
            | Field::DiscordMuteKey
            | Field::DiscordDeafenKey
            | Field::DiscordVideoKey
            | Field::DiscordClientId
            | Field::CustomCmd
            | Field::CustomLabel => self.set_field(None),
            Field::DiscordMsg => {
                let url = self.st.cfg.feeds.discord_webhook.trim().to_string();
                let msg = text.trim().to_string();
                if !url.is_empty() && !msg.is_empty() {
                    let body = serde_json::json!({ "content": msg }).to_string();
                    util::thread("discord_msg", move || {
                        let _ = smooth_platform::web::post_json(&url, &body);
                    });
                    clear(self);
                    self.say("Sent to Discord", &msg);
                }
            }
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            Field::DiscordWebhook => self.set(|c| c.feeds.discord_webhook = t),
            Field::DiscordMuteKey => self.set(|c| c.alerts.discord_mute_key = t),
            Field::DiscordDeafenKey => self.set(|c| c.alerts.discord_deafen_key = t),
            Field::DiscordVideoKey => self.set(|c| c.alerts.discord_video_key = t),
            Field::DiscordClientId => {
                self.set(|c| c.alerts.discord_client_id = t.clone());
                if !t.trim().is_empty() {
                    crate::jobs::discord_rpc(&self.link, t);
                } else {
                    self.st.discord_rpc = None;
                }
            }
            Field::CustomCmd => self.set(|c| c.bar.custom_cmd = t),
            Field::CustomLabel => self.set(|c| c.bar.custom_label = t),
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}

fn is_sensitive_word(s: &str) -> bool {
    let t = s.trim();
    if t.contains('@') && t.contains('.') && t.len() >= 6 {
        return true;
    }
    if ["sk-", "ghp_", "gho_", "github_pat_", "AIza", "xoxb-", "xoxp-"].iter().any(|p| t.starts_with(p)) && t.len() >= 12 {
        return true;
    }
    let parts: Vec<&str> = t.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.parse::<u8>().is_ok())
}
