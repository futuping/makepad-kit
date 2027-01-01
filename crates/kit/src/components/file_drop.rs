//! Unified drag-drop & keyboard file intake control (`K-056 KitFileDrop`, `features = ["dropzone"]`)
//! aligned with `shadcn/ui Base`.
//!
//! Shares one `FileIntakeIntent` pipeline across drag-and-drop (`Event::Drag` / `Event::Drop` or
//! programmatic drop descriptors), keyboard/button `"Choose files..."`, and system file picker
//! callbacks; passes `FileDescriptor` metadata to host policy validation with explicit per-file
//! rejection reasons (`EmptyFileName`, `UnsupportedType`, `ExceedsMaxSize`, `DuplicateFileId`,
//! `MaxFilesReached`); handles nested drop zones strictly once (innermost active drop zone claims
//! the drop event / sequence token); preserves already-accepted items when the file picker is
//! cancelled; and keeps the full workflow 100% keyboard-completable when drag-and-drop is unavailable.

use crate::makepad_widgets::{
    makepad_platform::file_dialogs::{FileDialog, FileDialogAction},
    *,
};
pub use makepad_kit_model::{
    DropEventClaimToken, FileBatchIntakeReport, FileDescriptor, FileDropState, FileIntakeIntent,
    FileIntakePolicy, FileIntakeSource, FileRejectReason, RejectedFileEntry,
};

const MAX_VISIBLE_FILE_ROWS: usize = 6;

#[derive(Default)]
struct GlobalDropClaimRegistry {
    last_claimed_seq: Option<(u64, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum KitFileDropAction {
    #[default]
    None,
    /// User clicked or pressed Enter/Space on `"Choose files..."` — host opens system picker or supplies files.
    PickerRequested,
    PickerCancelled,
    IntakeProcessed {
        source: FileIntakeSource,
        report: FileBatchIntakeReport,
    },
    FileRemoved(FileDescriptor),
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    let p = mod.kit.palette

    mod.kit.DrawKitFileDropZoneBase = #(DrawKitFileDropZone::script_component(vm))
    set_type_default() do #(DrawKitFileDropZone::script_shader(vm)){
        ..mod.draw.DrawQuad
    }

    mod.kit.FileDropItemRow = RoundedView{
        visible: false
        width: Fill
        height: 30.0
        flow: Right
        align: Align{ y: 0.5 }
        padding: Inset{ left: 10.0 right: 6.0 top: 0.0 bottom: 0.0 }
        spacing: 8.0
        clip_x: false
        clip_y: false
        draw_bg +: {
            color_dither: 0.0
            color: p.secondary
            border_color: p.separator
            border_size: 1.0
            border_radius: 8.0
        }
        mod.kit.KitIconSm{
            draw_icon.svg: mod.kit.icons.file
        }
        item_lbl := mod.kit.KitLabelCaption{
            width: Fill
            text: ""
            draw_text +: {
                color: p.secondary_ink
            }
        }
        item_rm := mod.kit.KitIconButtonGhost{
            width: 22.0
            height: 22.0
            icon_walk: Walk{ width: 12.0 height: 12.0 }
            draw_bg.border_radius: 6.0
            a11y_name: "Remove queued file"
            draw_icon.svg: mod.kit.icons.close
        }
    }

    mod.kit.KitFileDropBase = #(KitFileDrop::register_widget(vm))
    mod.kit.KitFileDrop = set_type_default() do mod.kit.KitFileDropBase{
        width: Fill
        height: Fit
        flow: Down
        spacing: 8.0
        clip_x: false
        clip_y: false
        enabled: true
        drag_enabled: true
        open_system_dialog: true
        multiple: true
        zone_id: "primary-dropzone"
        title: "Drop files here, or use Choose files"
        hint: "CSV, JSON, Parquet, PNG · max 10.00 MiB per file"
        button_text: "Choose files..."

        draw_zone +: {
            bg_color: uniform(p.card)
            hover_bg: uniform(p.secondary)
            disabled_bg: uniform(p.input_disabled_bg)
            stroke_color: uniform(p.input_stroke)
            ring_color: uniform(p.ring)
            pixel: fn() {
                let q = self.pos * self.rect_size
                let dpi = max(self.draw_pass.dpi_factor, 1.0)
                let origin = self.rect_pos + self.draw_list.view_shift
                let lo = floor(origin * dpi + vec2(0.5)) / dpi - origin
                let hi = floor((origin + self.rect_size) * dpi + vec2(0.5)) / dpi - origin
                let box_sz = max(hi - lo, vec2(2.0, 2.0))
                let half = box_sz * 0.5
                let center = (lo + hi) * 0.5
                let r = min(12.0, min(half.x, half.y))
                let rel = q - center
                let d = abs(rel) - half + vec2(r)
                let dist = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r

                let stroke_w = mix(1.0, 1.75, clamp(self.drag_hover, 0.0, 1.0))
                let outside = clamp(0.5 - dist * dpi, 0.0, 1.0)
                let inside = clamp(0.5 - (dist + stroke_w) * dpi, 0.0, 1.0)

                let base_bg = mix(self.bg_color, self.disabled_bg, clamp(self.disabled, 0.0, 1.0))
                let fill_c = mix(base_bg, self.hover_bg, clamp(self.drag_hover, 0.0, 1.0))

                // True arc-length perimeter parametrization so rounded corners never stretch dashes.
                let straight_x = max(box_sz.x - 2.0 * r, 0.0)
                let straight_y = max(box_sz.y - 2.0 * r, 0.0)
                let corner_arc = 1.5707963 * r
                let mut arc_s = 0.0
                if rel.y <= -half.y + r {
                    if rel.x < -half.x + r {
                        let c = vec2(-half.x + r, -half.y + r)
                        let ang = atan2(c.x - rel.x, c.y - rel.y)
                        arc_s = straight_x + straight_y * 2.0 + corner_arc * 3.0 + (1.5707963 - clamp(ang, 0.0, 1.5707963)) * r
                    } else if rel.x > half.x - r {
                        let c = vec2(half.x - r, -half.y + r)
                        let ang = atan2(rel.x - c.x, c.y - rel.y)
                        arc_s = straight_x + clamp(ang, 0.0, 1.5707963) * r
                    } else {
                        arc_s = rel.x - (-half.x + r)
                    }
                } else if rel.y >= half.y - r {
                    if rel.x > half.x - r {
                        let c = vec2(half.x - r, half.y - r)
                        let ang = atan2(rel.y - c.y, rel.x - c.x)
                        arc_s = straight_x + corner_arc + straight_y + clamp(ang, 0.0, 1.5707963) * r
                    } else if rel.x < -half.x + r {
                        let c = vec2(-half.x + r, half.y - r)
                        let ang = atan2(c.x - rel.x, rel.y - c.y)
                        arc_s = straight_x * 2.0 + corner_arc * 2.0 + straight_y + clamp(ang, 0.0, 1.5707963) * r
                    } else {
                        arc_s = straight_x + corner_arc * 2.0 + straight_y + (half.x - r - rel.x)
                    }
                } else if rel.x >= 0.0 {
                    arc_s = straight_x + corner_arc + (rel.y - (-half.y + r))
                } else {
                    arc_s = straight_x * 2.0 + corner_arc * 3.0 + straight_y + (half.y - r - rel.y)
                }
                let total_perim = max(2.0 * (straight_x + straight_y) + 4.0 * corner_arc, 12.0)
                let dash_count = max(floor(total_perim / 10.0 + 0.5), 4.0)
                let dash_phase = fract((arc_s / total_perim) * dash_count)
                let dash_aa = clamp((0.58 - abs(dash_phase - 0.29) * 2.0) * 10.0 * dpi * 0.5 + 0.5, 0.0, 1.0)
                let dash_mask = mix(dash_aa, 1.0, clamp(self.drag_hover, 0.0, 1.0))
                let stroke_c = mix(self.stroke_color, self.ring_color, clamp(self.drag_hover, 0.0, 1.0))
                let stroke_alpha = mix(1.0, 0.55, clamp(self.disabled, 0.0, 1.0)) * dash_mask

                return Pal.premul(fill_c) * inside
                    + Pal.premul(stroke_c) * (outside - inside) * stroke_alpha
            }
        }

        drop_box := View{
            width: Fill
            height: Fit
            flow: Down
            align: Align{ x: 0.5 y: 0.5 }
            spacing: 8.0
            clip_x: false
            clip_y: false

            RoundedView{
                width: 36.0
                height: 36.0
                align: Center
                clip_x: false
                clip_y: false
                draw_bg +: {
                    color_dither: 0.0
                    color: p.secondary
                    border_color: p.separator
                    border_size: 1.0
                    border_radius: 10.0
                }
                mod.kit.KitIcon{
                    draw_icon +: {
                        svg: mod.kit.icons.upload
                        color: p.foreground
                    }
                }
            }
            title_lbl := mod.kit.KitLabel{
                text: "Drop files here, or use Choose files"
            }
            hint_lbl := mod.kit.KitLabelCaption{
                text: "CSV, JSON, Parquet, PNG · max 10.00 MiB per file"
            }
            pick_btn := mod.kit.KitButtonOutline{
                height: 30.0
                draw_bg.border_radius: 8.0
                text: "Choose files..."
            }
            nested_slot := View{
                width: Fill
                height: Fit
                flow: Down
                clip_x: false
                clip_y: false
            }
        }

        accepted_list := View{
            visible: false
            width: Fill
            height: Fit
            flow: Down
            spacing: 5.0
            clip_x: false
            clip_y: false

            file_row_0 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 1" } }
            file_row_1 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 2" } }
            file_row_2 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 3" } }
            file_row_3 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 4" } }
            file_row_4 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 5" } }
            file_row_5 := mod.kit.FileDropItemRow{ item_rm +: { a11y_name: "Remove file 6" } }
        }

        reject_lbl := mod.kit.KitLabelCaption{
            visible: false
            width: Fill
            text: ""
            draw_text +: {
                color: p.destructive_ink
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKitFileDropZone {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    drag_hover: f32,
    #[live]
    disabled: f32,
}

#[derive(Script, WidgetRef, WidgetSet, WidgetRegister)]
pub struct KitFileDrop {
    #[source]
    source: ScriptObjectRef,
    #[deref]
    view: View,

    #[live]
    draw_zone: DrawKitFileDropZone,

    #[live(true)]
    pub enabled: bool,
    #[live(true)]
    pub drag_enabled: bool,
    #[live(true)]
    pub open_system_dialog: bool,
    #[live(true)]
    pub multiple: bool,
    #[live]
    pub zone_id: String,
    #[live]
    pub title: String,
    #[live]
    pub hint: String,
    #[live]
    pub button_text: String,

    #[rust]
    state: FileDropState,
    #[rust]
    seeded: bool,
    #[rust]
    runtime_enabled: bool,
    #[rust]
    runtime_drag_enabled: bool,
    #[rust]
    runtime_open_system_dialog: bool,
    #[rust]
    runtime_multiple: bool,
    #[rust]
    root_area: Area,
    #[rust]
    zone_rect: Rect,
}

impl ScriptHook for KitFileDrop {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        if apply.is_animate() {
            return;
        }
        let cx = vm.cx_mut();
        if !self.seeded && !apply.is_reload() {
            self.seeded = true;
            self.runtime_enabled = self.enabled;
            self.runtime_drag_enabled = self.drag_enabled;
            self.runtime_open_system_dialog = self.open_system_dialog;
            self.runtime_multiple = self.multiple;
            let zid = if self.zone_id.is_empty() {
                "primary-dropzone".to_owned()
            } else {
                self.zone_id.clone()
            };
            self.state.set_zone_id(zid);
            self.state.set_drag_enabled(self.drag_enabled);
        } else if apply.is_reload() {
            self.enabled = self.runtime_enabled;
            self.drag_enabled = self.runtime_drag_enabled;
            self.open_system_dialog = self.runtime_open_system_dialog;
            self.multiple = self.runtime_multiple;
        } else {
            self.runtime_enabled = self.enabled;
            self.runtime_drag_enabled = self.drag_enabled;
            self.runtime_open_system_dialog = self.open_system_dialog;
            self.runtime_multiple = self.multiple;
            if !self.zone_id.is_empty() {
                self.state.set_zone_id(self.zone_id.clone());
            }
            self.state.set_drag_enabled(self.drag_enabled);
        }
        self.sync_chrome(cx);
    }
}

impl WidgetNode for KitFileDrop {
    fn widget_uid(&self) -> WidgetUid {
        self.view.widget_uid()
    }

    fn walk(&mut self, cx: &mut Cx) -> Walk {
        self.view.walk(cx)
    }

    fn area(&self) -> Area {
        if !self.root_area.is_empty() {
            self.root_area
        } else {
            self.draw_zone.area()
        }
    }

    fn visible(&self) -> bool {
        self.view.visible()
    }

    fn set_visible(&mut self, cx: &mut Cx, visible: bool) {
        if !visible {
            self.state.set_drag_hovering(false);
        }
        self.view.set_visible(cx, visible);
    }

    fn redraw(&mut self, cx: &mut Cx) {
        self.draw_zone.redraw(cx);
        self.view.redraw(cx);
    }

    fn children(&self, visit: &mut dyn FnMut(LiveId, WidgetRef)) {
        self.view.children(visit);
    }

    fn search_scope(&self) -> bool {
        self.view.search_scope()
    }

    fn find_widgets_from_point(&self, cx: &Cx, point: DVec2, found: &mut dyn FnMut(&WidgetRef)) {
        self.view.find_widgets_from_point(cx, point, found);
    }

    fn selection_text_len(&self) -> usize {
        self.view.selection_text_len()
    }

    fn selection_point_to_char_index(&self, cx: &Cx, abs: DVec2) -> Option<usize> {
        self.view.selection_point_to_char_index(cx, abs)
    }

    fn selection_set(&mut self, anchor: usize, cursor: usize) {
        self.view.selection_set(anchor, cursor);
    }

    fn selection_clear(&mut self) {
        self.view.selection_clear();
    }

    fn selection_select_all(&mut self) {
        self.view.selection_select_all();
    }

    fn selection_get_text_for_range(&self, start: usize, end: usize) -> String {
        self.view.selection_get_text_for_range(start, end)
    }

    fn selection_get_full_text(&self) -> String {
        self.view.selection_get_full_text()
    }
}

impl KitFileDrop {
    fn own_child(&self, target: LiveId) -> WidgetRef {
        let mut found = WidgetRef::empty();
        self.view.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn direct_child_of(parent: &WidgetRef, target: LiveId) -> WidgetRef {
        let mut found = WidgetRef::empty();
        parent.children(&mut |id, child| {
            if id == target && found.is_empty() {
                found = child;
            }
        });
        found
    }

    fn row_live_id(idx: usize) -> LiveId {
        match idx {
            0 => live_id!(file_row_0),
            1 => live_id!(file_row_1),
            2 => live_id!(file_row_2),
            3 => live_id!(file_row_3),
            4 => live_id!(file_row_4),
            _ => live_id!(file_row_5),
        }
    }

    fn descriptors_from_drag_items(items: &[DragItem]) -> Vec<FileDescriptor> {
        let mut out = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            match item {
                DragItem::VirtualFile(vf) => {
                    out.push(FileDescriptor::new(
                        format!("vf:{}:{}:{}", vf.name, vf.size, idx),
                        vf.name.clone(),
                        vf.mime.clone(),
                        vf.size,
                    ));
                }
                DragItem::FilePath { path, .. } => {
                    let basename = path
                        .rsplit(['/', '\\'])
                        .find(|seg| !seg.is_empty())
                        .unwrap_or(path.as_str());
                    let size = Self::probe_local_file_size(std::path::Path::new(path));
                    out.push(FileDescriptor::new(
                        format!("path:{path}:{size}"),
                        basename,
                        "",
                        size,
                    ));
                }
                DragItem::String { value, .. } if !value.trim().is_empty() => {
                    out.push(FileDescriptor::new(
                        format!("str:{idx}:{value}"),
                        value.clone(),
                        "text/plain",
                        value.len() as u64,
                    ));
                }
                DragItem::String { .. } => {}
            }
        }
        out
    }

    fn probe_local_file_size(path: &std::path::Path) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::fs::metadata(path).map_or(0, |m| m.len())
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = path;
            0
        }
    }

    fn descriptors_from_paths(paths: &[std::path::PathBuf]) -> Vec<FileDescriptor> {
        paths
            .iter()
            .map(|p| {
                let name = p
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.to_string_lossy().into_owned());
                let size = Self::probe_local_file_size(p);
                let full = p.to_string_lossy();
                FileDescriptor::new(format!("dlg:{full}:{size}"), name, "", size)
            })
            .collect()
    }

    fn dialog_id(&self) -> LiveId {
        LiveId::from_num(live_id!(kit_file_drop_dlg).0, self.widget_uid().0)
    }

    /// Opens the real OS / browser file chooser dialog (`<input type="file">` on Web,
    /// `NSOpenPanel` / `IFileOpenDialog` / desktop portal on Native) tagged with this
    /// drop zone's unique `LiveId`.
    pub fn launch_system_file_dialog(&self, cx: &mut Cx) {
        if !self.enabled {
            return;
        }
        let mut dlg = FileDialog::new()
            .set_id(self.dialog_id())
            .set_multiple(self.multiple);
        if !self.title.trim().is_empty() {
            dlg = dlg.set_title(self.title.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            dlg = dlg.want_bytes(true);
        }
        cx.open_select_file_dialog(dlg);
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn is_drag_enabled(&self) -> bool {
        self.drag_enabled
    }

    pub fn is_drag_hovering(&self) -> bool {
        self.state.is_drag_hovering()
    }

    pub fn zone_rect(&self) -> Rect {
        self.zone_rect
    }

    pub fn state(&self) -> &FileDropState {
        &self.state
    }

    pub fn accepted_files(&self) -> &[FileDescriptor] {
        self.state.accepted_files()
    }

    pub fn last_rejections(&self) -> &[RejectedFileEntry] {
        self.state.last_rejections()
    }

    pub fn picker_cancel_count(&self) -> usize {
        self.state.picker_cancel_count()
    }

    pub fn set_enabled(&mut self, cx: &mut Cx, enabled: bool) {
        self.enabled = enabled;
        self.runtime_enabled = enabled;
        if !enabled {
            self.state.set_drag_hovering(false);
        }
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_drag_enabled(&mut self, cx: &mut Cx, drag_enabled: bool) {
        self.drag_enabled = drag_enabled;
        self.runtime_drag_enabled = drag_enabled;
        self.state.set_drag_enabled(drag_enabled);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_policy(&mut self, cx: &mut Cx, policy: FileIntakePolicy) {
        self.state.set_policy(policy);
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    pub fn set_drag_hovering(&mut self, cx: &mut Cx, hovering: bool) {
        let next = hovering && self.enabled && self.drag_enabled;
        if self.state.is_drag_hovering() != next {
            self.state.set_drag_hovering(next);
            self.redraw(cx);
        }
    }

    pub fn clear_all(&mut self, cx: &mut Cx) {
        self.state.clear_all_silent();
        self.sync_chrome(cx);
        self.redraw(cx);
    }

    /// Cancelling the file chooser preserves 100% of already-accepted files!
    pub fn cancel_file_picker(&mut self, cx: &mut Cx) {
        self.state.cancel_file_picker();
        self.sync_chrome(cx);
        cx.widget_action(self.widget_uid(), KitFileDropAction::PickerCancelled);
        self.redraw(cx);
    }

    /// Unified intake handler for keyboard/button chooser, system file dialog, or drag-and-drop.
    /// When `drop_event_seq` is `Some(seq)` (nested drop zones!), only the first (innermost) zone
    /// to claim `seq` processes the drop; outer ancestor zones return `ignored_nested_duplicate = true`.
    pub fn receive_intake(
        &mut self,
        cx: &mut Cx,
        source: FileIntakeSource,
        candidates: Vec<FileDescriptor>,
        drop_event_seq: Option<u64>,
    ) -> FileBatchIntakeReport {
        if !self.enabled {
            return FileBatchIntakeReport::default();
        }
        if source == FileIntakeSource::DragAndDrop && !self.drag_enabled {
            return FileBatchIntakeReport::default();
        }
        if let Some(seq) = drop_event_seq {
            if !cx.has_global::<GlobalDropClaimRegistry>() {
                cx.set_global(GlobalDropClaimRegistry::default());
            }
            let reg = cx.get_global::<GlobalDropClaimRegistry>();
            if let Some((prev_seq, ref owner)) = reg.last_claimed_seq {
                if prev_seq == seq && owner != self.state.zone_id() {
                    return FileBatchIntakeReport {
                        accepted: Vec::new(),
                        rejected: Vec::new(),
                        ignored_nested_duplicate: true,
                    };
                }
            }
            reg.last_claimed_seq = Some((seq, self.state.zone_id().to_owned()));
        }

        let rep = self
            .state
            .process_intake(FileIntakeIntent { source, candidates }, None);
        self.sync_chrome(cx);
        cx.widget_action(
            self.widget_uid(),
            KitFileDropAction::IntakeProcessed {
                source,
                report: rep.clone(),
            },
        );
        self.redraw(cx);
        rep
    }

    fn sync_chrome(&self, cx: &mut Cx) {
        // Resolve strictly via direct children so an outer `KitFileDrop` never mutates
        // identically named child slots inside a nested inner `KitFileDrop`!
        let drop_box = self.own_child(live_id!(drop_box));
        if let Some(mut lbl) =
            Self::direct_child_of(&drop_box, live_id!(title_lbl)).borrow_mut::<Label>()
        {
            lbl.set_text(cx, &self.title);
        }
        let hint = if !self.drag_enabled {
            format!(
                "{} (Drag-and-drop disabled; use keyboard/button picker)",
                self.hint
            )
        } else {
            self.hint.clone()
        };
        if let Some(mut lbl) =
            Self::direct_child_of(&drop_box, live_id!(hint_lbl)).borrow_mut::<Label>()
        {
            lbl.set_text(cx, &hint);
        }
        let pick_btn = Self::direct_child_of(&drop_box, live_id!(pick_btn)).as_button();
        pick_btn.set_enabled(cx, self.enabled);
        if !self.button_text.is_empty() {
            pick_btn.set_text(cx, &self.button_text);
        }

        let files = self.state.accepted_files();
        let acc_list = self.own_child(live_id!(accepted_list));
        acc_list.set_visible(cx, !files.is_empty());
        for i in 0..MAX_VISIBLE_FILE_ROWS {
            let row_w = Self::direct_child_of(&acc_list, Self::row_live_id(i));
            if let Some(f) = files.get(i) {
                row_w.set_visible(cx, true);
                Self::direct_child_of(&row_w, live_id!(item_lbl))
                    .as_label()
                    .set_text(cx, &format!("{}  ·  {}", f.name, f.format_human_size()));
                Self::direct_child_of(&row_w, live_id!(item_rm))
                    .as_button()
                    .set_enabled(cx, self.enabled);
            } else {
                row_w.set_visible(cx, false);
            }
        }

        let rejs = self.state.last_rejections();
        let rej_w = self.own_child(live_id!(reject_lbl));
        rej_w.set_visible(cx, !rejs.is_empty());
        if !rejs.is_empty() {
            let lines: Vec<String> = rejs
                .iter()
                .map(|r| format!("Rejected `{}`: {}", r.file.name, r.reason))
                .collect();
            if let Some(mut lbl) = rej_w.borrow_mut::<Label>() {
                lbl.set_text(cx, &lines.join(" | "));
            }
        }
    }
}

impl Widget for KitFileDrop {
    fn is_interactive(&self) -> bool {
        // Container delegates keyboard stops to inner `pick_btn` & `item_rm` buttons.
        false
    }

    fn semantics(&self, _cx: &Cx, node: &mut a11y_tree::Node) {
        node.role = a11y_tree::Role::Group;
        let name = if !self.title.is_empty() {
            self.title.as_str()
        } else {
            "File drop zone"
        };
        makepad_platform::a11y::set_string(&mut node.name, name);
        let summary = format!(
            "{} accepted, {} rejected",
            self.state.accepted_files().len(),
            self.state.last_rejections().len()
        );
        makepad_platform::a11y::set_string(&mut node.value, &summary);
        node.states.set(a11y_tree::States::DISABLED, !self.enabled);
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if !self.enabled || !self.view.visible() {
            if self.state.is_drag_hovering() {
                self.set_drag_hovering(cx, false);
            }
            return;
        }

        if let Event::Actions(actions) = event {
            let my_dlg_id = self.dialog_id();
            for action in actions {
                if let Some(fda) = action.downcast_ref::<FileDialogAction>() {
                    match fda {
                        FileDialogAction::FileLoaded { id, files } if *id == my_dlg_id => {
                            let candidates = files
                                .iter()
                                .enumerate()
                                .map(|(idx, vf)| {
                                    FileDescriptor::new(
                                        format!("dlg:{}:{}:{}", vf.name, vf.size, idx),
                                        vf.name.clone(),
                                        vf.mime.clone(),
                                        vf.size,
                                    )
                                })
                                .collect();
                            let _ = self.receive_intake(
                                cx,
                                FileIntakeSource::SystemFileChooser,
                                candidates,
                                None,
                            );
                        }
                        FileDialogAction::FileSelected { id, paths } if *id == my_dlg_id => {
                            let candidates = Self::descriptors_from_paths(paths);
                            let _ = self.receive_intake(
                                cx,
                                FileIntakeSource::SystemFileChooser,
                                candidates,
                                None,
                            );
                        }
                        FileDialogAction::FileCancelled { id } if *id == my_dlg_id => {
                            self.cancel_file_picker(cx);
                        }
                        _ => {}
                    }
                }
            }
        }

        // Dispatch children (including any nested inner `KitFileDrop` inside `nested_slot`) FIRST,
        // so an innermost nested drop zone claims `Event::Drag` / `Event::Drop` before outer parents!
        let inner_actions = cx.capture_actions(|cx| {
            self.view.handle_event(cx, event, scope);
        });

        let drop_box = self.own_child(live_id!(drop_box));
        let pick_btn_w = Self::direct_child_of(&drop_box, live_id!(pick_btn));
        let pick_clicked = pick_btn_w
            .borrow::<Button>()
            .is_some_and(|b| b.clicked(&inner_actions));

        let acc_list = self.own_child(live_id!(accepted_list));
        let mut rm_file_id: Option<String> = None;
        for i in 0..MAX_VISIBLE_FILE_ROWS {
            if i < self.state.accepted_files().len() {
                let row_w = Self::direct_child_of(&acc_list, Self::row_live_id(i));
                let rm_w = Self::direct_child_of(&row_w, live_id!(item_rm));
                if rm_w
                    .borrow::<Button>()
                    .is_some_and(|b| b.clicked(&inner_actions))
                {
                    rm_file_id = Some(self.state.accepted_files()[i].id.clone());
                    break;
                }
            }
        }

        cx.extend_actions(inner_actions);

        if matches!(event, Event::DragEnd) && self.state.is_drag_hovering() {
            self.set_drag_hovering(cx, false);
        }

        if self.drag_enabled {
            match event.drag_hits(cx, self.draw_zone.area()) {
                DragHit::Drag(dh) => match dh.state {
                    DragState::In | DragState::Over => {
                        *dh.response.lock().unwrap_or_else(|e| e.into_inner()) = DragResponse::Copy;
                        self.set_drag_hovering(cx, true);
                    }
                    DragState::Out => {
                        self.set_drag_hovering(cx, false);
                    }
                },
                DragHit::Drop(drop_ev) => {
                    self.state.set_drag_hovering(false);
                    let candidates = Self::descriptors_from_drag_items(&drop_ev.items);
                    let _ =
                        self.receive_intake(cx, FileIntakeSource::DragAndDrop, candidates, None);
                    return;
                }
                DragHit::DragEnd => {
                    self.set_drag_hovering(cx, false);
                }
                DragHit::NoHit => {
                    if matches!(event, Event::Drag(_) | Event::Drop(_))
                        && self.state.is_drag_hovering()
                    {
                        self.set_drag_hovering(cx, false);
                    }
                }
            }
        }

        if pick_clicked {
            cx.widget_action(self.widget_uid(), KitFileDropAction::PickerRequested);
            let headless_test = {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    std::env::var_os("MAKEPAD_HIDE_WINDOWS").is_some()
                }
                #[cfg(target_arch = "wasm32")]
                {
                    false
                }
            };
            if self.open_system_dialog && !headless_test {
                self.launch_system_file_dialog(cx);
            }
            return;
        }

        if let Some(fid) = rm_file_id {
            if let Some(removed) = self.state.remove_accepted_by_id(&fid) {
                self.sync_chrome(cx);
                cx.widget_action(self.widget_uid(), KitFileDropAction::FileRemoved(removed));
                self.redraw(cx);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if !self.view.visible() {
            return DrawStep::done();
        }
        cx.begin_turtle(
            walk,
            Layout {
                flow: Flow::Down,
                spacing: 8.0,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );

        self.draw_zone.drag_hover = if self.state.is_drag_hovering() {
            1.0
        } else {
            0.0
        };
        self.draw_zone.disabled = if self.enabled { 0.0 } else { 1.0 };
        self.draw_zone.begin(
            cx,
            Walk::fill_fit(),
            Layout {
                flow: Flow::Down,
                align: Align { x: 0.5, y: 0.5 },
                padding: Inset {
                    top: 18.0,
                    bottom: 18.0,
                    left: 16.0,
                    right: 16.0,
                },
                spacing: 8.0,
                clip_x: false,
                clip_y: false,
                ..Default::default()
            },
        );
        let _ = self
            .own_child(live_id!(drop_box))
            .draw_walk(cx, scope, Walk::fill_fit());
        self.draw_zone.end(cx);
        self.zone_rect = self.draw_zone.area().rect(cx.cx);

        let acc = self.own_child(live_id!(accepted_list));
        if acc.visible() {
            let _ = acc.draw_walk(cx, scope, Walk::fill_fit());
        }
        let rej = self.own_child(live_id!(reject_lbl));
        if rej.visible() {
            let _ = rej.draw_walk(cx, scope, Walk::fill_fit());
        }

        cx.end_turtle_with_area(&mut self.root_area);
        DrawStep::done()
    }
}

impl KitFileDropRef {
    pub fn enabled(&self) -> bool {
        self.borrow().is_some_and(|w| w.enabled())
    }

    pub fn is_drag_enabled(&self) -> bool {
        self.borrow().is_some_and(|w| w.is_drag_enabled())
    }

    pub fn is_drag_hovering(&self) -> bool {
        self.borrow().is_some_and(|w| w.is_drag_hovering())
    }

    pub fn zone_rect(&self) -> Rect {
        self.borrow().map_or(Rect::default(), |w| w.zone_rect())
    }

    pub fn accepted_files(&self) -> Vec<FileDescriptor> {
        self.borrow()
            .map_or_else(Vec::new, |w| w.accepted_files().to_vec())
    }

    pub fn last_rejections(&self) -> Vec<RejectedFileEntry> {
        self.borrow()
            .map_or_else(Vec::new, |w| w.last_rejections().to_vec())
    }

    pub fn picker_cancel_count(&self) -> usize {
        self.borrow().map_or(0, |w| w.picker_cancel_count())
    }

    pub fn set_enabled(&self, cx: &mut Cx, enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_enabled(cx, enabled);
        }
    }

    pub fn set_drag_enabled(&self, cx: &mut Cx, drag_enabled: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_drag_enabled(cx, drag_enabled);
        }
    }

    pub fn set_policy(&self, cx: &mut Cx, policy: FileIntakePolicy) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_policy(cx, policy);
        }
    }

    pub fn set_drag_hovering(&self, cx: &mut Cx, hovering: bool) {
        if let Some(mut w) = self.borrow_mut() {
            w.set_drag_hovering(cx, hovering);
        }
    }

    pub fn clear_all(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.clear_all(cx);
        }
    }

    pub fn cancel_file_picker(&self, cx: &mut Cx) {
        if let Some(mut w) = self.borrow_mut() {
            w.cancel_file_picker(cx);
        }
    }

    pub fn receive_intake(
        &self,
        cx: &mut Cx,
        source: FileIntakeSource,
        candidates: Vec<FileDescriptor>,
        drop_event_seq: Option<u64>,
    ) -> FileBatchIntakeReport {
        self.borrow_mut()
            .map_or_else(FileBatchIntakeReport::default, |mut w| {
                w.receive_intake(cx, source, candidates, drop_event_seq)
            })
    }

    pub fn picker_requested(&self, actions: &Actions) -> bool {
        matches!(
            actions
                .find_widget_action(self.widget_uid())
                .cast::<KitFileDropAction>(),
            KitFileDropAction::PickerRequested
        )
    }

    pub fn picker_cancelled(&self, actions: &Actions) -> bool {
        matches!(
            actions
                .find_widget_action(self.widget_uid())
                .cast::<KitFileDropAction>(),
            KitFileDropAction::PickerCancelled
        )
    }

    pub fn intake_processed(
        &self,
        actions: &Actions,
    ) -> Option<(FileIntakeSource, FileBatchIntakeReport)> {
        if let KitFileDropAction::IntakeProcessed { source, report } = actions
            .find_widget_action(self.widget_uid())
            .cast::<KitFileDropAction>()
        {
            Some((source, report))
        } else {
            None
        }
    }

    pub fn file_removed(&self, actions: &Actions) -> Option<FileDescriptor> {
        if let KitFileDropAction::FileRemoved(f) = actions
            .find_widget_action(self.widget_uid())
            .cast::<KitFileDropAction>()
        {
            Some(f)
        } else {
            None
        }
    }
}
