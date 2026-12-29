//! Verify the public imports, script registration order, font resources and
//! coexistence of unmodified Makepad widgets with a Kit button.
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
                window.title: "Kit consumer"
                window.inner_size: vec2(480, 260)
                body +: {
                    flow: Down align: Center spacing: 16
                    original := Button{text: "Makepad"}
                    kit := KitButton{text: "Kit"}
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
    #[rust]
    count: u64,
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        for (button, name) in [(ids!(kit), "Kit"), (ids!(original), "Makepad")] {
            if self.ui.button(cx, button).clicked(actions) {
                self.count += 1;
                self.ui
                    .label(cx, ids!(output))
                    .set_text(cx, &format!("{name} {}", self.count));
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        makepad_widgets::script_mod(vm);
        makepad_kit::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
    }
}
