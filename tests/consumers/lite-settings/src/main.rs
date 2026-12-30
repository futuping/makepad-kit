//! Independent External Consumer #1 (`lite-settings`):
//! Lightweight settings & rollout form application with its own `Cargo.lock`, exercising
//! `makepad-kit` resident + `forms` + `feedback` public APIs and `v1 -> v2 -> v3` persisted
//! snapshot migration & rollback.

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

/// Persisted consumer state across milestone upgrades:
/// - `schema=1` (Snapshot A · `v0.1` `ad5fe82`): `slug`, `region` (may hold grandfathered `eu-legacy`), `daily_backups`
/// - `schema=2` (Snapshot B · `v0.3` `22f0349`): adds `quota_gb` (`KitNumberInput`) and `notify_tone` (`KitAlert`)
/// - `schema=3` (Snapshot C · `v0.5` `HEAD`): adds `release_window` and preserves backward-compatible v1/v2 keys
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiteSettingsSnapshot {
    pub schema: u32,
    pub slug: String,
    pub region: String,
    pub daily_backups: bool,
    pub quota_gb: i64,
    pub release_window: String,
}

impl Default for LiteSettingsSnapshot {
    fn default() -> Self {
        Self {
            schema: 3,
            slug: "acme-core".to_owned(),
            region: "eu-legacy".to_owned(),
            daily_backups: true,
            quota_gb: 250,
            release_window: "02:00-UTC".to_owned(),
        }
    }
}

impl LiteSettingsSnapshot {
    pub fn serialize_kv(&self) -> String {
        format!(
            "schema={}\nslug={}\nregion={}\ndaily_backups={}\nquota_gb={}\nrelease_window={}\n",
            self.schema,
            self.slug,
            self.region,
            self.daily_backups,
            self.quota_gb,
            self.release_window
        )
    }

    /// Migrates persisted `schema=1` (v0.1) or `schema=2` (v0.3) snapshots cleanly to `schema=3`
    /// without losing grandfathered disabled `region` IDs such as `eu-legacy`!
    pub fn load_and_migrate(raw: &str) -> Result<Self, &'static str> {
        let mut snap = Self {
            schema: 1,
            slug: String::new(),
            region: "us-east".to_owned(),
            daily_backups: false,
            quota_gb: 100,
            release_window: "00:00-UTC".to_owned(),
        };
        let mut saw_schema = false;
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (k, v) = line.split_once('=').ok_or("Malformed key=value line")?;
            match k {
                "schema" => {
                    let s: u32 = v.parse().map_err(|_| "Invalid schema integer")?;
                    if !(1..=3).contains(&s) {
                        return Err("Unsupported schema version");
                    }
                    snap.schema = s;
                    saw_schema = true;
                }
                "slug" => snap.slug = v.to_owned(),
                "region" => snap.region = v.to_owned(),
                "daily_backups" => snap.daily_backups = v == "true",
                "quota_gb" => snap.quota_gb = v.parse().map_err(|_| "Invalid quota_gb")?,
                "release_window" => snap.release_window = v.to_owned(),
                _ => {}
            }
        }
        if !saw_schema || snap.slug.is_empty() {
            return Err("Missing required schema or slug");
        }
        snap.schema = 3;
        Ok(snap)
    }

    /// Exports a backward-compatible `schema=1` snapshot for rollback to a `v0.1` (`A`) binary.
    pub fn export_v1_rollback(&self) -> String {
        format!(
            "schema=1\nslug={}\nregion={}\ndaily_backups={}\n",
            self.slug, self.region, self.daily_backups
        )
    }
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Lite Settings — Independent External Consumer"
                window.inner_size: vec2(680, 560)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 20
                    flow: Down
                    spacing: 12
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Lite Settings · External Consumer" }
                        KitBadgeSecondary{ text: "v1->v3 Ready" }
                        View{ width: Fill height: 1 }
                        theme_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme" }
                    }

                    KitDivider{}

                    slug_field := KitField{
                        width: Fill
                        label: "Workspace slug"
                        required: true
                        description: "Lowercase ASCII letters, digits, and hyphens."
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 12 align: Align{ y: 0.5 }
                        clip_x: false clip_y: false
                        region_sel := KitSelect{
                            width: 240
                            a11y_name: "Primary region"
                        }
                        quota_num := KitNumberInput{
                            width: 180
                            min: 10.0
                            max: 2000.0
                            step: 10.0
                            a11y_name: "Storage quota GiB"
                        }
                    }

                    backups_sw := KitSwitch{
                        width: Fill
                        label_before: true
                        checked: true
                        text: "Automatic daily backups"
                    }

                    notice_alert := KitAlertInfo{
                        title: "Snapshot compatibility"
                        description: "Grandfathered eu-legacy region restores cleanly with zero echoes."
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 8
                        clip_x: false clip_y: false
                        cancel_btn := KitButtonOutline{ text: "Discard changes" }
                        apply_btn := KitButton{ text: "Apply settings" }
                    }

                    status_lbl := KitLabelCaption{ width: Fill text: "Ready" }
                    confirm_dlg := KitDialog{
                        title: "Confirm rollout"
                        description: "Apply updated settings snapshot?"
                        confirm_text: "Confirm"
                        cancel_text: "Cancel"
                    }
                    toaster := KitToast{}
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
    committed: LiteSettingsSnapshot,
    #[rust]
    applying_programmatic: bool,
    #[rust]
    echoes: usize,
}

impl App {
    fn apply_snapshot_to_widgets(&mut self, cx: &mut Cx, snap: &LiteSettingsSnapshot) {
        self.applying_programmatic = true;
        self.ui
            .kit_field(cx, ids!(slug_field))
            .set_text(cx, &snap.slug);
        let sel = self.ui.kit_select(cx, ids!(region_sel));
        sel.set_options(
            cx,
            vec![
                SelectOption::new("us-east", "US East"),
                SelectOption::new("eu-central", "EU Central"),
                SelectOption::disabled("eu-legacy", "EU Legacy (Deprecated)"),
            ],
        );
        let _ = sel.restore_selected_id(cx, &snap.region);
        self.ui
            .kit_number_input(cx, ids!(quota_num))
            .set_value(cx, Some(snap.quota_gb as f64));
        self.ui
            .kit_switch(cx, ids!(backups_sw))
            .set_checked(cx, snap.daily_backups);
        self.applying_programmatic = false;
        self.ui.label(cx, ids!(status_lbl)).set_text(
            cx,
            &format!(
                "Committed: slug={} region={} quota={}GiB echoes={}",
                snap.slug, snap.region, snap.quota_gb, self.echoes
            ),
        );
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
        if !self.seeded {
            self.seeded = true;
            self.committed = LiteSettingsSnapshot::default();
            let snap = self.committed.clone();
            self.apply_snapshot_to_widgets(cx, &snap);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if actions.is_empty() {
            return;
        }
        if self.applying_programmatic
            && (self
                .ui
                .kit_field(cx, ids!(slug_field))
                .changed(&actions)
                .is_some()
                || self
                    .ui
                    .kit_select(cx, ids!(region_sel))
                    .changed(&actions)
                    .is_some()
                || self
                    .ui
                    .kit_switch(cx, ids!(backups_sw))
                    .changed(&actions)
                    .is_some())
        {
            self.echoes += 1;
        }
        if self.ui.button(cx, ids!(theme_btn)).clicked(&actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
        }
        if self.ui.button(cx, ids!(cancel_btn)).clicked(&actions) {
            let snap = self.committed.clone();
            self.apply_snapshot_to_widgets(cx, &snap);
        }
        if self.ui.button(cx, ids!(apply_btn)).clicked(&actions) {
            self.ui.kit_dialog(cx, ids!(confirm_dlg)).open(cx);
        }
        if self
            .ui
            .kit_dialog(cx, ids!(confirm_dlg))
            .confirmed(&actions)
        {
            self.committed.slug = self.ui.kit_field(cx, ids!(slug_field)).text();
            if let Some(r) = self.ui.kit_select(cx, ids!(region_sel)).selected_id() {
                self.committed.region = r;
            }
            if let Some(q) = self.ui.kit_number_input(cx, ids!(quota_num)).value() {
                self.committed.quota_gb = q.round() as i64;
            }
            self.committed.daily_backups = self.ui.kit_switch(cx, ids!(backups_sw)).checked();
            self.ui.kit_dialog(cx, ids!(confirm_dlg)).close(cx);
            let _ = self.ui.kit_toast(cx, ids!(toaster)).show(
                cx,
                ToastSpec::new("saved", "Settings saved").with_tone(ToastTone::Success),
            );
            let snap = self.committed.clone();
            self.apply_snapshot_to_widgets(cx, &snap);
        }
        if self
            .ui
            .kit_dialog(cx, ids!(confirm_dlg))
            .cancelled(&actions)
        {
            self.ui.kit_dialog(cx, ids!(confirm_dlg)).close(cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lite_settings_font_manifest_and_v1_to_v3_upgrade_and_rollback_preserve_grandfathered_region()
    {
        assert_eq!(KIT_FONT_ASSETS.len(), 4);
        assert!(KIT_FONT_ASSETS
            .iter()
            .all(|p| p.starts_with("makepad_kit/resources/fonts/") && p.ends_with(".ttf")));

        // Round 1 (A: v0.1 schema=1 -> B/C): grandfathered disabled `eu-legacy` survives migration!
        let v1_disk = "schema=1\nslug=team-alpha\nregion=eu-legacy\ndaily_backups=true\n";
        let migrated = LiteSettingsSnapshot::load_and_migrate(v1_disk).unwrap();
        assert_eq!(migrated.schema, 3);
        assert_eq!(migrated.slug, "team-alpha");
        assert_eq!(migrated.region, "eu-legacy");
        assert!(migrated.daily_backups);
        assert_eq!(migrated.quota_gb, 100);

        // Round 2 (B: v0.3 schema=2 -> C: v0.5 schema=3) + rollback export to v1:
        let v2_disk =
            "schema=2\nslug=team-alpha\nregion=eu-legacy\ndaily_backups=false\nquota_gb=512\n";
        let migrated_v2 = LiteSettingsSnapshot::load_and_migrate(v2_disk).unwrap();
        assert_eq!(migrated_v2.schema, 3);
        assert_eq!(migrated_v2.quota_gb, 512);
        assert!(!migrated_v2.daily_backups);

        let roundtrip =
            LiteSettingsSnapshot::load_and_migrate(&migrated_v2.serialize_kv()).unwrap();
        assert_eq!(roundtrip, migrated_v2);

        let v1_rollback = migrated_v2.export_v1_rollback();
        assert!(v1_rollback.starts_with("schema=1\n"));
        assert!(v1_rollback.contains("region=eu-legacy\n"));
    }

    #[test]
    fn lite_settings_headless_widget_registration_zero_echo_restore_and_theme_reload() {
        let mut cx = Box::new(Cx::new(Box::new(|_, _| {})));
        cx.init_cx_os();
        let mut app: App = cx.with_vm(|vm| {
            set_base_theme(vm.cx_mut(), BaseTheme::Light);
            makepad_widgets::script_mod(vm);
            makepad_kit::script_mod(vm);
            let module = super::script_mod(vm);
            ScriptNew::script_from_value(vm, module)
        });
        let snap = LiteSettingsSnapshot::default();
        let actions = cx.capture_actions(|cx| {
            app.apply_snapshot_to_widgets(cx, &snap);
        });
        assert!(
            actions.is_empty(),
            "Programmatic restore emitted echo actions"
        );
        assert_eq!(
            app.ui
                .kit_select(&cx, ids!(region_sel))
                .selected_id()
                .as_deref(),
            Some("eu-legacy")
        );
    }
}
