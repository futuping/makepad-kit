//! Test-only keyboard traversal, activation and the frozen M0 samples.
//! T changes the theme. D disables or restores the focused Continue button.
mod cell;
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*

    let Slot = mod.specimens.Cell{}
    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Kit keyboard fixture"
                window.inner_size: vec2(1120, 800)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down align: Align{x: 0.5}
                    View{
                        width: Fill height: 240 flow: Down align: Center spacing: 6
                        first := KitButtonSecondary{text: "First" enabled: false}
                        original := Button{text: "Makepad"}
                        View{
                            width: Fill height: Fit flow: Down align: Center spacing: 6
                            unavailable := KitButtonOutline{text: "Unavailable" enabled: false}
                            waiting := KitButtonGhost{text: "Waiting" enabled: false}
                            next := KitButton{text: "Continue"}
                        }
                        back := KitButtonLink{text: "Back"}
                    }

                    // Preserve the original 1120x800 M0 capture geometry, including
                    // the fractional disabled cell. Keep samples free of window chrome.
                    View{
                        width: Fill height: 96 flow: Right align: Center
                        Slot{default_btn := KitButton{text: "Default"}}
                        Slot{secondary_btn := KitButtonSecondary{text: "Secondary"}}
                        Slot{outline_btn := KitButtonOutline{text: "Outline"}}
                        Slot{ghost_btn := KitButtonGhost{text: "Ghost"}}
                        Slot{destructive_btn := KitButtonDestructive{text: "Destructive"}}
                        Slot{link_btn := KitButtonLink{text: "Link"}}
                    }
                    View{width: Fill height: 56}
                    View{
                        width: 786 height: 96 flow: Right spacing: 16
                        View{
                            width: Fill height: Fill flow: Right align: Center spacing: 12
                            xs_btn := KitButtonXs{text: "Extra Small"}
                            sm_btn := KitButtonSm{text: "Small"}
                            md_btn := KitButton{text: "Medium"}
                            lg_btn := KitButtonLg{text: "Large"}
                        }
                        View{
                            width: 239 height: Fill flow: Right align: Center
                            Slot{disabled_btn := KitButton{text: "Disabled" enabled: false}}
                        }
                    }
                    last := KitButtonDestructive{text: "Last" enabled: false}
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
    count: usize,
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
            ids!(default_btn),
            ids!(secondary_btn),
            ids!(outline_btn),
            ids!(ghost_btn),
            ids!(destructive_btn),
            ids!(link_btn),
            ids!(xs_btn),
            ids!(sm_btn),
            ids!(md_btn),
            ids!(lg_btn),
            ids!(disabled_btn),
            ids!(last),
        ] {
            let button = self.ui.button(cx, id);
            if button.clicked(actions) {
                self.count += 1;
                self.ui
                    .label(cx, ids!(output))
                    .set_text(cx, &format!("{} #{}", button.text(), self.count));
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
        cell::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if let Event::KeyDown(key) = event {
            if key.key_code == KeyCode::KeyT && !key.is_repeat {
                let theme = if base_theme(cx) == BaseTheme::Light {
                    BaseTheme::Dark
                } else {
                    BaseTheme::Light
                };
                set_base_theme(cx, theme);
                cx.request_style_reload();
            }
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
