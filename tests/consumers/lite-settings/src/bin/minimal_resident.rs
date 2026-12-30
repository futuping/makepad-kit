//! Resident-only (`--no-default-features`) minimal external binary for `lite-settings`.

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Lite Settings — Resident Minimal"
                window.inner_size: vec2(520, 340)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 20
                    flow: Down
                    spacing: 12
                    KitLabelTitle{ text: "Resident Minimal Consumer" }
                    KitDivider{}
                    slug := KitField{
                        label: "Workspace slug"
                        required: true
                    }
                    backups := KitSwitch{
                        width: Fill
                        label_before: true
                        checked: true
                        text: "Automatic daily backups"
                    }
                    save_btn := KitButton{ text: "Save settings" }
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
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}
