//! Standalone external consumer for `v0.5` Batch `D2` (`--features pickers` solo!):
//! `K-051 KitDatePicker`, `K-052 KitTimePicker`, `K-053 KitColorPicker`, `K-054 KitTagInput`.

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Picker Controls (v0.5 D2)"
                window.inner_size: vec2(1140, 760)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 18
                    flow: Down
                    spacing: 12
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Date, Time, Color & Tag Pickers · v0.5 D2" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        dp_bad_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject 2025-02-29"
                        }
                        dp_clamp_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Jan 31 +1m Clamp"
                        }
                        dp_cross_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Crossed Range"
                        }
                        tp_cycle_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cycle 00:00/12:00/23:59"
                        }
                        tp_fmt_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle 12h/24h"
                        }
                        tp_bad_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject 25:99"
                        }
                        cp_zero_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Alpha 0%"
                        }
                        cp_full_a_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Alpha 100%"
                        }
                        cp_bad_hex_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Partial #256"
                        }
                        cp_cancel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cancel Color"
                        }
                        ti_ime_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Sim IME Guard"
                        }
                        ti_paste_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Paste Burst"
                        }
                        ti_dup_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Dup Lee IDs"
                        }
                        reset_all_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset All"
                        }
                    }

                    // 2x2 Grid of Picker Cards
                    View{
                        width: Fill height: Fit flow: Right spacing: 16
                        clip_x: false clip_y: false

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 14 spacing: 12
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            dp_single := KitDatePicker{
                                label: "Release cutoff date (K-051)"
                                required: true
                                value_iso: "2024-02-29"
                                monday_first: true
                            }
                            dp_range := KitDateRangePicker{
                                label: "Rollout window (Start -> End)"
                                value_iso: "2024-02-28"
                                end_value_iso: "2024-03-04"
                            }
                            tp_main := KitTimePicker{
                                label: "Maintenance window (K-052)"
                                value_24h: "23:59"
                                step_minutes: 15
                                include_end_of_day: true
                            }
                        }

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 14 spacing: 12
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            cp_main := KitColorPicker{
                                label: "Brand accent color (K-053)"
                                value_hex: "#2563EB"
                            }
                            ti_main := KitTagInput{
                                label: "Project topics & owners (K-054)"
                                max_tags: 5
                                description: "IME comma & Backspace guarded; host controls dedup & cap."
                            }
                        }
                    }

                    dp_status := KitLabelCaption{ width: Fill text: "Date: pending" }
                    tp_status := KitLabelCaption{ width: Fill text: "Time: pending" }
                    cp_status := KitLabelCaption{ width: Fill text: "Color: pending" }
                    ti_status := KitLabelCaption{ width: Fill text: "Tags: pending" }
                    echo_status := KitLabelCaption{ width: Fill text: "Echoes: 0" }

                    host := KitHost{}
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    seeded: bool,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
    #[rust]
    time_cycle_idx: usize,
    #[rust]
    dp_rejects: usize,
    #[rust]
    tp_rejects: usize,
    #[rust]
    cp_commits: usize,
    #[rust]
    cp_rejects: usize,
    #[rust]
    ti_ime_guarded: bool,
}

impl App {
    fn init_demo(&mut self, cx: &mut Cx) {
        self.applying_programmatic = true;
        self.time_cycle_idx = 0;
        self.dp_rejects = 0;
        self.tp_rejects = 0;
        self.cp_commits = 0;
        self.cp_rejects = 0;
        self.ti_ime_guarded = false;

        let dp = self.ui.kit_date_picker(cx, ids!(dp_single));
        dp.set_date(cx, CalendarDate::try_new(2024, 2, 29).ok());
        let dpr = self.ui.kit_date_picker(cx, ids!(dp_range));
        dpr.set_range(
            cx,
            Some(DateRangeValue {
                start: CalendarDate::try_new(2024, 2, 28).unwrap(),
                end: CalendarDate::try_new(2024, 3, 4).unwrap(),
            }),
            DateRangeCrossPolicy::RejectCrossed,
        );

        let tp = self.ui.kit_time_picker(cx, ids!(tp_main));
        tp.set_clock_format(cx, TimeClockFormat::H24);
        tp.set_time(cx, Some(LocalTime::END_OF_DAY));

        let cp = self.ui.kit_color_picker(cx, ids!(cp_main));
        cp.set_color(
            cx,
            ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 37, 99, 235, 1000),
        );

        let ti = self.ui.kit_tag_input(cx, ids!(ti_main));
        ti.set_policy(
            cx,
            TagInputPolicy {
                max_tags: Some(5),
                ..TagInputPolicy::default()
            },
        );
        ti.set_tags(
            cx,
            vec![TagItem::new("t-1", "Makepad"), TagItem::new("t-2", "Rust")],
        );

        self.applying_programmatic = false;
        self.sync_status(cx);
    }

    fn sync_status(&self, cx: &mut Cx) {
        let dp = self.ui.kit_date_picker(cx, ids!(dp_single));
        let dpr = self.ui.kit_date_picker(cx, ids!(dp_range));
        let d_val = dp
            .committed()
            .map(|d| d.to_string())
            .unwrap_or_else(|| "none".to_owned());
        let r_val = dpr
            .committed_range()
            .map(|r| format!("{}..{}", r.start, r.end))
            .unwrap_or_else(|| "none".to_owned());
        self.ui.label(cx, ids!(dp_status)).set_text(
            cx,
            &format!(
                "Date: val={d_val} range={r_val} open={} rejects={}",
                dp.is_popup_open(),
                self.dp_rejects
            ),
        );

        let tp = self.ui.kit_time_picker(cx, ids!(tp_main));
        let fmt_k = tp.clock_format();
        let t_val = tp
            .committed()
            .map(|t| format!("{}({})", t.format_with(fmt_k), t.minutes_of_day()))
            .unwrap_or_else(|| "none".to_owned());
        self.ui.label(cx, ids!(tp_status)).set_text(
            cx,
            &format!(
                "Time: val={t_val} fmt={fmt_k:?} open={} rejects={}",
                tp.is_popup_open(),
                self.tp_rejects
            ),
        );

        let cp = self.ui.kit_color_picker(cx, ids!(cp_main));
        let cc = cp.committed();
        let pv = cp.preview();
        self.ui.label(cx, ids!(cp_status)).set_text(
            cx,
            &format!(
                "Color: committed={} preview_rgb=({},{},{}) alpha_pm={} open={} commits={} rejects={}",
                cc.format_auto_hex(),
                pv.r,
                pv.g,
                pv.b,
                pv.alpha_permille,
                cp.is_popup_open(),
                self.cp_commits,
                self.cp_rejects
            ),
        );

        let ti = self.ui.kit_tag_input(cx, ids!(ti_main));
        let tags = ti.tags();
        let list: Vec<String> = tags
            .iter()
            .map(|t| format!("{}:{}", t.id, t.label))
            .collect();
        self.ui.label(cx, ids!(ti_status)).set_text(
            cx,
            &format!(
                "Tags: count={} items=[{}] ime_guarded={}",
                tags.len(),
                list.join(","),
                self.ti_ime_guarded
            ),
        );

        self.ui
            .label(cx, ids!(echo_status))
            .set_text(cx, &format!("Echoes: {}", self.echoes));
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let dp = self.ui.kit_date_picker(cx, ids!(dp_single));
        let dpr = self.ui.kit_date_picker(cx, ids!(dp_range));
        let tp = self.ui.kit_time_picker(cx, ids!(tp_main));
        let cp = self.ui.kit_color_picker(cx, ids!(cp_main));
        let ti = self.ui.kit_tag_input(cx, ids!(ti_main));

        if self.applying_programmatic {
            if dp.date_committed(actions).is_some()
                || dpr.range_committed(actions).is_some()
                || tp.time_committed(actions).is_some()
                || cp.color_committed(actions).is_some()
                || ti.added(actions).is_some()
                || ti.removed(actions).is_some()
            {
                self.echoes += 1;
            }
            return;
        }

        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }

        if self.ui.button(cx, ids!(dp_bad_btn)).clicked(actions) {
            self.ui
                .kit_text_input(cx, ids!(dp_single.control_row.input))
                .set_text_reset(cx, "2025-02-29");
            let sub_acts = cx.capture_actions(|cx| {
                dp.submit_typed_draft(cx);
            });
            if dp.rejected(&sub_acts).is_some() {
                self.dp_rejects += 1;
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dp_clamp_btn)).clicked(actions) {
            self.applying_programmatic = true;
            dp.set_date(cx, CalendarDate::try_new(2025, 1, 31).ok());
            let clamped = dp.page_months(cx, 1);
            dp.set_date(cx, clamped);
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(dp_cross_btn)).clicked(actions) {
            self.ui
                .kit_text_input(cx, ids!(dp_range.control_row.input))
                .set_text_reset(cx, "2024-03-10");
            self.ui
                .kit_text_input(cx, ids!(dp_range.control_row.end_input))
                .set_text_reset(cx, "2024-03-02");
            let sub_acts = cx.capture_actions(|cx| {
                dpr.submit_typed_draft(cx);
            });
            if dpr.rejected(&sub_acts).is_some() {
                self.dp_rejects += 1;
            }
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(tp_cycle_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let targets = [LocalTime::MIDNIGHT, LocalTime::NOON, LocalTime::END_OF_DAY];
            let next_t = targets[self.time_cycle_idx % targets.len()];
            self.time_cycle_idx += 1;
            tp.set_time(cx, Some(next_t));
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(tp_fmt_btn)).clicked(actions) {
            let next = match tp.clock_format() {
                TimeClockFormat::H24 => TimeClockFormat::H12,
                TimeClockFormat::H12 => TimeClockFormat::H24,
            };
            tp.set_clock_format(cx, next);
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(tp_bad_btn)).clicked(actions) {
            self.ui
                .kit_text_input(cx, ids!(tp_main.control_row.input))
                .set_text_reset(cx, "25:99");
            let sub_acts = cx.capture_actions(|cx| {
                tp.submit_typed_draft(cx);
            });
            if tp.rejected(&sub_acts).is_some() {
                self.tp_rejects += 1;
            }
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(cp_zero_a_btn)).clicked(actions) {
            let _ = cx.capture_actions(|cx| {
                let _ = cp.set_preview_alpha_permille(cx, 0);
            });
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(cp_full_a_btn)).clicked(actions) {
            let _ = cx.capture_actions(|cx| {
                let _ = cp.set_preview_alpha_permille(cx, 1000);
            });
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(cp_bad_hex_btn)).clicked(actions) {
            self.ui
                .kit_text_input(cx, ids!(cp_main.control_row.input))
                .set_text_reset(cx, "#256");
            let sub_acts = cx.capture_actions(|cx| {
                cp.submit_typed_draft(cx);
            });
            if cp.rejected(&sub_acts).is_some() {
                self.cp_rejects += 1;
            }
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(cp_cancel_btn)).clicked(actions) {
            let _ = cx.capture_actions(|cx| {
                cp.cancel_preview(cx);
            });
            self.sync_status(cx);
            return;
        }

        if self.ui.button(cx, ids!(ti_ime_btn)).clicked(actions) {
            let before = ti.tags().len();
            let rep = ti.paste_or_ingest(cx, "中文,组词", true);
            self.ti_ime_guarded = rep.added.is_empty() && ti.tags().len() == before;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(ti_paste_btn)).clicked(actions) {
            let _ = cx.capture_actions(|cx| {
                let _ = ti.paste_or_ingest(cx, "WebGL2, rust, Wasm, Shade, Overflow,", false);
            });
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(ti_dup_btn)).clicked(actions) {
            self.applying_programmatic = true;
            let _ = ti.paste_or_ingest(cx, "", false);
            self.ui
                .kit_text_input(cx, ids!(ti_main.frame.input))
                .set_text_reset(cx, "");
            ti.set_policy(
                cx,
                TagInputPolicy {
                    dedup: TagDedupPolicy::ByIdOnly,
                    max_tags: Some(8),
                    ..TagInputPolicy::default()
                },
            );
            let _ = ti.add_explicit_tag(cx, TagItem::new("u7", "Lee"));
            let _ = ti.add_explicit_tag(cx, TagItem::new("u9", "Lee"));
            self.applying_programmatic = false;
            self.sync_status(cx);
            return;
        }
        if self.ui.button(cx, ids!(reset_all_btn)).clicked(actions) {
            self.init_demo(cx);
            return;
        }

        if dp.rejected(actions).is_some() || dpr.rejected(actions).is_some() {
            self.dp_rejects += 1;
        }
        if tp.rejected(actions).is_some() {
            self.tp_rejects += 1;
        }
        if cp.color_committed(actions).is_some() {
            self.cp_commits += 1;
        }
        if cp.rejected(actions).is_some() {
            self.cp_rejects += 1;
        }

        if dp.date_committed(actions).is_some()
            || dpr.range_committed(actions).is_some()
            || dp.cancelled(actions)
            || dpr.cancelled(actions)
            || tp.time_committed(actions).is_some()
            || tp.format_changed(actions).is_some()
            || tp.cancelled(actions)
            || cp.preview_changed(actions).is_some()
            || cp.color_committed(actions).is_some()
            || cp.cancelled(actions).is_some()
            || ti.added(actions).is_some()
            || ti.removed(actions).is_some()
            || ti.rejected(actions).is_some()
        {
            self.sync_status(cx);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        if !vm.is_reload() {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
        }
        makepad_widgets::script_mod(vm);
        makepad_kit::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if !self.seeded && matches!(event, Event::Startup | Event::Draw(_)) {
            self.seeded = true;
            self.init_demo(cx);
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::Draw(_)) && self.seeded {
            self.sync_status(cx);
        }
    }
}
