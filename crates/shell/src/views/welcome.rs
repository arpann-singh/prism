//! The first run: a custom glass-and-spring setup wizard.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Edge, Glass, Island, Theme};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const SIZE: (f32, f32) = (580.0, 460.0);

pub fn draw(ui: &mut Ui, step: u8) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(34.0, 30.0);
    let mut foot = a.cut_bottom(42.0);
    for i in 0..4u8 {
        let on = i == step;
        let x = foot.x + i as f32 * 14.0 + if i > step { 14.0 } else { 0.0 };
        ui.p.fill(rect(x, foot.cy() - 3.5, if on { 22.0 } else { 7.0 }, 7.0), 3.5, if on { c.accent } else { c.track });
    }
    let next = foot.cut_right(140.0);
    match step {
        0 => {
            mark(ui, rect(a.x, a.y, 52.0, 52.0));
            a.cut_top(68.0);
            ui.text(&tr("This is {}").replace("{}", smooth_core::APP), a.cut_top(38.0), 28.0, 600, c.text);
            a.cut_top(6.0);
            let h = ui.para(tr("A floating bar instead of the taskbar, and one pill in the middle that turns into whatever you need: music, search, notes, a timer."), a, 14.0, c.dim);
            a.cut_top(h + 18.0);
            for (gl, t, sub) in [
                (g::KEYBOARD, tr("The Windows key opens Start and search"), "Apps, math, unit conversions, and custom search bangs"),
                (g::SHIELD, tr("No account, no tracking, everything stays on this PC"), "100% local native Rust shell with DirectComposition glass"),
                (g::RESTART, tr("Quit at any time and your taskbar comes back"), "Protected by a lightweight guard process"),
            ] {
                let mut r = a.cut_top(50.0).inset(0.0, 3.0);
                ui.card(r);
                let pad = r.inset(14.0, 0.0);
                let mut ic = pad;
                ui.p.icon(gl, ic.cut_left(24.0), 16.0, c.accent);
                let tx = rect(pad.x + 34.0, r.y + 6.0, pad.w - 38.0, 18.0);
                let sx = rect(pad.x + 34.0, r.y + 24.0, pad.w - 38.0, 16.0);
                ui.text(t, tx, 13.0, 600, c.text);
                ui.text(sub, sx, 11.5, 400, c.dim);
            }
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(1)));
        }
        1 => {
            head(ui, &mut a, tr("How should it look?"), tr("You can change all of this later in settings."));
            // Live mini-bar preview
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
                &[(tr("Live").into(), gl == Glass::Live, set_g(Glass::Live)), (tr("Wallpaper").into(), gl == Glass::Wallpaper, set_g(Glass::Wallpaper)), (tr("Solid").into(), gl == Glass::Solid, set_g(Glass::Solid))],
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
            head(ui, &mut a, "Pick your starter islands", "Enable system monitors, GPU stats, and developer tools.");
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
                ("CPU & Memory", "Live processor and RAM usage on the bar", ord.contains(&Island::Cpu) || ord.contains(&Island::Memory), Act::Set(Rc::new(|c| {
                    if c.bar.order.contains(&Island::Cpu) {
                        c.bar.order.retain(|x| !matches!(x, Island::Cpu | Island::Memory));
                    } else {
                        c.bar.order.insert(0, Island::Memory);
                        c.bar.order.insert(0, Island::Cpu);
                    }
                }))),
                ("GPU & VRAM", "Graphics utilization and memory monitor", ord.contains(&Island::Gpu), toggle_island(Island::Gpu)),
                ("Dev Port Watcher", "See active localhost dev servers at a glance", ord.contains(&Island::Ports), toggle_island(Island::Ports)),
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
        _ => {
            head(ui, &mut a, tr("How deep should it go?"), tr("Everything here can be undone with one click."));
            let g = &st.cfg.general;
            type Row<'a> = (&'a str, &'a str, bool, Act);
            let rows: [Row; 3] = [
                (tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), g.replace_taskbar, Act::Set(Rc::new(|c| c.general.replace_taskbar ^= true))),
                (tr("Windows key and Alt+Tab"), tr("Open Start and the window switcher from here"), g.win_key && g.alt_tab, {
                    let on = !(g.win_key && g.alt_tab);
                    Act::Set(Rc::new(move |c| (c.general.win_key, c.general.alt_tab) = (on, on)))
                }),
                (tr("Start with Windows"), tr("Be there right after signing in"), st.autostart, Act::Autostart(!st.autostart)),
            ];
            for (t, s, on, act) in rows {
                let r = a.cut_top(60.0).inset(0.0, 4.0);
                ui.card(r);
                let pad = 16.0;
                let q = r.inset(pad, 0.0);
                ui.text(t, rect(q.x, q.y + 7.0, q.w - 60.0, 20.0), 13.5, 600, c.text);
                ui.text(s, rect(q.x, q.y + 27.0, q.w - 60.0, 18.0), 12.0, 400, c.dim);
                ui.toggle(r, pad, 16.0, on, t, act);
            }
            ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(2)));
            ui.button(next, None, tr("Start"), Kind::Primary, Act::Close);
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
