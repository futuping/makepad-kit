//! Shared `shadcn/ui Base` popup card shader (`mod.kit.DrawKitPopupCard`) and
//! `AnchoredPopupController` lifecycle used by anchored floating overlays and pickers.
//!
//! Guarantees:
//! 1. Post-layout `resolved_area_rect` capture & `NextFrame` scroll/resize tracking
//!    (never reading an unclosed `align: Align{ x: 0.5 }` parent turtle mid-`draw_walk`).
//! 2. `event.hits_with_sweep_area(cx, backdrop_area, backdrop_area)` hit-testing so the
//!    popup's own `cx.sweep_lock` never blocks pointer clicks, hovers, wheel scrolls, or drags.
//! 3. `swallow_pointer_until_up` click-away dismissal so clicking outside (or toggling the
//!    trigger button) never penetrates background controls or re-opens on `MouseUp`.
//! 4. Outer scroll pass-through when the cursor scrolls outside `popup_rect`.

#[cfg(feature = "pickers")]
use super::{
    geometry::{
        lift_sweep_lock_for_area, pass_id_for_area, place_anchored_overlay, rects_differ,
        resolve_tracked_anchor_rect, resolved_area_rect, restore_sweep_lock_for_area,
        AnchorTrackState, CapturedOpener,
    },
    KitHost,
};
#[cfg(feature = "pickers")]
use crate::makepad_widgets::overlay_place::{Placement, Side};
use crate::makepad_widgets::*;
use makepad_kit_model::{SelectMetrics, SelectSize};

const SELECT_MD: SelectMetrics = SelectSize::Default.metrics();

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitPopupSurfaceBase = #(DrawKitPopupSurface::script_component(vm))
    mod.kit.DrawKitPopupCard = set_type_default() do #(DrawKitPopupSurface::script_shader(vm)){
        ..mod.draw.DrawQuad
        radius: #(SELECT_MD.popup_radius_px as f32)
        open_t: 1.0
        bg_color: uniform(p.popover)
        stroke_color: uniform(p.popover_stroke)

        vertex: fn() {
            self.vertex_pos = self.clip_and_transform_vertex(
                self.rect_pos - vec2(10.0, 8.0),
                self.rect_size + vec2(20.0, 20.0)
            )
        }

        pixel: fn() {
            let q = self.pos * (self.rect_size + vec2(20.0, 20.0)) - vec2(10.0, 8.0)
            let dpi = max(self.draw_pass.dpi_factor, 0.001)
            let origin = self.rect_pos + self.draw_list.view_shift
            let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
            let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
            let r = min(self.radius, min(hi.x - lo.x, hi.y - lo.y) * 0.5)

            let d = abs(q - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
            let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

            // Tailwind `shadow-md` (`0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)`)
            let ds1 = abs(q - vec2(0.0, 3.0) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
            let sdist1 = length(max(ds1, vec2(0.0))) + min(max(ds1.x, ds1.y), 0.0) - r
            let ds2 = abs(q - vec2(0.0, 1.5) - (lo + hi) * 0.5) - (hi - lo) * 0.5 + vec2(r)
            let sdist2 = length(max(ds2, vec2(0.0))) + min(max(ds2.x, ds2.y), 0.0) - r
            let shadow_a = (
                pow(clamp(1.0 - max(sdist1, 0.0) / 8.0, 0.0, 1.0), 2.0) * 0.10
                + pow(clamp(1.0 - max(sdist2, 0.0) / 4.0, 0.0, 1.0), 2.0) * 0.06
            ) * self.open_t

            let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
            let inside = clamp(0.5 - (dist + 1.0) * dpi, 0.0, 1.0)
            let card = (Pal.premul(self.bg_color) * inside
                + Pal.premul(self.stroke_color) * (outside - inside)) * self.open_t
            let shadow = vec4(0.0, 0.0, 0.0, shadow_a) * (1.0 - outside)
            return card + shadow
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitPopupSurface {
    #[deref]
    draw_super: DrawQuad,
    #[live(10.0)]
    pub radius: f32,
    #[live(1.0)]
    pub open_t: f32,
}

#[cfg(feature = "pickers")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct PopupDrawSpec {
    pub anchor_area: Area,
    pub popup_size: DVec2,
    pub placement: Placement,
}

#[cfg(feature = "pickers")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PopupLifecycleOutcome {
    Continue,
    SwallowingRelease,
    PassOuterScroll,
    AnchorLost,
}

#[cfg(feature = "pickers")]
std::thread_local! {
    static NEXT_ANCHORED_POPUP_TOKEN: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
    static ACTIVE_ANCHORED_POPUP_BY_PASS: std::cell::RefCell<Vec<(Option<DrawPassId>, u64)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(feature = "pickers")]
fn register_active_popup_token(pass_id: Option<DrawPassId>) -> u64 {
    let token = NEXT_ANCHORED_POPUP_TOKEN.with(|c| {
        let cur = c.get();
        c.set(cur.saturating_add(1));
        cur
    });
    ACTIVE_ANCHORED_POPUP_BY_PASS.with(|table| {
        let mut list = table.borrow_mut();
        if let Some(slot) = list.iter_mut().find(|(pid, _)| *pid == pass_id) {
            slot.1 = token;
        } else {
            list.push((pass_id, token));
        }
    });
    token
}

#[cfg(feature = "pickers")]
fn migrate_active_popup_pass(
    old_pass: Option<DrawPassId>,
    new_pass: Option<DrawPassId>,
    token: u64,
) {
    if token == 0 || old_pass == new_pass || new_pass.is_none() {
        return;
    }
    ACTIVE_ANCHORED_POPUP_BY_PASS.with(|table| {
        let mut list = table.borrow_mut();
        if let Some(idx) = list
            .iter()
            .position(|(pid, tok)| *pid == old_pass && *tok == token)
        {
            list.remove(idx);
        }
        if let Some(slot) = list.iter_mut().find(|(pid, _)| *pid == new_pass) {
            if token > slot.1 {
                slot.1 = token;
            }
        } else {
            list.push((new_pass, token));
        }
    });
}

#[cfg(feature = "pickers")]
fn unregister_active_popup_token(pass_id: Option<DrawPassId>, token: u64) {
    if token == 0 {
        return;
    }
    ACTIVE_ANCHORED_POPUP_BY_PASS.with(|table| {
        let mut list = table.borrow_mut();
        list.retain(|(pid, tok)| !(*tok == token && (*pid == pass_id || pid.is_none())));
    });
}

#[cfg(feature = "pickers")]
pub(crate) fn supersede_active_popups_in_pass(pass_id: Option<DrawPassId>) {
    let _ = register_active_popup_token(pass_id);
}

#[cfg(feature = "pickers")]
fn is_popup_superseded_in_pass(pass_id: Option<DrawPassId>, token: u64) -> bool {
    if token == 0 {
        return false;
    }
    ACTIVE_ANCHORED_POPUP_BY_PASS.with(|table| {
        table.borrow().iter().any(|(pid, latest)| {
            *latest > token && (*pid == pass_id || pid.is_none() || pass_id.is_none())
        })
    })
}

#[cfg(feature = "pickers")]
#[derive(Default)]
pub(crate) struct AnchoredPopupController {
    draw_list: Option<DrawList2d>,
    locked: bool,
    swallow_pointer_until_up: bool,
    overlay_dirty: bool,
    active_token: u64,
    opener: CapturedOpener,
    anchor_rect: Rect,
    popup_rect: Rect,
    resolved_side: Option<Side>,
    last_pass_id: Option<DrawPassId>,
    track_next_frame: NextFrame,
    anim_next_frame: NextFrame,
    anim_start: Option<f64>,
    anim_t: f32,
}

#[cfg(feature = "pickers")]
impl Drop for AnchoredPopupController {
    fn drop(&mut self) {
        unregister_active_popup_token(self.last_pass_id, self.active_token);
        self.active_token = 0;
        self.locked = false;
        self.swallow_pointer_until_up = false;
    }
}

#[cfg(feature = "pickers")]
impl AnchoredPopupController {
    pub(crate) fn init_new(&mut self, vm: &mut ScriptVm) {
        self.draw_list = Some(DrawList2d::script_new(vm));
        self.resolved_side = Some(Side::Bottom);
        self.anim_t = 1.0;
    }

    pub(crate) fn redraw(&self, cx: &mut Cx) {
        if let Some(dl) = &self.draw_list {
            dl.redraw(cx);
        }
    }

    pub(crate) fn popup_rect(&self) -> Rect {
        self.popup_rect
    }

    pub(crate) fn anchor_rect(&self) -> Rect {
        self.anchor_rect
    }

    pub(crate) fn last_pass_id(&self) -> Option<DrawPassId> {
        self.last_pass_id
    }

    pub(crate) fn open_t(&self) -> f32 {
        self.anim_t.clamp(0.0, 1.0)
    }

    pub(crate) fn open(&mut self, cx: &mut Cx, anchor_area: Area, fallback_area: Area) {
        if KitHost::has_open_menu_in_pass(cx, self.last_pass_id) {
            KitHost::close_any_menu_in_pass(cx, self.last_pass_id, false, false);
        }
        self.active_token = register_active_popup_token(self.last_pass_id);
        self.opener = CapturedOpener::capture(cx);
        if let Some(rect) =
            resolved_area_rect(cx, anchor_area).or_else(|| resolved_area_rect(cx, fallback_area))
        {
            self.anchor_rect = rect;
        } else {
            self.anchor_rect = Rect::default();
        }
        self.swallow_pointer_until_up = false;
        self.overlay_dirty = true;
        self.anim_start = None;
        self.anim_t = 0.56;
        self.anim_next_frame = cx.new_next_frame();
        self.track_next_frame = cx.new_next_frame();
        self.redraw(cx);
        cx.redraw_all();
    }

    pub(crate) fn close(
        &mut self,
        cx: &mut Cx,
        backdrop_area: Area,
        restore_focus: bool,
        swallow_until_up: bool,
    ) {
        unregister_active_popup_token(self.last_pass_id, self.active_token);
        self.active_token = 0;
        self.popup_rect = Rect::default();
        self.anim_start = None;
        self.anim_t = 1.0;
        self.overlay_dirty = true;
        self.swallow_pointer_until_up = swallow_until_up;
        if !swallow_until_up {
            self.release_lock(cx, backdrop_area);
        }
        if restore_focus {
            let mut opener = std::mem::take(&mut self.opener);
            opener.restore(cx);
        } else {
            self.opener = CapturedOpener::default();
        }
        self.redraw(cx);
        cx.redraw_all();
    }

    pub(crate) fn take_lock(&mut self, cx: &mut Cx, backdrop_area: Area, active: bool) {
        if (active || self.swallow_pointer_until_up) && !self.locked && backdrop_area.is_valid(cx) {
            cx.sweep_lock(backdrop_area);
            self.locked = true;
        }
    }

    pub(crate) fn release_lock(&mut self, cx: &mut Cx, backdrop_area: Area) {
        if self.locked {
            let lifted = lift_sweep_lock_for_area(cx, backdrop_area, &mut self.locked);
            self.locked = false;
            if let Some(mut items) = lifted {
                items.retain(|a| a.draw_list_id() != backdrop_area.draw_list_id());
                restore_sweep_lock_for_area(cx, backdrop_area, true, Some(items));
            }
        }
    }

    pub(crate) fn clear_swallow_and_lock(&mut self, cx: &mut Cx, backdrop_area: Area) {
        self.swallow_pointer_until_up = false;
        self.overlay_dirty = true;
        self.release_lock(cx, backdrop_area);
        self.redraw(cx);
    }

    pub(crate) fn poll_lifecycle(
        &mut self,
        cx: &mut Cx,
        event: &Event,
        is_open: bool,
        owner_visible: bool,
        anchor_area: Area,
        backdrop_area: Area,
    ) -> PopupLifecycleOutcome {
        if matches!(
            event,
            Event::WindowLostFocus(_) | Event::Pause | Event::Background
        ) && !is_open
            && self.swallow_pointer_until_up
        {
            self.clear_swallow_and_lock(cx, backdrop_area);
            return PopupLifecycleOutcome::SwallowingRelease;
        }

        if is_open
            && (is_popup_superseded_in_pass(self.last_pass_id, self.active_token)
                || KitHost::has_open_menu_in_pass(cx, self.last_pass_id))
        {
            return PopupLifecycleOutcome::AnchorLost;
        }

        if self.track_next_frame.is_event(event).is_some() && is_open {
            let draw_list_freed = anchor_area
                .draw_list_id()
                .is_some_and(|id| cx.draw_lists.is_id_freed(id));
            if !owner_visible || draw_list_freed {
                return PopupLifecycleOutcome::AnchorLost;
            }
            match resolve_tracked_anchor_rect(cx, anchor_area) {
                AnchorTrackState::ClippedOut => {
                    return PopupLifecycleOutcome::AnchorLost;
                }
                AnchorTrackState::Live { unclipped, .. } => {
                    if rects_differ(unclipped, self.anchor_rect) {
                        self.anchor_rect = unclipped;
                        self.redraw(cx);
                        cx.redraw_all();
                    }
                }
                AnchorTrackState::PendingRedraw => {}
            }
            self.take_lock(cx, backdrop_area, true);
        }

        if let Some(nf) = self.anim_next_frame.is_event(event) {
            if is_open && self.anim_t < 1.0 {
                let next_t = match self.anim_start {
                    None => {
                        self.anim_start = Some(nf.time);
                        0.70
                    }
                    Some(t0) => {
                        let dt = nf.time - t0;
                        if dt <= 0.0001 || dt >= 0.10 {
                            1.0
                        } else {
                            let p = (dt / 0.10).clamp(0.0, 1.0) as f32;
                            let ease = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
                            0.56 + 0.44 * ease
                        }
                    }
                };
                self.anim_t = next_t;
                self.redraw(cx);
                if self.anim_t < 0.999 {
                    self.anim_next_frame = cx.new_next_frame();
                } else {
                    self.anim_t = 1.0;
                }
            }
        }

        if !is_open && self.swallow_pointer_until_up {
            self.take_lock(cx, backdrop_area, false);
            let released = matches!(event, Event::MouseUp(_) | Event::MouseLeave(_))
                || matches!(
                    event,
                    Event::TouchUpdate(tu)
                        if tu.touches.iter().any(|t| matches!(
                            t.state,
                            makepad_widgets::event::TouchState::Stop
                        ))
                );
            if released {
                self.clear_swallow_and_lock(cx, backdrop_area);
            }
            return PopupLifecycleOutcome::SwallowingRelease;
        }

        if is_open {
            if matches!(
                event,
                Event::Scroll(_) | Event::WindowGeomChange(_) | Event::Actions(_)
            ) {
                self.track_next_frame = cx.new_next_frame();
            }
            if let Event::Scroll(se) = event {
                if !self.popup_rect.contains(se.abs) {
                    self.release_lock(cx, backdrop_area);
                    self.track_next_frame = cx.new_next_frame();
                    return PopupLifecycleOutcome::PassOuterScroll;
                }
            }
        }

        PopupLifecycleOutcome::Continue
    }

    /// Hit-tests `event` against `backdrop_area` using `hits_with_sweep_area` so the popup's
    /// own `cx.sweep_lock` never blocks pointer interaction on the popup!
    pub(crate) fn hits(&mut self, cx: &mut Cx, event: &Event, backdrop_area: Area) -> Hit {
        if !backdrop_area.is_valid(cx) {
            return Hit::Nothing;
        }
        self.take_lock(cx, backdrop_area, true);
        event.hits_with_sweep_area(cx, backdrop_area, backdrop_area)
    }

    pub(crate) fn update_pass_id(&mut self, cx: &Cx2d, view_area: Area) {
        let pass_id = cx.inside_pass().then(|| cx.current_pass_id());
        let resolved = pass_id.or_else(|| pass_id_for_area(cx.cx, view_area));
        if resolved != self.last_pass_id {
            migrate_active_popup_pass(self.last_pass_id, resolved, self.active_token);
            self.last_pass_id = resolved;
        }
    }

    /// Begins the overlay `DrawList2d` pass if `is_open` or `swallow_pointer_until_up`,
    /// clearing stale geometry when closed and returning `Some((draw_list, pass_size, visual_popup_rect, open_t))`
    /// when open so the caller can render popup contents at `visual_popup_rect`.
    pub(crate) fn begin_draw_popup(
        &mut self,
        cx: &mut Cx2d,
        is_open: bool,
        spec: PopupDrawSpec,
        draw_backdrop: &mut DrawQuad,
        draw_popup: &mut DrawKitPopupSurface,
    ) -> Option<(DrawList2d, Rect, f32)> {
        let mut draw_list = self.draw_list.take()?;
        let pass_size = {
            let s = cx.current_pass_size();
            if s.x > 0.0 && s.y > 0.0 {
                s
            } else {
                let t = cx.turtle().rect().size;
                if t.x > 0.0 && t.y > 0.0 {
                    t
                } else {
                    dvec2(800.0, 600.0)
                }
            }
        };

        if !is_open {
            if self.swallow_pointer_until_up {
                self.overlay_dirty = true;
                if cx.has_overlay() {
                    draw_list.begin_popup_overlay(cx);
                } else {
                    draw_list.begin_always(cx);
                }
                cx.begin_root_turtle(pass_size, Layout::default());
                draw_backdrop.draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));
                cx.end_pass_sized_turtle();
                draw_list.end(cx);
                self.take_lock(cx.cx, draw_backdrop.area(), false);
            } else {
                if self.overlay_dirty {
                    self.overlay_dirty = false;
                    if cx.has_overlay() {
                        draw_list.begin_popup_overlay(cx);
                    } else {
                        draw_list.begin_always(cx);
                    }
                    cx.begin_root_turtle(pass_size, Layout::default());
                    cx.end_pass_sized_turtle();
                    draw_list.end(cx);
                }
                self.release_lock(cx.cx, draw_backdrop.area());
            }
            self.draw_list = Some(draw_list);
            return None;
        }

        self.overlay_dirty = true;
        // Never overwrite `self.anchor_rect` mid-frame with an unclosed centered parent turtle;
        // only fall back to the raw inline rect if opened before Frame 0 had any rect, and arm
        // `track_next_frame` to reconcile post-layout coordinates immediately after `end_turtle`.
        let anchor = if self.anchor_rect.size.x > 0.0 && self.anchor_rect.size.y > 0.0 {
            self.anchor_rect
        } else {
            let raw = spec.anchor_area.rect(cx);
            self.anchor_rect = raw;
            self.track_next_frame = cx.new_next_frame();
            raw
        };

        let placed = place_anchored_overlay(
            anchor,
            spec.popup_size,
            pass_size,
            8.0,
            4.0,
            spec.placement,
            false,
        );
        self.resolved_side = Some(placed.side);
        let open_t = self.open_t();
        let slide_px = (1.0 - open_t) as f64 * 2.0;
        let slide_vec = match placed.side {
            Side::Top => dvec2(0.0, slide_px),
            Side::Bottom => dvec2(0.0, -slide_px),
            Side::Left => dvec2(slide_px, 0.0),
            Side::Right => dvec2(-slide_px, 0.0),
        };
        let visual_rect = Rect {
            pos: placed.rect.pos + slide_vec,
            size: placed.rect.size,
        };
        self.popup_rect = visual_rect;

        if cx.has_overlay() {
            draw_list.begin_popup_overlay(cx);
        } else {
            draw_list.begin_always(cx);
        }
        cx.begin_root_turtle(pass_size, Layout::default());

        draw_backdrop.draw_walk(cx, Walk::fill().with_abs_pos(dvec2(0.0, 0.0)));
        draw_popup.radius = SELECT_MD.popup_radius_px as f32;
        draw_popup.open_t = open_t;
        draw_popup.draw_abs(cx, visual_rect);

        Some((draw_list, visual_rect, open_t))
    }

    pub(crate) fn end_draw_popup(
        &mut self,
        cx: &mut Cx2d,
        mut draw_list: DrawList2d,
        backdrop_area: Area,
    ) {
        cx.end_pass_sized_turtle();
        draw_list.end(cx);
        self.draw_list = Some(draw_list);
        self.take_lock(cx.cx, backdrop_area, true);
    }
}

/// Optically centers and clips a single-line string inside `rect` using `DrawText::layout`
/// (bypassing `Flow::Right { wrap: true }` anchor pinning and hardcoded vertical magic offsets).
#[cfg(feature = "pickers")]
pub(crate) fn draw_centered_single_line(
    cx: &mut Cx2d,
    draw_text: &mut DrawText,
    rect: Rect,
    text: &str,
    align_x: f64,
    pad_x: f64,
) {
    let avail_w = (rect.size.x - 2.0 * pad_x).max(1.0);
    let laid = draw_text.layout(
        cx.cx.cx,
        0.0,
        0.0,
        Some((avail_w as f32) / draw_text.font_scale.max(0.0001)),
        false,
        Align::default(),
        text,
    );
    let tw = (laid.size_in_lpxs.width * draw_text.font_scale) as f64;
    let th = (laid.size_in_lpxs.height * draw_text.font_scale) as f64;
    let x_off = pad_x + ((avail_w - tw) * align_x).max(0.0);
    let y_off = ((rect.size.y - th) * 0.5).max(0.0);
    cx.begin_turtle(
        Walk::fixed(rect.size.x, rect.size.y).with_abs_pos(rect.pos),
        Layout {
            padding: Inset {
                left: x_off,
                top: y_off,
                ..Inset::default()
            },
            clip_x: true,
            clip_y: true,
            ..Layout::default()
        },
    );
    draw_text.draw_walk_laidout(cx, Walk::fit(), &laid);
    cx.end_turtle();
}
