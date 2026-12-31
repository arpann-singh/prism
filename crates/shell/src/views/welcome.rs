//! The first run & installation wizard: 5 animated glass-and-spring steps.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{AppsDock, Edge, Glass, Island, Theme};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const SIZE: (f32, f32) = (600.0, 490.0);

pub fn draw(ui: &mut Ui, step: u8) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(34.0, 28.0);
    let mut foot = a.cut_bottom(42.0);
    for i in 0..5u8 {
        let on = i == step;
        let x = foot.x + i as f32 * 14.0 + if i > step { 14.0 } else { 0.0 };
        ui.p.fill(rect(x, foot.cy() - 3.5, if on { 22.0 } else { 7.0 }, 7.0), 3.5, if on { c.accent } else { c.track });
    }
    let next = foot.cut_right(168.0);
    match step {
        0 => {
            mark(ui, rect(a.x, a.y, 48.0, 48.0));
            a.cut_top(62.0);
            ui.text(&tr("This is {}").replace("{}", smooth_core::APP), a.cut_top(36.0), 26.0, 600, c.text);
            a.cut_top(4.0);
            let h = ui.para(tr("A floating bar instead of the taskbar, and one pill in the middle that turns into whatever you need: music, search, notes, a timer."), a, 13.5, c.dim);
            a.cut_top(h + 14.0);
            for (gl, t, sub) in [
                (g::SHIELD, "Acknowledgement & Agreement", "GPL-3.0 open-source software · 100% local, zero telemetry"),
                (g::RESTART, "Safe Taskbar Protection", "Your Windows taskbar is backed up and restored automatically if Prism closes"),
            ] {
                let r = a.cut_top(48.0).inset(0.0, 3.0);
                ui.card(r);
                let pad = r.inset(14.0, 0.0);
                let mut ic = pad;
                ui.p.icon(gl, ic.cut_left(24.0), 15.0, c.accent);
                ui.text(t, rect(pad.x + 32.0, r.y + 6.0, pad.w - 36.0, 18.0), 12.5, 600, c.text);
                ui.text(sub, rect(pad.x + 32.0, r.y + 23.0, pad.w - 36.0, 16.0), 11.5, 400, c.dim);
            }
            a.cut_top(8.0);
            let agr = a.cut_top(52.0);
            ui.card(agr);
            let q = agr.inset(14.0, 0.0);
            ui.text("I acknowledge & agree to continue setup", rect(q.x, q.y + 7.0, q.w - 56.0, 18.0), 13.0, 600, c.text);
            ui.text("Confirm GPL-3.0 licence terms and local-only privacy", rect(q.x, q.y + 26.0, q.w - 56.0, 16.0), 11.5, 400, c.dim);
            ui.toggle(agr, 14.0, 14.0, st.setup_agreed, "Agree", Act::AgreeSetup);

            if st.setup_agreed {
                ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(1)));
            } else {
                ui.button(next, None, "Agree to continue", Kind::Normal, Act::AgreeSetup);
            }
        }
        1 => {
            head(ui, &mut a, tr("How should it look?"), tr("You can change all of this later in settings."));
            let prev = a.cut_top(56.0);
            ui.card(prev);
            let bar_w = (prev.w - 40.0).min(360.0);
            let bar_h = if st.cfg.bar.compact { 22.0 } else { 28.0 };
            let bar_y = if st.cfg.bar.edge == Edge::Top { prev.y + 8.0 } else { prev.bottom() - bar_h - 8.0 };
            let bar_r = rect(prev.cx() - bar_w / 2.0, bar_y, bar_w, bar_h);
            ui.p.fill(bar_r, bar_h / 2.0, c.card);
            ui.p.ring(bar_r.cx() - 48.0, bar_r.cy(), 5.0, 2.0, 0.75, c.accent, c.track);
            ui.p.fill(rect(bar_r.cx() - 28.0, bar_r.cy() - 4.0, 56.0, 8.0), 4.0, c.accent);
            ui.p.fill(rect(bar_r.cx() + 38.0, bar_r.cy() - 4.0, 24.0, 8.0), 4.0, c.text.alpha(0.35));
            a.cut_top(12.0);

            ui.text(tr("Theme"), a.cut_top(24.0), 12.5, 600, c.dim);
            let t = st.cfg.look.theme;
            let set = |t: Theme| Act::Set(Rc::new(move |c| c.look.theme = t));
            ui.segments(
                a.cut_top(38.0),
                &[(tr("Dark").into(), t == Theme::Dark, set(Theme::Dark)), (tr("Light").into(), t == Theme::Light, set(Theme::Light)), (tr("Like Windows").into(), t == Theme::Auto, set(Theme::Auto))],
            );
            a.cut_top(10.0);
            ui.text(tr("Glass"), a.cut_top(24.0), 12.5, 600, c.dim);
            let gl = st.cfg.look.glass;
            let set_g = |g: Glass| Act::Set(Rc::new(move |c| c.look.glass = g));
            ui.segments(
                a.cut_top(38.0),
                &[
                    (tr("Live").into(), gl == Glass::Live, set_g(Glass::Live)),
                    (tr("Wallpaper").into(), gl == Glass::Wallpaper, set_g(Glass::Wallpaper)),
                    (tr("Solid").into(), gl == Glass::Solid, set_g(Glass::Solid)),
                ],
            );
            a.cut_top(10.0);
            ui.text(tr("Place on the screen"), a.cut_top(24.0), 12.5, 600, c.dim);
            let e = st.cfg.bar.edge;
            let set_e = |e: Edge| Act::Set(Rc::new(move |c| c.bar.edge = e));
            ui.segments(a.cut_top(38.0), &[(tr("Bottom").into(), e == Edge::Bottom, set_e(Edge::Bottom)), (tr("Top").into(), e == Edge::Top, set_e(Edge::Top))]);
            ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(0)));
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(2)));
        }
        2 => {
            head(ui, &mut a, "Pick your starter islands & dock", "Customize monitors, developer tools, and dock placement.");
            let ord = &st.cfg.bar.order;
            let toggle_island = |isl: Island| {
                Act::Set(Rc::new(move |c| {
                    if let Some(pos) = c.bar.order.iter().position(|x| *x == isl) {
                        c.bar.order.remove(pos);
                    } else {
                        c.bar.order.insert(0, isl);
                    }
                }))
            };
            let items: [(&str, &str, bool, Act); 4] = [
                (
                    "CPU, Memory & GPU",
                    "Live processor, RAM, and VRAM monitors",
                    ord.contains(&Island::Cpu) || ord.contains(&Island::Gpu),
                    Act::Set(Rc::new(|c| {
                        if c.bar.order.contains(&Island::Gpu) {
                            c.bar.order.retain(|x| !matches!(x, Island::Gpu));
                        } else {
                            c.bar.order.insert(0, Island::Gpu);
                        }
                    })),
                ),
                ("Dev Port Watcher", "See active localhost dev servers at a glance", ord.contains(&Island::Ports), toggle_island(Island::Ports)),
                (
                    "Edge-docked Apps (Right)",
                    "Separate Apps dock on the Right edge with hover swap",
                    st.cfg.bar.apps_dock == AppsDock::Right,
                    Act::Set(Rc::new(|c| {
                        if c.bar.apps_dock == AppsDock::Right {
                            c.bar.apps_dock = AppsDock::Inline;
                            c.bar.dock_hover_swap = false;
                        } else {
                            c.bar.apps_dock = AppsDock::Right;
                            c.bar.dock_hover_swap = true;
                        }
                    })),
                ),
                ("Compact bar", "Tighter bar height for extra screen space", st.cfg.bar.compact, Act::Set(Rc::new(|c| c.bar.compact ^= true))),
            ];
            for (t, s, on, act) in items {
                let r = a.cut_top(58.0).inset(0.0, 3.0);
                ui.card(r);
                let pad = 16.0;
                let q = r.inset(pad, 0.0);
                ui.text(t, rect(q.x, q.y + 7.0, q.w - 60.0, 20.0), 13.5, 600, c.text);
                ui.text(s, rect(q.x, q.y + 27.0, q.w - 60.0, 18.0), 12.0, 400, c.dim);
                ui.toggle(r, pad, 15.0, on, t, act);
            }
            ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(1)));
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(3)));
        }
        3 => {
            head(ui, &mut a, "Startup, Priority & Integration", "Choose how deeply Prism integrates with Windows.");
            let g = &st.cfg.general;
            type Row<'a> = (&'a str, &'a str, bool, Act);
            let rows: [Row; 4] = [
                (tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), g.replace_taskbar, Act::Set(Rc::new(|c| c.general.replace_taskbar ^= true))),
                (tr("Windows key and Alt+Tab"), tr("Open Start and the window switcher from here"), g.win_key && g.alt_tab, {
                    let on = !(g.win_key && g.alt_tab);
                    Act::Set(Rc::new(move |c| (c.general.win_key, c.general.alt_tab) = (on, on)))
                }),
                (tr("Start with Windows"), tr("Be there right after signing in"), st.autostart, Act::Autostart(!st.autostart)),
                (
                    "Start in High Priority",
                    "Run Prism with HIGH_PRIORITY_CLASS for instant animations",
                    g.high_priority,
                    Act::Set(Rc::new(|c| {
                        c.general.high_priority ^= true;
                        smooth_platform::util::set_high_priority(c.general.high_priority);
                    })),
                ),
            ];
            for (t, s, on, act) in rows {
                let r = a.cut_top(58.0).inset(0.0, 3.0);
                ui.card(r);
                let pad = 16.0;
                let q = r.inset(pad, 0.0);
                ui.text(t, rect(q.x, q.y + 7.0, q.w - 60.0, 20.0), 13.5, 600, c.text);
                ui.text(s, rect(q.x, q.y + 27.0, q.w - 60.0, 18.0), 12.0, 400, c.dim);
                ui.toggle(r, pad, 15.0, on, t, act);
            }
            ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(2)));
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(4)));
        }
        _ => {
            head(ui, &mut a, "Ready to install Prism", "Install to your Programs folder with a Start Menu shortcut.");
            for (label, val) in [
                ("Install location", r"%LOCALAPPDATA%\Programs\Prism\prism.exe"),
                ("Data & settings", r"%LOCALAPPDATA%\Prism\config.toml"),
                ("Startup on boot", if st.autostart { "Enabled" } else { "Disabled" }),
                ("Process priority", if st.cfg.general.high_priority { "High Priority" } else { "Normal" }),
            ] {
                let r = a.cut_top(48.0).inset(0.0, 3.0);
                ui.card(r);
                let q = r.inset(14.0, 0.0);
                ui.text(label, rect(q.x, q.y + 6.0, q.w, 16.0), 11.5, 600, c.dim);
                ui.text(val, rect(q.x, q.y + 22.0, q.w, 18.0), 12.5, 400, c.text);
            }
            ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(3)));
            ui.button(next, None, "Install & Launch", Kind::Primary, Act::InstallAndStart);
        }
    }
}
fn head(ui: &mut Ui, a: &mut Rect, title: &str, sub: &str) {
    ui.text(title, a.cut_top(34.0), 23.0, 600, ui.c.text);
    ui.text(sub, a.cut_top(22.0), 13.0, 400, ui.c.dim);
    a.cut_top(14.0);
}
/// The mark of the app: four drops around a point.
pub fn mark(ui: &Ui, r: Rect) {
    let c = ui.c;
    let (s, gap) = (r.w * 0.46, r.w * 0.08);
    for (i, col) in [c.accent, c.accent.mix(c.text, 0.55), c.accent.mix(c.text, 0.55), c.accent].into_iter().enumerate() {
        ui.p.fill(rect(r.x + (i % 2) as f32 * (s + gap), r.y + (i / 2) as f32 * (s + gap), s, s), s * 0.38, col);
    }
}
