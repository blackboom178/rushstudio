//! RushStudio patch: windows and dialogs that always fit the phone they are on.
//!
//! Most of them were laid out for a computer. One that turns out wider than
//! the screen is laid out again with rows that break and widths that give way.
//! One that is taller scrolls. What still doesn't fit after that, such as a
//! wide table, is drawn smaller. A window that fits is left alone.

use core::sync::atomic::{AtomicBool, Ordering};

use emath::{Rect, TSTransform, Vec2, vec2};

use crate::{Context, Id, LayerId, Ui};

static ON: AtomicBool = AtomicBool::new(false);
/// Left, top, right and bottom of the screen that a window must keep out of:
/// the camera, the system's bars and the keyboard. In points.
static EDGES: std::sync::RwLock<[f32; 4]> = std::sync::RwLock::new([0.0; 4]);

const GAP: f32 = 8.0;
const SMALLEST: f32 = 0.5;

pub fn set_fit_windows(on: bool) {
    ON.store(on, Ordering::Relaxed);
}
pub(crate) fn on() -> bool {
    ON.load(Ordering::Relaxed)
}
pub fn set_window_edges(edges: [f32; 4]) {
    if let Ok(mut e) = EDGES.write() {
        *e = edges.map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
    }
}

/// What a window needed the last time it was drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    pub on: bool,
    /// Rows break, widths give way.
    pub narrow: bool,
    pub scroll: bool,
    /// Drawn this much smaller.
    pub scale: f32,
    /// The part of the screen it may use.
    pub room: Rect,
    seen: u64,
    /// Passes in a row that were too wide with the rows already broken.
    over: u8,
    /// How wide it was when it was last made smaller.
    was_wide: f32,
}

impl Fit {
    pub fn load(ctx: &Context, id: Id) -> Self {
        let screen = ctx.content_rect();
        let [l, t, r, b] = EDGES.read().map_or([0.0; 4], |e| *e);
        let mut room = Rect::from_min_max(screen.min + vec2(l + GAP, t + GAP), screen.max - vec2(r + GAP, b + GAP));
        if room.width() < 120.0 || room.height() < 120.0 {
            room = screen;
        }
        let now = ctx.cumulative_pass_nr();
        let new = Self { on: ON.load(Ordering::Relaxed), narrow: false, scroll: false, scale: 1.0, room, seen: now, over: 0, was_wide: 0.0 };
        if !new.on {
            return Self { room: Rect::EVERYTHING, ..new };
        }
        match ctx.data(|d| d.get_temp::<Self>(id.with("rush_fit"))) {
            // Same window, still up. (The keyboard may have changed the height.)
            Some(was) if was.on && now.saturating_sub(was.seen) < 4 && was.room.width() == room.width() => Self { room, seen: now, ..was },
            _ => new,
        }
    }

    /// The room as the window sees it before it is drawn smaller.
    pub fn local_room(&self) -> Rect {
        self.local(self.room)
    }
    pub fn local(&self, r: Rect) -> Rect {
        if self.scale >= 1.0 {
            return r;
        }
        let c = self.room.center();
        Rect::from_min_max(c + (r.min - c) / self.scale, c + (r.max - c) / self.scale)
    }

    fn transform(&self) -> TSTransform {
        if self.scale >= 1.0 {
            return TSTransform::IDENTITY;
        }
        let c = self.room.center().to_vec2();
        TSTransform::from_translation(c) * TSTransform::from_scaling(self.scale) * TSTransform::from_translation(-c)
    }

    pub fn style(&self, ui: &mut Ui) {
        if self.narrow {
            ui.style_mut().narrow = true;
        }
    }

    /// Drawn: `size` is what it took. Lays it out again at once if that's too much.
    pub fn done(mut self, ctx: &Context, id: Id, layer: LayerId, size: Vec2) {
        if !self.on {
            return;
        }
        let was = self;
        let room = self.local_room().size() + Vec2::splat(1.0);
        if size.x > room.x {
            if self.narrow && (self.over >= 4 || size.x < room.x + 6.0) {
                // Near enough, or it was tried.
            } else if self.narrow && self.over > 1 && self.scale < 1.0 && size.x > self.was_wide * 1.02 {
                // It grows with the room it gets, so smaller doesn't help.
                self.scale = 1.0;
                self.over = u8::MAX;
            } else if self.narrow && self.over > 1 {
                self.over += 1;
                self.was_wide = size.x;
                self.scale = (self.scale * room.x / size.x).clamp(SMALLEST, 1.0);
            } else if self.narrow {
                // It may only be settling.
                self.over += 1;
                ctx.request_repaint();
            } else {
                self.narrow = true;
            }
        }
        if size.x <= room.x {
            self.over = if self.scale < 1.0 || self.over == u8::MAX { self.over } else { 0 };
        }
        if size.y > room.y {
            self.scroll = true;
        }
        if self.scale < 1.0 || was.scale < 1.0 {
            ctx.set_transform_layer(layer, self.transform());
        }
        ctx.data_mut(|d| d.insert_temp(id.with("rush_fit"), self));
        if (was.narrow, was.scroll, was.scale, was.over) != (self.narrow, self.scroll, self.scale, self.over) {
            // What it remembers of its size is from the layout that didn't fit.
            ctx.data_mut(|d| d.remove::<super::resize::State>(id.with("resize")));
            ctx.request_discard("a window that has to fit the phone");
            ctx.request_repaint();
        }
    }
}

/// Whether this is in a window or a dialog on a phone, where a finger has to hit things.
pub(crate) fn in_touch_window(ui: &Ui) -> bool {
    super::window::touch_style(ui.ctx()).is_some() && ui.ctx().data(|d| d.get_temp::<Fit>(ui.layer_id().id.with("rush_fit"))).is_some_and(|f| f.on)
}

/// Whether a window with a title is up, on a phone.
pub fn windows_up(ctx: &Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(Id::new("rush_windows_up"))).is_some_and(|n| now.saturating_sub(n) < 4)
}

/// How the layer of a window is drawn smaller, for whoever moves layers about.
pub fn transform_of(ctx: &Context, layer: LayerId) -> TSTransform {
    ctx.data(|d| d.get_temp::<Fit>(layer.id.with("rush_fit"))).map_or(TSTransform::IDENTITY, |f| f.transform())
}

/// How the window or dialog `id` was made to fit: rows broken, scrolling, and
/// how much smaller. For tests.
pub fn how_it_fits(ctx: &Context, id: Id) -> Option<(bool, bool, f32)> {
    ctx.data(|d| d.get_temp::<Fit>(id.with("rush_fit"))).map(|f| (f.narrow, f.scroll, f.scale))
}
