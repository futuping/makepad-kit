//! A second, left-aligned layout for checking names and sizes outside the
//! Gallery. These instances use Kit templates without Gallery widgets.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*
    let Row = View{width: Fill height: 64 flow: Right}
    let Slot = View{
        width: 176 height: Fill padding: Inset{left: 20} align: Align{y: 0.5}
    }
    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kit typography"
                window.inner_size: vec2(704, 320)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    Row{
                        Slot{save := KitButton{text: "Save changes"}}
                        Slot{KitButtonSecondary{text: "Next step"}}
                        Slot{KitButtonOutline{text: "Cancel"}}
                        Slot{KitButtonGhost{text: "Edit profile"}}
                    }
                    Row{
                        Slot{KitButtonDestructive{text: "Delete project"}}
                        Slot{KitButtonLink{text: "Read docs"}}
                        Slot{KitButton{text: "Working…" enabled: false}}
                        Slot{KitButtonXs{text: "Import"}}
                    }
                    Row{
                        Slot{KitButtonSm{text: "View all"}}
                        Slot{KitButton{text: "Download"}}
                        Slot{KitButtonLg{text: "Continue"}}
                    }
                    Row{Slot{toggle := KitButtonOutline{text: "Toggle theme"}}}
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

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle)).clicked(actions) {
            let theme = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, theme);
            cx.request_style_reload();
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
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
