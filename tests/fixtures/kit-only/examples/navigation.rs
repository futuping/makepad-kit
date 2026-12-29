//! Separate consumer with no Gallery or navigation plumbing. Press D to
//! enable or disable Continue, including while it has the keyboard focus.
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kit keyboard fixture"
                window.inner_size: vec2(480, 480)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down align: Center spacing: 16
                    first := KitButtonSecondary{text: "First" enabled: false}
                    original := Button{text: "Makepad"}
                    View{
                        width: Fill height: Fit flow: Down align: Center spacing: 16
                        unavailable := KitButtonOutline{text: "Unavailable" enabled: false}
                        waiting := KitButtonGhost{text: "Waiting" enabled: false}
                        next := KitButton{text: "Continue"}
                    }
                    back := KitButtonLink{text: "Back"}
                    last := KitButtonDestructive{text: "Last" enabled: false}
                    Label{text: "D toggles Continue"}
                    output := Label{text: "Ready"}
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
        for id in [
            ids!(first),
            ids!(original),
            ids!(unavailable),
            ids!(waiting),
            ids!(next),
            ids!(back),
            ids!(last),
        ] {
            let button = self.ui.button(cx, id);
            if button.clicked(actions) {
                self.ui
                    .label(cx, ids!(output))
                    .set_text(cx, &format!("Pressed {}", button.text()));
            }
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
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::KeyD && !key.is_repeat {
                let next = self.ui.button(cx, ids!(next));
                let disabled = next.borrow().is_some_and(|b| !b.enabled());
                next.set_enabled(cx, disabled);
            }
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
