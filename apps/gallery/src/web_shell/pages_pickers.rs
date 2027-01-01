//! Portal showcase pages for `v0.5` Batch `D2` (`pickers` feature):
//! `K-051 KitDatePicker` (`#date-picker`), `K-052 KitTimePicker` (`#time-picker`),
//! `K-053 KitColorPicker` (`#color-picker`), and `K-054 KitTagInput` (`#tag-input`).

use makepad_kit::makepad_widgets::*;
#[cfg(feature = "pickers")]
use makepad_kit::prelude::*;

#[cfg(feature = "pickers")]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*

    mod.web_pages = mod.web_pages || {}

    mod.web_pages.DatePickerPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        dp_leap_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Leap 2024-02-29"
                        }
                        dp_bad_2025_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject 2025-02-29"
                        }
                        dp_clamp_jan31_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Jan 31 +1m Clamp"
                        }
                        dp_week_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle Mon/Sun"
                        }
                        dp_open_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Calendar"
                        }
                        dp_cross_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Test Crossed Range"
                        }
                    }

                    dp_hero := KitDatePicker{
                        width: 340.0
                        label: "Release cutoff date"
                        required: true
                        value_iso: "2024-02-29"
                        description: "Proleptic Gregorian calendar value (zero timezone day shift)."
                    }

                    dp_range_hero := KitDateRangePicker{
                        width: 460.0
                        label: "Rollout window (Start -> End)"
                        value_iso: "2024-02-28"
                        end_value_iso: "2024-03-04"
                    }

                    dp_status := KitLabelCaption{
                        width: Fill
                        text: "date-picker/leap-range · Committed: Some(2024-02-29) · Range: 2024-02-28..2024-03-04 · WeekStart: Sunday"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\nrelease_date := KitDatePicker{\n    width: 320.0\n    label: \"Release cutoff date\"\n    value_iso: \"2024-02-29\"\n}"
                }
            }
        }

        H2{ text: "Leap Days & Range Rules" }
        BodyCopy{
            text: "`KitDatePicker` and `KitDateRangePicker` store pure civil `CalendarDate` values (`year/month/day`) without touching UTC timestamps or local DST offsets. `2024-02-29` validates cleanly while `2025-02-29` is rejected without overwriting committed state; paging months clamps `Jan 31 -> Feb 28/29`; and `Escape` closes the 6×7 keyboard calendar grid while restoring draft text and trigger focus."
        }
    }

    mod.web_pages.TimePickerPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        tp_0000_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "00:00 / 12:00 AM"
                        }
                        tp_1200_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "12:00 / 12:00 PM"
                        }
                        tp_2359_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "23:59 / 11:59 PM"
                        }
                        tp_toggle_fmt_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle 12h / 24h"
                        }
                        tp_bad_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject 25:99"
                        }
                        tp_open_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Slots"
                        }
                    }

                    tp_hero := KitTimePicker{
                        width: 340.0
                        label: "Maintenance window start"
                        value_24h: "23:59"
                        step_minutes: 15
                        include_end_of_day: true
                        description: "15-minute slots with explicit 23:59 (11:59 PM) end-of-day terminal."
                    }

                    tp_status := KitLabelCaption{
                        width: Fill
                        text: "time-picker/midnight · Committed: Some(23:59 / 1439m) · Format: H24 · Slots: 97 (ends 23:59)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\ncutoff_time := KitTimePicker{\n    width: 320.0\n    label: \"Maintenance window\"\n    value_24h: \"23:59\"\n    step_minutes: 15\n}"
                }
            }
        }

        H2{ text: "12h/24h & 23:59 Step" }
        BodyCopy{
            text: "`KitTimePicker` represents local wall-clock time as `minutes_of_day` (`0..1440`), guaranteeing lossless 12-hour and 24-hour roundtrips across `00:00` (`12:00 AM`), `12:00` (`12:00 PM`), and `23:59` (`11:59 PM`), resolving `15m` step terminal boundaries via `TimeEndOfDayPolicy`, and rejecting malformed drafts without writeback."
        }
    }

    mod.web_pages.ColorPickerPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        cp_zero_alpha_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Alpha -> 0% (Keep RGB)"
                        }
                        cp_full_alpha_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Alpha -> 100%"
                        }
                        cp_partial_hex_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reject Partial #256"
                        }
                        cp_cancel_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Cancel Preview"
                        }
                        cp_open_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Open Color Studio"
                        }
                    }

                    cp_hero := KitColorPicker{
                        width: 380.0
                        label: "Accent brand color"
                        value_hex: "#2563EB"
                    }

                    cp_status := KitLabelCaption{
                        width: Fill
                        text: "color-picker/cancel-alpha · Committed: #2563EB (RGB 37,99,235 α=100.0%) · Preview: #2563EB · Commits: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\naccent := KitColorPicker{\n    width: 360.0\n    label: \"Accent brand color\"\n    value_hex: \"#2563EB\"\n}"
                }
            }
        }

        H2{ text: "Zero-Alpha RGB & Cancel" }
        BodyCopy{
            text: "`KitColorPicker` stores un-premultiplied `(ColorSpaceTag, r, g, b, alpha_permille)` separately from live drag previews and typed HEX/RGBA drafts. Dropping `alpha` to `0%` preserves `(37, 99, 235)` bit-exact; continuous drags on the SV square, Hue bar, or Alpha bar emit `PreviewChanged` only and commit once on release; and partial HEX (`#256`) or `Escape` cancellation never pollutes the committed color."
        }
    }

    mod.web_pages.TagInputPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 20

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: Fill height: Fit flow: Down spacing: 12

                    FlowView{
                        width: Fill height: Fit flow: Right{ wrap: true } align: Align{ y: 0.5 } spacing: 8
                        ti_ime_sim_btn := KitButton{
                            height: 28 draw_bg.border_radius: 8.0 text: "Sim IME Comma/Backspace"
                        }
                        ti_paste_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Paste Dedup Burst"
                        }
                        ti_dup_lee_btn := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Add Duplicate 'Lee' IDs"
                        }
                        ti_reset_btn := KitButtonGhost{
                            height: 28 draw_bg.border_radius: 8.0 text: "Reset Tags"
                        }
                    }

                    ti_hero := KitTagInput{
                        width: Fill
                        label: "Project topics & owners"
                        max_tags: 5
                        description: "Type a tag + comma/Enter, use ArrowLeft/Backspace across chips, or paste comma-separated tags."
                    }

                    ti_status := KitLabelCaption{
                        width: Fill
                        text: "tag-input/ime-backspace · Tags (2): [Makepad (t-1), Rust (t-2)] · IME Guard: Ready"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "// Cargo.toml: makepad-kit = { ..., features = [\"pickers\"] }\nuse mod.kit.*\n\ntopics := KitTagInput{\n    width: Fill\n    label: \"Project topics\"\n    max_tags: 5\n}"
                }
            }
        }

        H2{ text: "IME Guard & Stable IDs" }
        BodyCopy{
            text: "`KitTagInput` pairs `KitTextInput` with removable chips whose stable `id`s are decoupled from display `label`s. During active CJK IME preedit (`is_composing()`), comma delimiters and `Backspace` strictly edit preedit text without splitting tags or deleting the trailing chip; multi-tag pastes honor host deduplication and `max_tags` limits."
        }
    }
}

#[cfg(not(feature = "pickers"))]
script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    mod.web_pages = mod.web_pages || {}
    mod.web_pages.DatePickerPage = View{ visible: false }
    mod.web_pages.TimePickerPage = View{ visible: false }
    mod.web_pages.ColorPickerPage = View{ visible: false }
    mod.web_pages.TagInputPage = View{ visible: false }
}

#[cfg(feature = "pickers")]
#[derive(Default)]
pub struct PickersPagesState {
    color_commits: usize,
}

#[cfg(feature = "pickers")]
impl PickersPagesState {
    pub fn init(&mut self, cx: &mut Cx, ui: &WidgetRef) {
        self.color_commits = 0;
        let dp = ui.kit_date_picker(cx, ids!(dp_hero));
        dp.set_date(cx, CalendarDate::try_new(2024, 2, 29).ok());
        dp.set_disabled_dates(cx, CalendarDate::try_new(2024, 3, 5));

        let dpr = ui.kit_date_picker(cx, ids!(dp_range_hero));
        if let (Ok(s), Ok(e)) = (
            CalendarDate::try_new(2024, 2, 28),
            CalendarDate::try_new(2024, 3, 4),
        ) {
            dpr.set_range(
                cx,
                Some(DateRangeValue { start: s, end: e }),
                DateRangeCrossPolicy::RejectCrossed,
            );
        }

        let tp = ui.kit_time_picker(cx, ids!(tp_hero));
        tp.set_time(cx, Some(LocalTime::END_OF_DAY));

        let cp = ui.kit_color_picker(cx, ids!(cp_hero));
        cp.set_color(
            cx,
            ColorValue::new_rgba_permille(ColorSpaceTag::Srgb, 37, 99, 235, 1000),
        );

        let ti = ui.kit_tag_input(cx, ids!(ti_hero));
        ti.set_tags(
            cx,
            vec![TagItem::new("t-1", "Makepad"), TagItem::new("t-2", "Rust")],
        );

        self.sync_dp_status(cx, ui, "Ready (Leap 2024-02-29)");
        self.sync_tp_status(cx, ui, "Ready (23:59)");
        self.sync_cp_status(cx, ui, "Ready (#2563EB)");
        self.sync_ti_status(cx, ui, "Ready");
    }

    pub fn close_overlays(&self, cx: &mut Cx, ui: &WidgetRef) {
        ui.kit_date_picker(cx, ids!(dp_hero)).close_popup(cx);
        ui.kit_date_picker(cx, ids!(dp_range_hero)).close_popup(cx);
        ui.kit_time_picker(cx, ids!(tp_hero)).close_popup(cx);
        ui.kit_color_picker(cx, ids!(cp_hero)).close_popup(cx);
    }

    fn sync_dp_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let dp = ui.kit_date_picker(cx, ids!(dp_hero));
        let dpr = ui.kit_date_picker(cx, ids!(dp_range_hero));
        let c = dp
            .committed()
            .map(|d| d.to_string())
            .unwrap_or_else(|| "None".to_owned());
        let r = dpr
            .committed_range()
            .map(|rv| format!("{}..{}", rv.start, rv.end))
            .unwrap_or_else(|| "None".to_owned());
        let ws = dp
            .borrow()
            .map(|w| format!("{:?}", w.state().week_start()))
            .unwrap_or_default();
        ui.label(cx, ids!(dp_status)).set_text(
            cx,
            &format!(
                "date-picker/leap-range · {note} · Committed: {c} · Range: {r} · WeekStart: {ws}"
            ),
        );
    }

    fn sync_tp_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let tp = ui.kit_time_picker(cx, ids!(tp_hero));
        let fmt_k = tp.clock_format();
        let c = tp
            .committed()
            .map(|t| format!("{} ({}m)", t.format_with(fmt_k), t.minutes_of_day()))
            .unwrap_or_else(|| "None".to_owned());
        ui.label(cx, ids!(tp_status)).set_text(
            cx,
            &format!("time-picker/midnight · {note} · Committed: {c} · Format: {fmt_k:?}"),
        );
    }

    fn sync_cp_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let cp = ui.kit_color_picker(cx, ids!(cp_hero));
        let c = cp.committed();
        let p = cp.preview();
        ui.label(cx, ids!(cp_status)).set_text(
            cx,
            &format!(
                "color-picker/cancel-alpha · {note} · Committed: {} (RGB {},{},{} α={:.1}%) · Preview: RGB({},{},{}) α={:.1}% · Commits: {}",
                c.format_auto_hex(),
                c.r,
                c.g,
                c.b,
                (c.alpha_permille as f64) / 10.0,
                p.r,
                p.g,
                p.b,
                (p.alpha_permille as f64) / 10.0,
                self.color_commits
            ),
        );
    }

    fn sync_ti_status(&self, cx: &mut Cx, ui: &WidgetRef, note: &str) {
        let ti = ui.kit_tag_input(cx, ids!(ti_hero));
        let tags = ti.tags();
        let summary: Vec<String> = tags
            .iter()
            .map(|t| format!("{} ({})", t.label, t.id))
            .collect();
        ui.label(cx, ids!(ti_status)).set_text(
            cx,
            &format!(
                "tag-input/ime-backspace · {note} · Tags ({}): [{}]",
                tags.len(),
                summary.join(", ")
            ),
        );
    }

    pub fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        // K-051 DatePicker actions:
        let dp = ui.kit_date_picker(cx, ids!(dp_hero));
        let dpr = ui.kit_date_picker(cx, ids!(dp_range_hero));
        if ui.button(cx, ids!(dp_leap_btn)).clicked(actions) {
            dp.set_date(cx, CalendarDate::try_new(2024, 2, 29).ok());
            self.sync_dp_status(cx, ui, "Set leap day 2024-02-29");
            return Some("Set DatePicker 2024-02-29".to_owned());
        }
        if ui.button(cx, ids!(dp_bad_2025_btn)).clicked(actions) {
            ui.kit_text_input(cx, ids!(dp_hero.control_row.input))
                .set_text_reset(cx, "2025-02-29");
            dp.submit_typed_draft(cx);
            self.sync_dp_status(cx, ui, "Rejected 2025-02-29 (kept committed)");
            return Some("Rejected invalid 2025-02-29".to_owned());
        }
        if ui.button(cx, ids!(dp_clamp_jan31_btn)).clicked(actions) {
            dp.set_date(cx, CalendarDate::try_new(2025, 1, 31).ok());
            let clamped = dp.page_months(cx, 1);
            dp.set_date(cx, clamped);
            self.sync_dp_status(cx, ui, "Clamped 2025-01-31 +1m -> 2025-02-28");
            return Some("Clamped Jan 31 -> Feb 28".to_owned());
        }
        if ui.button(cx, ids!(dp_week_btn)).clicked(actions) {
            let cur = dp
                .borrow()
                .map(|w| w.state().week_start())
                .unwrap_or(WeekStart::Sunday);
            let next = if cur == WeekStart::Sunday {
                WeekStart::Monday
            } else {
                WeekStart::Sunday
            };
            dp.set_week_start(cx, next);
            self.sync_dp_status(cx, ui, &format!("WeekStart -> {next:?}"));
            return Some(format!("DatePicker week start -> {next:?}"));
        }
        if ui.button(cx, ids!(dp_open_btn)).clicked(actions) {
            dp.open_popup(cx);
            self.sync_dp_status(cx, ui, "Opened calendar grid");
            return Some("Opened DatePicker calendar".to_owned());
        }
        if ui.button(cx, ids!(dp_cross_btn)).clicked(actions) {
            ui.kit_text_input(cx, ids!(dp_range_hero.control_row.input))
                .set_text_reset(cx, "2024-03-10");
            ui.kit_text_input(cx, ids!(dp_range_hero.control_row.end_input))
                .set_text_reset(cx, "2024-03-02");
            dpr.submit_typed_draft(cx);
            self.sync_dp_status(cx, ui, "Rejected crossed range 03-10..03-02");
            return Some("Rejected crossed date range".to_owned());
        }
        if dp.date_committed(actions).is_some()
            || dpr.range_committed(actions).is_some()
            || dp.rejected(actions).is_some()
            || dpr.rejected(actions).is_some()
            || dp.cancelled(actions)
            || dpr.cancelled(actions)
        {
            self.sync_dp_status(cx, ui, "Updated date state");
            return Some("Updated DatePicker".to_owned());
        }

        // K-052 TimePicker actions:
        let tp = ui.kit_time_picker(cx, ids!(tp_hero));
        if ui.button(cx, ids!(tp_0000_btn)).clicked(actions) {
            tp.set_time(cx, Some(LocalTime::MIDNIGHT));
            self.sync_tp_status(cx, ui, "Set 00:00 / 12:00 AM");
            return Some("Set TimePicker 00:00".to_owned());
        }
        if ui.button(cx, ids!(tp_1200_btn)).clicked(actions) {
            tp.set_time(cx, Some(LocalTime::NOON));
            self.sync_tp_status(cx, ui, "Set 12:00 / 12:00 PM");
            return Some("Set TimePicker 12:00".to_owned());
        }
        if ui.button(cx, ids!(tp_2359_btn)).clicked(actions) {
            tp.set_time(cx, Some(LocalTime::END_OF_DAY));
            self.sync_tp_status(cx, ui, "Set 23:59 / 11:59 PM");
            return Some("Set TimePicker 23:59".to_owned());
        }
        if ui.button(cx, ids!(tp_toggle_fmt_btn)).clicked(actions) {
            let next = match tp.clock_format() {
                TimeClockFormat::H24 => TimeClockFormat::H12,
                TimeClockFormat::H12 => TimeClockFormat::H24,
            };
            tp.set_clock_format(cx, next);
            self.sync_tp_status(cx, ui, &format!("Toggled {next:?}"));
            return Some(format!("TimePicker format -> {next:?}"));
        }
        if ui.button(cx, ids!(tp_bad_btn)).clicked(actions) {
            ui.kit_text_input(cx, ids!(tp_hero.control_row.input))
                .set_text_reset(cx, "25:99");
            tp.submit_typed_draft(cx);
            self.sync_tp_status(cx, ui, "Rejected 25:99 (kept committed)");
            return Some("Rejected invalid 25:99".to_owned());
        }
        if ui.button(cx, ids!(tp_open_btn)).clicked(actions) {
            tp.open_popup(cx);
            self.sync_tp_status(cx, ui, "Opened time slots");
            return Some("Opened TimePicker slots".to_owned());
        }
        if tp.time_committed(actions).is_some()
            || tp.format_changed(actions).is_some()
            || tp.rejected(actions).is_some()
            || tp.cancelled(actions)
        {
            self.sync_tp_status(cx, ui, "Updated time state");
            return Some("Updated TimePicker".to_owned());
        }

        // K-053 ColorPicker actions:
        let cp = ui.kit_color_picker(cx, ids!(cp_hero));
        if ui.button(cx, ids!(cp_zero_alpha_btn)).clicked(actions) {
            let _ = cp.set_preview_alpha_permille(cx, 0);
            self.sync_cp_status(cx, ui, "Preview α=0% (RGB preserved)");
            return Some("Set ColorPicker preview alpha -> 0%".to_owned());
        }
        if ui.button(cx, ids!(cp_full_alpha_btn)).clicked(actions) {
            let _ = cp.set_preview_alpha_permille(cx, 1000);
            self.sync_cp_status(cx, ui, "Restored α=100% (exact RGB)");
            return Some("Restored ColorPicker alpha -> 100%".to_owned());
        }
        if ui.button(cx, ids!(cp_partial_hex_btn)).clicked(actions) {
            ui.kit_text_input(cx, ids!(cp_hero.control_row.input))
                .set_text_reset(cx, "#256");
            cp.submit_typed_draft(cx);
            self.sync_cp_status(cx, ui, "Rejected partial HEX #256");
            return Some("Rejected partial HEX #256".to_owned());
        }
        if ui.button(cx, ids!(cp_cancel_btn)).clicked(actions) {
            cp.cancel_preview(cx);
            self.sync_cp_status(cx, ui, "Cancelled preview (restored committed)");
            return Some("Cancelled ColorPicker preview".to_owned());
        }
        if ui.button(cx, ids!(cp_open_btn)).clicked(actions) {
            cp.open_popup(cx);
            self.sync_cp_status(cx, ui, "Opened Color Studio");
            return Some("Opened ColorPicker studio".to_owned());
        }
        if cp.color_committed(actions).is_some() {
            self.color_commits += 1;
            self.sync_cp_status(cx, ui, "Committed color");
            return Some("Committed ColorPicker".to_owned());
        }
        if cp.preview_changed(actions).is_some()
            || cp.rejected(actions).is_some()
            || cp.cancelled(actions).is_some()
        {
            self.sync_cp_status(cx, ui, "Updated color preview");
            return Some("Updated ColorPicker".to_owned());
        }

        // K-054 TagInput actions:
        let ti = ui.kit_tag_input(cx, ids!(ti_hero));
        if ui.button(cx, ids!(ti_ime_sim_btn)).clicked(actions) {
            let before = ti.tags().len();
            let rep = ti.paste_or_ingest(cx, "draft,preedit", true);
            let after = ti.tags().len();
            self.sync_ti_status(
                cx,
                ui,
                &format!(
                    "IME preedit guarded (added={}, count {before}->{after})",
                    rep.added.len()
                ),
            );
            return Some("Verified IME preedit comma/backspace guard".to_owned());
        }
        if ui.button(cx, ids!(ti_paste_btn)).clicked(actions) {
            let rep = ti.paste_or_ingest(cx, "WebGL2, rust, Wasm, Shade, Overflow,", false);
            self.sync_ti_status(
                cx,
                ui,
                &format!(
                    "Pasted +{} (rejected {})",
                    rep.added.len(),
                    rep.rejected.len()
                ),
            );
            return Some("Pasted & deduplicated TagInput burst".to_owned());
        }
        if ui.button(cx, ids!(ti_dup_lee_btn)).clicked(actions) {
            ti.set_policy(
                cx,
                TagInputPolicy {
                    dedup: TagDedupPolicy::ByIdOnly,
                    max_tags: Some(6),
                    ..TagInputPolicy::default()
                },
            );
            let _ = ti.add_explicit_tag(cx, TagItem::new("u7", "Lee"));
            let _ = ti.add_explicit_tag(cx, TagItem::new("u9", "Lee"));
            self.sync_ti_status(cx, ui, "Added duplicate 'Lee' labels (u7 & u9)");
            return Some("Added duplicate display tags with distinct IDs".to_owned());
        }
        if ui.button(cx, ids!(ti_reset_btn)).clicked(actions) {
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
            self.sync_ti_status(cx, ui, "Reset tags");
            return Some("Reset TagInput".to_owned());
        }
        if ti.added(actions).is_some()
            || ti.removed(actions).is_some()
            || ti.rejected(actions).is_some()
        {
            self.sync_ti_status(cx, ui, "Updated tags");
            return Some("Updated TagInput".to_owned());
        }

        None
    }
}
