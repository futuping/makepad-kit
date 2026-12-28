pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
mod story;
use story::STORIES;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    let p = mod.kit.palette
    let Copy = Label{
        padding: 0
        draw_text +: {color: p.muted text_style: mod.kit.regular{font_size: 10.5}}
    }
    let Heading = Copy{draw_text +: {color: p.foreground text_style: mod.kit.semibold{font_size: 12.0}}}
    let Hairline = SolidView{width: Fill height: 1 draw_bg.color: p.border}
    let Box = RoundedView{
        width: Fill height: Fit
        flow: Down
        draw_bg +: {color: p.surface border_color: p.border border_size: 1.0 border_radius: 12.0}
    }
    let ExampleRow = View{
        width: Fill height: 96
        flow: Right align: Center spacing: 12
    }
    let TitleBar = View{
        width: Fill height: 42 flow: Right
        align: Align{y: 0.5}
    }
    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit"
                window.inner_size: vec2(1060, 800)
                pass.clear_color: p.surface
                body +: {
                    flow: Down
                    View{
                        width: Fill height: 64
                        flow: Right align: Align{y: 0.5} padding: Inset{left: 32 right: 32} spacing: 14
                        View{
                            width: 24 height: 24 show_bg: true
                            draw_bg +: {
                                color: uniform(p.foreground)
                                pixel: fn() {
                                    let s = Sdf2d.viewport(self.pos*self.rect_size)
                                    s.move_to(2.,20.) s.line_to(13.,4.)
                                    s.move_to(11.,20.) s.line_to(22.,4.)
                                    s.stroke(self.color, 2.8)
                                    return s.result
                                }
                            }
                        }
                        Heading{text: "Makepad Kit" draw_text.text_style.font_size: 13.5}
                        Copy{text: "/"}
                        Copy{text: "Gallery"}
                        View{width: Fill height: 1}
                        theme_toggle := KitButtonOutline{text: "Dark"}
                    }
                    Hairline{}
                    ScrollXYView{
                        width: Fill height: Fill flow: Down align: Align{x: 0.5}
                        padding: Inset{top: 38 left: 20 right: 20 bottom: 32}
                        View{
                            width: 786 height: Fit flow: Down
                            Heading{text: "Button" draw_text.text_style.font_size: 25.5}
                            View{height: 8 width: Fill}
                            Copy{text: "Choose a variant or size to inspect its Makepad script and test activation." draw_text.text_style.font_size: 12.0}
                            View{height: 22 width: Fill}
                            TitleBar{
                                Heading{text: "Variants"}
                                View{width: Fill height: 1}
                                Copy{text: "6 styles"}
                            }
                            Box{
                                ExampleRow{
                                    default_btn := KitButton{text: "Default"}
                                    secondary_btn := KitButtonSecondary{text: "Secondary"}
                                    outline_btn := KitButtonOutline{text: "Outline"}
                                    ghost_btn := KitButtonGhost{text: "Ghost"}
                                    destructive_btn := KitButtonDestructive{text: "Destructive"}
                                    link_btn := KitButtonLink{text: "Link"}
                                }
                            }
                            View{height: 14 width: Fill}
                            View{
                                width: Fill height: Fit flow: Right spacing: 16
                                View{
                                    width: Fill height: Fit flow: Down
                                    TitleBar{ Heading{text: "Sizes"} }
                                    Box{
                                        ExampleRow{
                                            xs_btn := KitButtonXs{text: "Extra Small"}
                                            sm_btn := KitButtonSm{text: "Small"}
                                            md_btn := KitButton{text: "Medium"}
                                            lg_btn := KitButtonLg{text: "Large"}
                                        }
                                    }
                                }
                                View{
                                    width: 239 height: Fit flow: Down
                                    TitleBar{Heading{text: "Disabled"}}
                                    Box{
                                        ExampleRow{ disabled_btn := KitButton{text: "Disabled" enabled: false} }
                                    }
                                }
                            }
                            View{height: 18 width: Fill}
                            TitleBar{
                                Heading{text: "Inspector"}
                                View{width: Fill height: 1}
                                story_id := Copy{text: "button/default"}
                            }
                            Box{
                                View{
                                    width: Fill height: 68 flow: Right padding: Inset{left: 22 right: 18}
                                    align: Align{y: 0.5}
                                    snippet := Copy{
                                        text: "KitButton{}"
                                        draw_text +: {color: p.foreground text_style: theme.font_code{font_size: 10.5}}
                                    }
                                    View{width: Fill height: 1}
                                    copy_code := KitButtonOutline{text: "Copy code"}
                                }
                                Hairline{}
                                View{
                                    width: Fill height: 54 flow: Right padding: Inset{left: 22 right: 18}
                                    spacing: 16 align: Align{y: 0.5}
                                    Copy{text: "Last click"}
                                    activity := Copy{text: "No events" draw_text.color: p.foreground}
                                    View{width: Fill height: 1}
                                    reset := KitButtonGhost{text: "Reset"}
                                }
                            }
                            View{height: 22 width: Fill}
                            Copy{text: "Use Tab to move focus. Press Space or Enter to activate a button."}
                        }
                    }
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
    current: usize,
    #[rust]
    clicks: usize,
}
impl App {
    fn update(&self, cx: &mut Cx) {
        let sample = &STORIES[self.current];
        self.ui.label(cx, ids!(story_id)).set_text(cx, sample.id);
        self.ui
            .label(cx, ids!(snippet))
            .set_text(cx, &sample.snippet());
        let label = if self.clicks == 0 {
            "No events".to_owned()
        } else {
            format!("{} · {}", sample.label, self.clicks)
        };
        self.ui.label(cx, ids!(activity)).set_text(cx, &label);
        self.ui
            .button(cx, ids!(copy_code))
            .set_text(cx, "Copy code");
        let next = if base_theme(cx) == BaseTheme::Light {
            "Dark"
        } else {
            "Light"
        };
        self.ui.button(cx, ids!(theme_toggle)).set_text(cx, next);
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.update(cx);
    }
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(theme_toggle)).clicked(actions) {
            let next = if base_theme(cx) == BaseTheme::Light {
                BaseTheme::Dark
            } else {
                BaseTheme::Light
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
        } else if self.ui.button(cx, ids!(copy_code)).clicked(actions) {
            cx.copy_to_clipboard(&STORIES[self.current].snippet());
            self.ui.button(cx, ids!(copy_code)).set_text(cx, "Copied");
        } else if self.ui.button(cx, ids!(reset)).clicked(actions) {
            self.current = 0;
            self.clicks = 0;
            self.update(cx);
        } else {
            let buttons = [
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
            ];
            if let Some(index) = buttons
                .iter()
                .position(|id| self.ui.button(cx, *id).clicked(actions))
            {
                self.current = index;
                self.clicks += 1;
                self.update(cx);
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
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.match_event(cx, event);
        if matches!(event, Event::LiveEdit) {
            self.update(cx);
        }
    }
}
