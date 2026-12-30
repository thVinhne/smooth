//! The widgets on the desktop: a pair of windows for each, lying right above the desktop. Not in the original: see `CUSTOM.md`.

use crate::overlay::Overlay;
use crate::state::{DeskWidget, State, What};
use crate::surface::{Cx, Surface};
use crate::ui::Ctx;
use crate::{views, win};
use smooth_compose::parts::Lens;
use smooth_compose::{Backdrop, Gfx, GlassStyle};
use smooth_core::config::Widgets;
use smooth_core::date::Date;
use smooth_core::desk::{default_at, follow_today, keep_inside, Screen};
use smooth_core::rect;
use smooth_motion::Motion;
use smooth_platform::util::{self, Monitor};
use std::rc::Rc;
use std::time::Instant;
use windows::core::{Interface, Result};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows_numerics::Vector2;

/// Room around a card for its shadow, in units of the interface.
const MARGIN: f32 = 40.0;
const RADIUS: f32 = 24.0;
/// How much higher the calendar gets on a day with more planned than on a quiet one.
const GROWS: f32 = 120.0;

pub fn wanted(w: &Widgets) -> Vec<DeskWidget> {
    let on = [(DeskWidget::Calendar, w.calendar), (DeskWidget::Music, w.music)];
    on.into_iter().filter(|x| x.1 && !w.hidden).map(|x| x.0).collect()
}
fn kept(w: &Widgets, k: DeskWidget) -> Option<[i32; 2]> {
    match k {
        DeskWidget::Calendar => w.calendar_at,
        DeskWidget::Music => w.music_at,
    }
}

pub struct Pane {
    pub kind: DeskWidget,
    pub show: isize,
    pub input: isize,
    _target: DesktopWindowTarget,
    pub surface: Surface,
    /// The top left corner of the card, in pixels of the desktop.
    pub at: [i32; 2],
    pub size: (i32, i32),
}
impl Drop for Pane {
    fn drop(&mut self) {
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[derive(Default)]
pub struct Desk {
    pub panes: Vec<Pane>,
    lens: Option<Lens>,
    gfx: Option<Rc<Gfx>>,
    pub screen: Screen,
    pub scale: f32,
    pub ctx: Option<Ctx>,
    today: Option<Date>,
}

impl Desk {
    pub fn shows(&self, k: DeskWidget) -> bool {
        self.panes.iter().any(|p| p.kind == k)
    }
    pub fn clear(&mut self) {
        self.panes.clear();
    }
    /// Have just the widgets that are asked for, on the screen `m`.
    pub fn sync(&mut self, gfx: &Rc<Gfx>, st: &State, motion: Motion, m: &Monitor, solid: bool) -> Result<()> {
        let want = wanted(&st.cfg.widgets);
        self.panes.retain(|p| want.contains(&p.kind));
        let scale = m.scale * st.cfg.general.size / 100.0;
        let ctx = Ctx { apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale };
        (self.screen, self.scale, self.ctx, self.gfx) = ((m.x, m.y, m.w, m.h), scale, Some(ctx), Some(gfx.clone()));
        self.today.get_or_insert(st.today());
        if self.lens.is_none() {
            self.lens = Some(Lens::new(gfx)?);
        }
        // Each has its place below the ones before, as high as they can get.
        let mut above = 0;
        for k in [DeskWidget::Calendar, DeskWidget::Music] {
            let (w, h) = views::desk::size(st, ctx, k);
            let grows = if k == DeskWidget::Calendar { GROWS } else { 0.0 };
            let most = ((h + grows) * scale).ceil() as i32;
            if want.contains(&k) {
                let size = ((w * scale).round() as i32, (h * scale).round() as i32);
                let start = default_at(self.screen, (size.0, most), above, (MARGIN * scale) as i32);
                let at = keep_inside(kept(&st.cfg.widgets, k).unwrap_or(start), size, self.screen);
                match self.panes.iter().position(|p| p.kind == k) {
                    Some(i) => self.put(i, at),
                    None => {
                        let pane = self.open(gfx, st, motion, k, at, solid)?;
                        self.panes.push(pane);
                    }
                }
                above += most + (16.0 * scale) as i32;
            }
        }
        self.restack();
        Ok(())
    }
    fn open(&self, gfx: &Rc<Gfx>, st: &State, motion: Motion, k: DeskWidget, at: [i32; 2], solid: bool) -> Result<Pane> {
        let (scale, ctx, lens) = (self.scale, self.ctx.unwrap(), self.lens.as_ref().unwrap());
        let (w, h) = views::desk::size(st, ctx, k);
        let grows = if k == DeskWidget::Calendar { GROWS } else { 0.0 };
        let window = (((w + 2.0 * MARGIN) * scale).ceil() as i32, ((h + grows + 2.0 * MARGIN) * scale).ceil() as i32);
        let m = (MARGIN * scale).round() as i32;
        let (show, input) = win::pair(at[0] - m, at[1] - m, window.0, window.1, false)?;
        let made = (|| {
            let c = &gfx.compositor;
            let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(util::hwnd(show), false)? };
            let root = c.CreateContainerVisual()?;
            root.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
            target.SetRoot(&root)?;
            let backdrop = if solid { Backdrop::Solid } else { Backdrop::Live };
            let style = GlassStyle::new(gfx, backdrop, scale, Overlay::shadow(st), (0.0, 1.0))?;
            let cx = Cx { gfx, st, motion, ctx, scale, lens };
            let surface = Surface::new(&cx, &style, (window.0 as f32, window.1 as f32), &What::Desk(k), rect(MARGIN, MARGIN, w, h), (0.5, 0.5))?;
            root.Children()?.InsertAtTop(&surface.glass.root)?;
            surface.glass.show()?;
            Ok((target, surface))
        })();
        let (target, surface) = made.inspect_err(|_: &windows::core::Error| {
            win::destroy(input);
            win::destroy(show);
        })?;
        let size = ((w * scale).round() as i32, (h * scale).round() as i32);
        let pane = Pane { kind: k, show, input, _target: target, surface, at, size };
        fit(&pane, scale);
        win::visible(show, true);
        win::visible(input, true);
        Ok(pane)
    }
    /// Move a widget so that its card is at `at`.
    pub fn put(&mut self, i: usize, at: [i32; 2]) {
        let scale = self.scale;
        if let Some(p) = self.panes.get_mut(i) {
            p.at = at;
            fit(p, scale);
        }
    }
    pub fn refresh(&mut self, st: &mut State, motion: Motion, dirty: u32) -> Result<()> {
        let (Some(gfx), Some(ctx), Some(lens)) = (&self.gfx, self.ctx, &self.lens) else { return Ok(()) };
        let today = st.today();
        if let Some(was) = self.today.replace(today) {
            st.day = follow_today(st.day, was, today);
        }
        let (scale, mut done) = (self.scale, Ok(()));
        for p in &mut self.panes {
            let (w, h) = views::desk::size(st, ctx, p.kind);
            let cx = Cx { gfx, st, motion, ctx, scale, lens };
            done = done.and(p.surface.update(&cx, &What::Desk(p.kind), rect(MARGIN, MARGIN, w, h), dirty, None));
            let size = ((w * scale).round() as i32, (h * scale).round() as i32);
            if size != p.size {
                p.size = size;
                fit(p, scale);
            }
        }
        done
    }
    /// Right above the desktop, also after "show desktop" has raised that over everything.
    pub fn restack(&self) {
        let ours: Vec<isize> = self.panes.iter().flat_map(|p| [p.show, p.input]).collect();
        win::above_desktop(&ours);
    }
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        self.panes.iter_mut().filter_map(|p| p.surface.tick(now)).min()
    }
}

/// The window that takes the clicks covers the card and nothing else.
fn fit(p: &Pane, scale: f32) {
    let m = (MARGIN * scale).round() as i32;
    let (x, y, (w, h)) = (p.at[0], p.at[1], p.size);
    let grows = if p.kind == DeskWidget::Calendar { (GROWS * scale).ceil() as i32 } else { 0 };
    win::place(p.show, x - m, y - m, w + 2 * m, h + grows + 2 * m);
    win::place(p.input, x, y, w, h);
    win::region(p.input, (x, y), &[(x, y, x + w, y + h, (RADIUS * scale).round() as i32)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_those_switched_on_are_there_and_none_while_put_away() {
        let mut w = Widgets::default();
        assert!(wanted(&w).is_empty());
        (w.calendar, w.music) = (true, true);
        assert_eq!(wanted(&w), [DeskWidget::Calendar, DeskWidget::Music]);
        w.hidden = true;
        assert!(wanted(&w).is_empty());
    }
}
