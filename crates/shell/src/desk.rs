//! The widgets on the desktop: a pair of windows for each, lying right above the desktop. Not in the original: see `CUSTOM.md`.

use crate::acts::At;
use crate::app::App;
use crate::overlay::{in_the_middle, Overlay, Slot};
use crate::state::{Act, DeskWidget, Slide, State, What};
use crate::surface::{Cx, Place, Surface};
use crate::ui::Ctx;
use crate::views::topic;
use crate::win::{Button, Ev};
use crate::{views, win};
use smooth_compose::parts::Lens;
use smooth_compose::{Backdrop, Gfx, GlassStyle};
use smooth_core::config::Widgets;
use smooth_core::date::Date;
use smooth_core::desk::{default_at, follow_today, keep_inside, Screen};
use smooth_core::{rect, Rect};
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
/// A widget that was moved less than this, in pixels, was only pressed.
const STILL: i32 = 4;

/// Where a widget goes that was taken at `from` and is now pulled to `to`.
pub fn dragged(start: [i32; 2], from: (i32, i32), to: (i32, i32), size: (i32, i32), screen: Screen) -> [i32; 2] {
    keep_inside([start[0] + to.0 - from.0, start[1] + to.1 - from.1], size, screen)
}
/// The panel that "add an event" leads to opens on today. It is to open on the day that was chosen.
fn day_after(act: &Act, before: Date, after: Date) -> Date {
    if matches!(act, Act::Open(What::Calendar)) {
        before
    } else {
        after
    }
}
/// Whether the music card can be seen, and there is something in it that changes.
pub fn seen(there: bool, visible: bool, game: bool, covered: bool, song: bool) -> bool {
    there && visible && !game && !covered && song
}
/// Where a card of that size goes that wants to be at `wish`.
fn settle_at(wish: [i32; 2], size: (i32, i32), screen: Screen) -> [i32; 2] {
    keep_inside(wish, size, screen)
}
/// A click beside what is open closes it. What is in the middle of the screen stays, as it does elsewhere.
fn closes(panel: Option<&What>) -> bool {
    panel.is_some_and(|w| !in_the_middle(w))
}
/// A card can be painted anew while the pointer is down: then another button may be where this one was.
fn same_button(hit: Option<Place>, now: &str, place: Place, then: &str) -> bool {
    hit == Some(place) && now == then
}
/// What the pointer is doing while it is down.
#[derive(Default)]
enum Hold {
    #[default]
    None,
    Press(isize, Place, String),
    Slide(isize, Slide, Rect, bool),
    Move { win: isize, from: (i32, i32), start: [i32; 2] },
}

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
    /// Where it wants to be; it is closer to the middle while it is too large for that.
    wish: [i32; 2],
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
    hold: Hold,
}

impl Desk {
    pub fn owns(&self, win: isize) -> bool {
        self.panes.iter().any(|p| p.input == win)
    }
    fn index(&self, win: isize) -> Option<usize> {
        self.panes.iter().position(|p| p.input == win)
    }
    /// A point of the desktop as a point of that card.
    fn local(&self, i: usize, sx: i32, sy: i32) -> (f32, f32) {
        let at = self.panes[i].at;
        ((sx - at[0]) as f32 / self.scale, (sy - at[1]) as f32 / self.scale)
    }
    /// What needs both the card and the means to paint it again.
    fn with<R>(&mut self, i: usize, st: &State, motion: Motion, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let (Some(gfx), Some(ctx), Some(lens)) = (&self.gfx, self.ctx, &self.lens) else { return None };
        let cx = Cx { gfx, st, motion, ctx, scale: self.scale, lens };
        self.panes.get_mut(i).map(|p| f(&cx, &mut p.surface))
    }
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
                let wish = kept(&st.cfg.widgets, k).unwrap_or(start);
                let at = settle_at(wish, size, self.screen);
                let i = match self.panes.iter().position(|p| p.kind == k) {
                    Some(i) => i,
                    None => {
                        let pane = self.open(gfx, st, motion, k, at, solid)?;
                        self.panes.push(pane);
                        self.panes.len() - 1
                    }
                };
                self.put(i, at);
                self.panes[i].wish = wish;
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
        let pane = Pane { kind: k, show, input, _target: target, surface, at, wish: at, size };
        fit(&pane, scale);
        win::visible(show, true);
        win::visible(input, true);
        Ok(pane)
    }
    /// Move a widget so that its card is at `at`.
    pub fn put(&mut self, i: usize, at: [i32; 2]) {
        let scale = self.scale;
        if let Some(p) = self.panes.get_mut(i) {
            (p.at, p.wish) = (at, at);
            fit(p, scale);
        }
    }
    pub fn refresh(&mut self, st: &mut State, motion: Motion, dirty: u32) -> Result<()> {
        let (Some(gfx), Some(ctx), Some(lens)) = (&self.gfx, self.ctx, &self.lens) else { return Ok(()) };
        let today = st.today();
        if let Some(was) = self.today.replace(today) {
            st.day = follow_today(st.day, was, today);
        }
        let (scale, screen, mut done) = (self.scale, self.screen, Ok(()));
        for p in &mut self.panes {
            let (w, h) = views::desk::size(st, ctx, p.kind);
            let cx = Cx { gfx, st, motion, ctx, scale, lens };
            done = done.and(p.surface.update(&cx, &What::Desk(p.kind), rect(MARGIN, MARGIN, w, h), dirty, None));
            let size = ((w * scale).round() as i32, (h * scale).round() as i32);
            if size != p.size {
                p.size = size;
                p.at = settle_at(p.wish, size, screen);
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

impl App {
    /// The mouse on a widget.
    pub fn desk_input(&mut self, e: Ev) {
        match e {
            Ev::Move(h, sx, sy) => {
                let Some(i) = self.desk.index(h) else { return };
                let (x, y) = self.desk.local(i, sx, sy);
                match &self.desk.hold {
                    Hold::Move { win, from, start } if *win == h => {
                        let at = dragged(*start, *from, (sx, sy), self.desk.panes[i].size, self.desk.screen);
                        self.desk.put(i, at);
                    }
                    Hold::Slide(win, s, r, thick) if *win == h => {
                        let (s, r, thick) = (s.clone(), *r, *thick);
                        self.slide(&s, r, thick, x);
                    }
                    _ => {
                        let _ = self.desk.with(i, &self.st, self.motion, |cx, s| {
                            let place = s.page.hit(x, y);
                            s.page.hover(cx, place)
                        });
                    }
                }
            }
            Ev::Leave(h) => {
                if let Some(i) = self.desk.index(h) {
                    let _ = self.desk.with(i, &self.st, self.motion, |cx, s| s.page.hover(cx, None));
                }
            }
            Ev::Press(h, Button::Left, sx, sy) => {
                let Some(i) = self.desk.index(h) else { return };
                // Our window takes no focus, so what is open does not hear of this click by itself.
                if self.shown.menu.is_some() {
                    self.close_menu();
                }
                if closes(self.panel()) {
                    self.close(true);
                }
                let (x, y) = self.desk.local(i, sx, sy);
                let page = &self.desk.panes[i].surface.page;
                let hit = page.hit(x, y).and_then(|p| Some((p, page.spot(p)?.act.clone(), page.place(p)?)));
                self.desk.hold = match hit {
                    Some((_, Act::Slide(s), r)) => {
                        let thick = r.h > 26.0;
                        self.slide(&s, r, thick, x);
                        Hold::Slide(h, s, r, thick)
                    }
                    Some((place, ..)) => Hold::Press(h, place, page.spot(place).map_or_else(String::new, |s| s.label.clone())),
                    None => Hold::Move { win: h, from: (sx, sy), start: self.desk.panes[i].at },
                };
                win::capture(Some(h));
            }
            Ev::Release(h, Button::Left, sx, sy) => {
                // Taken first: letting go of the pointer is reported as if it had been lost.
                let hold = std::mem::take(&mut self.desk.hold);
                win::capture(None);
                let Some(i) = self.desk.index(h) else { return };
                let (x, y) = self.desk.local(i, sx, sy);
                match hold {
                    Hold::Press(win, place, label) if win == h => {
                        let page = &self.desk.panes[i].surface.page;
                        // It counts only when let go where it went down.
                        if !same_button(page.hit(x, y), page.spot(place).map_or("", |s| &s.label), place, &label) {
                            return;
                        }
                        let (Some(act), Some(from), Some(ctx)) = (page.spot(place).map(|s| s.act.clone()), page.place(place), self.desk.ctx) else { return };
                        let day = self.st.day;
                        self.act(act.clone(), At { monitor: ctx.monitor, slot: Slot::Sheet, from, x, y });
                        let chosen = day_after(&act, day, self.st.day);
                        if chosen != self.st.day {
                            self.st.day = chosen;
                            self.dirty |= topic::VIEW;
                        }
                    }
                    Hold::Slide(win, s, ..) if win == h => self.slide_end(&s),
                    Hold::Move { win, from, start } if win == h && (sx - from.0).abs().max((sy - from.1).abs()) >= STILL => {
                        let p = &self.desk.panes[i];
                        let (k, at) = (p.kind, dragged(start, from, (sx, sy), p.size, self.desk.screen));
                        self.set(|c| match k {
                            DeskWidget::Calendar => c.widgets.calendar_at = Some(at),
                            DeskWidget::Music => c.widgets.music_at = Some(at),
                        });
                    }
                    _ => {}
                }
            }
            Ev::Wheel(h, turn, sx, sy) => {
                let Some(i) = self.desk.index(h) else { return };
                let at = self.desk.local(i, sx, sy);
                let _ = self.desk.with(i, &self.st, self.motion, |cx, s| {
                    let what = s.what.clone();
                    s.page.scroll(cx, &what, Some(at), turn)
                });
            }
            _ => {}
        }
    }
    /// Something else took the pointer: nothing is kept of what it was doing.
    pub fn desk_lost(&mut self) {
        match std::mem::take(&mut self.desk.hold) {
            Hold::Move { win, start, .. } => {
                if let Some(i) = self.desk.index(win) {
                    self.desk.put(i, start);
                }
            }
            Hold::Slide(_, s, ..) => self.slide_end(&s),
            _ => {}
        }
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
    fn a_dragged_widget_follows_the_pointer_and_stays_on_the_screen() {
        let s = (0, 0, 2880, 1800);
        assert_eq!(dragged([100, 100], (500, 500), (530, 460), (768, 900), s), [130, 60]);
        assert_eq!(dragged([100, 100], (500, 500), (-900, 500), (768, 900), s), [0, 100]);
    }
    #[test]
    fn a_way_to_the_panel_keeps_the_chosen_day() {
        let d = |day| Date::new(2026, 12, day);
        assert_eq!(day_after(&Act::Open(What::Calendar), d(15), d(30)), d(15), "what is added goes there");
        assert_eq!(day_after(&Act::Day(d(20)), d(15), d(20)), d(20));
    }
    #[test]
    fn the_music_card_works_only_while_it_can_be_seen() {
        assert!(seen(true, true, false, false, true));
        for (there, visible, game, covered, song) in [(false, true, false, false, true), (true, false, false, false, true), (true, true, true, false, true), (true, true, false, true, true), (true, true, false, false, false)] {
            assert!(!seen(there, visible, game, covered, song));
        }
    }
    #[test]
    fn a_card_that_grows_stays_on_the_screen_and_goes_back() {
        let s = (0, 0, 2880, 1800);
        assert_eq!(settle_at([100, 900], (768, 900), s), [100, 900]);
        assert_eq!(settle_at([100, 900], (768, 1100), s), [100, 700]);
    }
    #[test]
    fn a_press_on_a_widget_closes_what_is_open_beside_the_bar() {
        assert!(closes(Some(&What::Widget(smooth_core::config::Island::Settings))));
        assert!(closes(Some(&What::Calendar)));
        assert!(!closes(Some(&What::Settings(crate::state::Page::General))) && !closes(None));
    }
    #[test]
    fn a_button_that_changed_under_the_pointer_does_not_count() {
        let p = Place::Chrome(1);
        assert!(same_button(Some(p), "Later", p, "Later"));
        assert!(!same_button(Some(p), "Delete", p, "Later"));
        assert!(!same_button(None, "Later", p, "Later"));
    }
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
