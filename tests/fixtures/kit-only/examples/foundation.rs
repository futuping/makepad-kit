//! Standalone external consumer exercising Batch A (`KitLabel`, `KitIcon`,
//! `KitDivider`, `KitButton` and `KitIconButton`) with no Gallery dependency.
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
                window.title: "Kit v0.1 foundation fixture"
                window.inner_size: vec2(760, 560)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    flow: Down
                    padding: Inset{top: 24 left: 28 right: 28 bottom: 24}
                    spacing: 16

                    // Header toolbar with vertical divider, decorative icon and theme toggle
                    View{
                        width: Fill height: 36 flow: Right align: Align{y: 0.5} spacing: 12
                        decorative_icon := KitIcon{draw_icon.svg: mod.kit.icons.settings}
                        KitLabelTitle{text: "Workspace Settings"}
                        header_vr := KitDividerVertical{}
                        KitLabelCaption{text: "v0.1 Batch A"}
                        View{width: Fill height: 1}
                        toggle_theme := KitButtonOutline{text: "Toggle theme"}
                    }

                    top_hr := KitDivider{}

                    // Baseline consistency row: English, Chinese, mixed, empty
                    baseline_row := View{
                        width: Fill height: 28 flow: Right align: Align{x: 0.0 y: 0.0} spacing: 18
                        base_en := KitLabel{text: "Account & Qgp"}
                        base_zh := KitLabel{text: "账户与通知偏好"}
                        base_mix := KitLabel{text: "Kit v0.1 排版"}
                        base_empty := KitLabel{text: ""}
                    }

                    // Truncation row: CJK and English single-line ellipsis
                    View{
                        width: Fill height: Fit flow: Right spacing: 24
                        ellipsis_zh := KitLabel{
                            width: 220
                            max_lines: 1
                            text_overflow: TextOverflow.Ellipsis
                            text: "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明"
                        }
                        ellipsis_en := KitLabelMuted{
                            width: 240
                            max_lines: 1
                            text_overflow: TextOverflow.Ellipsis
                            text: "Long helper description truncated visually while preserving full accessible content"
                        }
                    }

                    labelled_hr := KitDivider{text: "ACTIONS · 操作"}

                    // Icons: sizes, named informative icon, decorative missing and named missing fallback
                    View{
                        width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 16
                        icon_xs := KitIconXs{draw_icon.svg: mod.kit.icons.search}
                        icon_sm := KitIconSm{draw_icon.svg: mod.kit.icons.search}
                        icon_md := KitIcon{draw_icon.svg: mod.kit.icons.search}
                        icon_lg := KitIconLg{draw_icon.svg: mod.kit.icons.search}
                        icon_muted := KitIconMuted{draw_icon.svg: mod.kit.icons.info}
                        icon_named := KitIcon{
                            a11y_name: "Sync verified"
                            draw_icon.svg: mod.kit.icons.check
                        }
                        icon_missing_hidden := KitIcon{}
                        icon_missing_named := KitIconLg{a11y_name: "Missing glyph"}
                    }

                    // IconButtons: variants, sizes, tooltip non-replacement, and disabled focus skip
                    View{
                        width: Fill height: 40 flow: Right align: Align{y: 0.5} spacing: 12
                        create_btn := KitIconButton{
                            a11y_name: "Create item"
                            draw_icon.svg: mod.kit.icons.plus
                        }
                        copy_btn := KitIconButtonSecondary{
                            a11y_name: "Copy item"
                            draw_icon.svg: mod.kit.icons.copy
                        }
                        settings_btn := KitIconButtonOutline{
                            a11y_name: "Open settings"
                            draw_icon.svg: mod.kit.icons.settings
                        }
                        close_btn := KitIconButtonGhost{
                            a11y_name: "Close panel"
                            draw_icon.svg: mod.kit.icons.close
                        }
                        delete_btn := KitIconButtonDestructive{
                            a11y_name: "Delete item"
                            draw_icon.svg: mod.kit.icons.trash
                        }
                        xs_icon_btn := KitIconButtonXs{
                            a11y_name: "Add tag"
                            draw_icon.svg: mod.kit.icons.plus
                        }
                        sm_icon_btn := KitIconButtonSm{
                            a11y_name: "Confirm edit"
                            draw_icon.svg: mod.kit.icons.check
                        }
                        lg_icon_btn := KitIconButtonLg{
                            a11y_name: "More info"
                            draw_icon.svg: mod.kit.icons.info
                        }
                        KitTooltip{
                            text: "Shortcut: Cmd+K"
                            tipped_search_btn := KitIconButtonOutline{
                                a11y_name: "Search workspace"
                                draw_icon.svg: mod.kit.icons.search
                            }
                        }
                        disabled_icon_btn := KitIconButton{
                            a11y_name: "Locked action"
                            enabled: false
                            draw_icon.svg: mod.kit.icons.plus
                        }
                    }

                    bottom_hr := KitDivider{}

                    // Vertical divider row with explicit height for 125% continuity check
                    View{
                        width: Fill height: 32 flow: Right align: Align{y: 0.5} spacing: 16
                        KitLabel{text: "Status"}
                        status_vr := KitDividerVertical{}
                        status := KitLabelMuted{text: "Ready"}
                    }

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
    activations: usize,
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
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
        for (id, name) in [
            (ids!(create_btn), "Create item"),
            (ids!(copy_btn), "Copy item"),
            (ids!(settings_btn), "Open settings"),
            (ids!(close_btn), "Close panel"),
            (ids!(delete_btn), "Delete item"),
            (ids!(xs_icon_btn), "Add tag"),
            (ids!(sm_icon_btn), "Confirm edit"),
            (ids!(lg_icon_btn), "More info"),
            (ids!(tipped_search_btn), "Search workspace"),
            (ids!(disabled_icon_btn), "Locked action"),
        ] {
            if self.ui.button(cx, id).clicked(actions) {
                self.activations += 1;
                self.ui
                    .label(cx, ids!(status))
                    .set_text(cx, &format!("{name} · {}", self.activations));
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
    }
}
