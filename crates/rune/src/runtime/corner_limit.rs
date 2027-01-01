//! One limit on the corners every window draws, chosen while the app runs.

use std::cell::Cell;

use super::*;

thread_local! {
    /// The limit last chosen for every window (`Tx::set_corner_limit`). Windows and overlays
    /// share the main thread; each runtime follows on its next frame.
    static CHOSEN: Cell<CornerLimit> = const { Cell::new(CornerLimit(None)) };
}

/// The largest corner radius a window draws, in points, or none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CornerLimit(Option<f32>);

impl CornerLimit {
    fn points(limit: Option<f32>) -> Self {
        Self(limit.map(|n| n.max(0.0)))
    }

    /// The limit last chosen on this thread.
    pub(crate) fn chosen() -> Self {
        CHOSEN.get()
    }

    /// The corners a `size` shape asking for `radii` draws with, where a point is `k` of their
    /// units. A limit of 0 squares them all. Any other caps each one, except a corner that
    /// reaches half the shorter side, so pills, dots and switches stay round.
    pub(crate) fn corners(self, radii: [f32; 4], [w, h]: [f32; 2], k: f32) -> [f32; 4] {
        let Some(limit) = self.0 else { return radii };
        let round = w.min(h) * 0.5 - 0.01 * k;
        radii.map(|r| if limit > 0.0 && r >= round { r } else { r.min(limit * k) })
    }

    /// [`Self::corners`] for a shape with the same radius at every corner.
    pub(crate) fn corner(self, radius: f32, size: [f32; 2], k: f32) -> f32 {
        self.corners([radius; 4], size, k)[0]
    }

    /// The radius of a ring `gap` outside a corner already drawn at `radius`: concentric with
    /// it, and square where the limit squares every corner.
    pub(crate) fn ring(self, radius: f32, gap: f32) -> f32 {
        if self.0 == Some(0.0) { 0.0 } else { radius + gap }
    }
}

impl Node {
    /// The box's corner radii in points, `radii` being those it presents. The size it settles at
    /// says whether it is a pill, so a card stays capped while it folds away.
    pub(super) fn corners(&self, radii: [f32; 4], limit: CornerLimit) -> [f32; 4] {
        let [x0, y0, x1, y1] = self.target;
        limit.corners(radii, [x1 - x0, y1 - y0], 1.0)
    }

    /// The radii its rounded clip cuts with (`El::clip_rounded`, `El::clip_corners`), in points:
    /// its own where it gives them, else those its box presents.
    pub(super) fn clip_corners(&self, presented: [f32; 4], limit: CornerLimit) -> Option<[f32; 4]> {
        let radius = self.vis.clip_radius?;
        let radii = self.vis.clip_corners.unwrap_or(if self.vis.radius == [0.0; 4] { [radius; 4] } else { presented });
        Some(self.corners(radii.map(|r| r.max(0.0)), limit))
    }
}

impl<S: 'static> Runtime<S> {
    /// Caps the corners of everything drawn at `limit` points, as `Tx::set_corner_limit` does
    /// from a handler. Every runtime on this thread follows on its next frame, and windows
    /// opened later start with it. Asking for the limit already set costs nothing.
    pub fn set_corner_limit(&mut self, limit: Option<f32>) {
        CHOSEN.set(CornerLimit::points(limit));
        self.follow_corner_limit();
    }

    /// The corner limit in points, or none.
    pub fn corner_limit(&self) -> Option<f32> {
        self.corners.0
    }

    /// Whether `tx` changes the limit.
    pub(super) fn changes_corners(&self, tx: &Tx) -> bool {
        tx.corner_limit.is_some_and(|limit| CornerLimit::points(limit) != self.corners)
    }

    /// Takes up a limit chosen since this runtime last looked. True when the next frame must
    /// build.
    fn follow_corner_limit(&mut self) -> bool {
        let changed = self.corners != CornerLimit::chosen();
        self.corners = CornerLimit::chosen();
        self.dirty |= changed;
        changed
    }

    /// Takes up the font families and the corner limit chosen for every window since this
    /// runtime last looked. True when the next frame must build.
    pub(crate) fn follow_chosen_look(&mut self) -> bool {
        let fonts = self.follow_font_families();
        self.follow_corner_limit() || fonts
    }
}
