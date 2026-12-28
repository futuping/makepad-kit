//! Makepad Kit. Register upstream widgets, then this crate, then your app.
//! All Button and IconButton recipes keep the upstream ButtonRef and ButtonAction contract.
pub use makepad_widgets;
use makepad_widgets::ScriptVmCx;

pub mod components;
mod navigation;
pub mod theme;

pub mod prelude {
    pub use crate::components::{
        button::{ButtonMetrics, ButtonSize, ButtonVariant},
        check_box::{
            CheckBoxMetrics, CheckBoxState, KitCheckBox, KitCheckBoxRef, KitCheckBoxWidgetExt,
            KitCheckBoxWidgetRefExt,
        },
        divider::DividerOrientation,
        field::{FieldMetrics, KitField, KitFieldRef, KitFieldWidgetExt, KitFieldWidgetRefExt},
        icon::{IconSize, KitIcon, KitIconRef, KitIconWidgetExt, KitIconWidgetRefExt},
        icon_button::{IconButtonMetrics, IconButtonSize, IconButtonVariant},
        label::{LabelMetrics, LabelVariant},
        switch::{
            KitSwitch, KitSwitchRef, KitSwitchWidgetExt, KitSwitchWidgetRefExt, SwitchMetrics,
            SwitchSize,
        },
        text_input::{
            KitTextInput, KitTextInputRef, KitTextInputWidgetExt, KitTextInputWidgetRefExt,
            TextInputMetrics, TextInputSize,
        },
    };
    pub use crate::makepad_widgets::*;
}

pub fn script_mod(vm: &mut makepad_widgets::ScriptVm) {
    theme::install(vm);
    navigation::install(vm.cx_mut());
    components::label::script_mod(vm);
    components::icon::script_mod(vm);
    components::divider::script_mod(vm);
    components::button::script_mod(vm);
    components::icon_button::script_mod(vm);
    components::text_input::script_mod(vm);
    components::field::script_mod(vm);
    components::check_box::script_mod(vm);
    components::switch::script_mod(vm);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use makepad_widgets::makepad_draw::text::selection::{Cursor, Selection};

    fn register_kit(vm: &mut ScriptVm) {
        set_base_theme(vm.cx_mut(), BaseTheme::Light);
        makepad_widgets::script_mod(vm);
        super::script_mod(vm);
    }

    fn draw_headless(cx: &mut Cx, root: &mut WidgetRef, dpi_factor: f64) {
        let pass = DrawPass::new(cx);
        cx.passes[pass.draw_pass_id()].dpi_factor = Some(dpi_factor);
        let mut list = DrawList2d::new(cx);
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.begin_pass(&pass, Some(dpi_factor));
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(dvec2(640.0, 480.0), Layout::flow_down());
        let walk = root.walk(cx2d.cx.cx);
        let _ = root.draw_walk(&mut cx2d, &mut Scope::empty(), walk);
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);
    }

    fn inspect_node<W: Widget + 'static>(cx: &Cx, widget: &WidgetRef) -> a11y_tree::Node {
        let borrowed = widget.borrow::<W>().expect("expected matching widget type");
        let mut node = a11y_tree::Node::default();
        borrowed.semantics(cx, &mut node);
        makepad_widgets::semantics::apply_overrides(&*borrowed, None, cx, &mut node);
        node
    }

    fn settle_focus(cx: &mut Cx, root: &WidgetRef) {
        let prev = cx.key_focus();
        cx.action(());
        cx.handle_actions();
        let focus = cx.key_focus();
        if focus != prev {
            root.handle_event(
                cx,
                &Event::KeyFocus(KeyFocusEvent { prev, focus }),
                &mut Scope::empty(),
            );
        }
    }

    #[test]
    fn label_baselines_align_across_scripts_and_ellipsis_keeps_full_name() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 600 height: 48 flow: Right align: Align{x: 0.0 y: 0.0} spacing: 12
                        en := KitLabel{text: "Typography & Qgp"}
                        zh := KitLabel{text: "中文排版基线一致"}
                        trunc := KitLabel{
                            width: 120
                            max_lines: 1
                            text_overflow: TextOverflow.Ellipsis
                            text: "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明"
                        }
                        empty := KitLabel{text: ""}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            for dpi in [1.0, 1.25, 2.0] {
                draw_headless(&mut cx, &mut root, dpi);
                let mut baselines = Vec::new();
                for id in [ids!(en), ids!(zh), ids!(trunc), ids!(empty)] {
                    let node = inspect_node::<Label>(&cx, &root.widget(&cx, id));
                    assert_eq!(node.role, a11y_tree::Role::StaticText);
                    let lines = &node.text.as_ref().expect("laid out text").lines;
                    assert_eq!(lines.len(), 1, "expected single row at {dpi}x");
                    baselines.push(lines[0].baseline);
                }
                let span = baselines.iter().copied().fold(f32::NEG_INFINITY, f32::max)
                    - baselines.iter().copied().fold(f32::INFINITY, f32::min);
                assert!(
                    span <= 0.01,
                    "baseline mismatch across EN/ZH/truncated/empty at {dpi}x: {baselines:?}"
                );

                let node = inspect_node::<Label>(&cx, &root.widget(&cx, ids!(trunc)));
                let full = "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明";
                assert_eq!(node.name, full);
                let text = node.text.expect("text metadata");
                assert_eq!(text.content, full);
                assert!(
                    text.lines[0].rect.w <= 120.5,
                    "truncated row overflowed 120px box: {}",
                    text.lines[0].rect.w
                );
            }
        });
    }

    #[test]
    fn decorative_icons_hide_named_icons_expose_image_and_missing_keeps_slot() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 300 height: 48 flow: Right spacing: 12
                        dec := KitIcon{draw_icon.svg: mod.kit.icons.search}
                        named := KitIcon{a11y_name: "Sync complete" draw_icon.svg: mod.kit.icons.check}
                        script_named := KitIcon{a11y: {label: "Info notice"} draw_icon.svg: mod.kit.icons.info}
                        missing := KitIconLg{}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            let dec_node = inspect_node::<KitIcon>(&cx, &root.widget(&cx, ids!(dec)));
            assert!(dec_node.states.contains(a11y_tree::States::HIDDEN));
            assert!(!dec_node.states.contains(a11y_tree::States::FOCUSABLE));

            for (id, expected) in [
                (ids!(named), "Sync complete"),
                (ids!(script_named), "Info notice"),
            ] {
                let node = inspect_node::<KitIcon>(&cx, &root.widget(&cx, id));
                assert_eq!(node.role, a11y_tree::Role::Image);
                assert_eq!(node.name, expected);
                assert!(!node.states.contains(a11y_tree::States::HIDDEN));
                assert!(!node.states.contains(a11y_tree::States::FOCUSABLE));
            }

            let missing = root.kit_icon(&cx, ids!(missing));
            let rect = missing.area().rect(&cx);
            assert_eq!((rect.size.x, rect.size.y), (20.0, 20.0));
        });
    }

    #[test]
    fn dividers_and_icon_buttons_preserve_semantics_and_navigation_prototype() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 400 height: 120 flow: Down spacing: 8
                        hr := KitDivider{}
                        View{
                            width: Fill height: 36 flow: Right spacing: 8
                            upstream := Button{text: "Native"}
                            vr := KitDividerVertical{}
                            ib_def := KitIconButton{a11y_name: "Add" draw_icon.svg: mod.kit.icons.plus}
                            ib_sec := KitIconButtonSecondary{a11y_name: "Copy" draw_icon.svg: mod.kit.icons.copy}
                            ib_out := KitIconButtonOutline{a11y_name: "Settings" draw_icon.svg: mod.kit.icons.settings}
                            ib_gho := KitIconButtonGhost{a11y_name: "Close" draw_icon.svg: mod.kit.icons.close}
                            ib_des := KitIconButtonDestructive{a11y_name: "Delete" draw_icon.svg: mod.kit.icons.trash}
                            ib_xs := KitIconButtonXs{a11y_name: "Tiny" draw_icon.svg: mod.kit.icons.plus}
                            ib_off := KitIconButton{a11y_name: "Locked" enabled: false draw_icon.svg: mod.kit.icons.plus}
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            for id in [ids!(hr), ids!(vr)] {
                let div = root.widget(&cx, id);
                let node = inspect_node::<Divider>(&cx, &div);
                assert_eq!(node.role, a11y_tree::Role::Separator);
                let rect = div.area().rect(&cx);
                assert!(rect.size.x >= 1.0 && rect.size.y >= 1.0);
            }

            let upstream = root.widget(&cx, ids!(upstream));
            assert!(!navigation::is_kit(&cx, &upstream));

            for id in [
                ids!(ib_def),
                ids!(ib_sec),
                ids!(ib_out),
                ids!(ib_gho),
                ids!(ib_des),
                ids!(ib_xs),
                ids!(ib_off),
            ] {
                let btn = root.widget(&cx, id);
                assert!(
                    navigation::is_kit(&cx, &btn),
                    "IconButton variant must inherit KitButton navigation filter"
                );
            }

            let off_node = inspect_node::<Button>(&cx, &root.widget(&cx, ids!(ib_off)));
            assert_eq!(off_node.role, a11y_tree::Role::Button);
            assert_eq!(off_node.name, "Locked");
            assert!(off_node.states.contains(a11y_tree::States::DISABLED));
        });
    }

    #[test]
    fn text_input_ime_enter_does_not_submit_and_external_write_preserves_selection_and_undo() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 360 height: 80 flow: Down
                        inp := KitTextInput{empty_text: "Handle"}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 2.0);
            let input = root.kit_text_input(&cx, ids!(inp));
            input.focus(&mut cx);
            settle_focus(&mut cx, &root);
            draw_headless(&mut cx, &mut root, 2.0);

            // 1. Simulate Pinyin preedit ("nihao" uncommitted, replace_last = true).
            let preedit = Event::TextInput(TextInputEvent {
                input: "nihao".to_owned(),
                replace_last: true,
                was_paste: false,
                composition: None,
                full_state_sync: None,
                replace_range: None,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &preedit, &mut Scope::empty());
            });
            assert!(input.is_composing());
            assert_eq!(input.changed(&actions).as_deref(), Some("nihao"));

            // Pressing Enter while composing must finalize preedit and NOT emit Returned.
            let enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert!(!input.is_composing());
            assert_eq!(
                input.returned(&actions),
                None,
                "IME candidate Enter must not submit"
            );
            assert_eq!(input.text(), "nihao");

            // Advancing to a new frame and pressing Enter with no composition MUST submit.
            cx.redraw_id += 1;
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert_eq!(
                input.returned(&actions).map(|(t, _)| t).as_deref(),
                Some("nihao")
            );

            // 2. External write-back: preserve selection and full undo chain.
            input.set_text_reset(&mut cx, "");
            input.focus(&mut cx);
            settle_focus(&mut cx, &root);
            for (ch, t) in [("hello", 0.2), (" world", 0.3)] {
                let ev = Event::TextInput(TextInputEvent {
                    input: (*ch).to_owned(),
                    replace_last: false,
                    was_paste: true,
                    composition: None,
                    full_state_sync: None,
                    replace_range: None,
                });
                let _ = cx.capture_actions(|cx| {
                    let _ = t;
                    root.handle_event(cx, &ev, &mut Scope::empty());
                });
            }
            assert_eq!(input.text(), "hello world");

            // Select "hello" (0..5) and perform both an identical echo write-back
            // and a controlled suffix normalization ("hello world" -> "hello_world").
            let sel = Selection {
                anchor: Cursor {
                    index: 0,
                    prefer_next_row: false,
                },
                cursor: Cursor {
                    index: 5,
                    prefer_next_row: false,
                },
            };
            input.set_selection(&mut cx, sel);
            root.widget(&cx, ids!(inp)).set_text(&mut cx, "hello world");
            assert_eq!(
                (
                    input.selection().anchor.index,
                    input.selection().cursor.index
                ),
                (0, 5)
            );
            assert_eq!(input.selected_text(), "hello");

            let echo_actions = cx.capture_actions(|cx| {
                root.widget(cx, ids!(inp)).set_text(cx, "hello_world");
            });
            assert_eq!(
                input.changed(&echo_actions),
                None,
                "programmatic write-back must not echo Changed"
            );
            assert_eq!(input.text(), "hello_world");
            assert_eq!(
                (
                    input.selection().anchor.index,
                    input.selection().cursor.index
                ),
                (0, 5)
            );
            assert_eq!(input.selected_text(), "hello");

            // Undo step 1 reverts external normalization; step 2 reverts " world"; step 3 reverts "hello".
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "hello world");
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "hello");
            assert!(input.undo(&mut cx));
            assert_eq!(input.text(), "");
        });
    }

    #[test]
    fn field_associates_label_required_and_multiline_error_without_shrinking_input() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 220 height: Fit flow: Down spacing: 12
                        handle := KitField{
                            label: "Workspace handle"
                            placeholder: "acme-team"
                            description: "Shown in public URLs."
                            required: true
                            error: "用户名已被占用，请改用仅包含小写字母、数字和连字符的唯一名称，且不少于三个字符。"
                        }
                        locked := KitField{
                            label: "Organization ID"
                            text: "org_01J9"
                            enabled: false
                        }
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 1.25);

            let field = root.kit_field(&cx, ids!(handle));
            let input_ref = root.widget(&cx, ids!(handle.input));
            let label_uid = root.widget(&cx, ids!(handle.label_text)).widget_uid().0;
            let desc_uid = root
                .widget(&cx, ids!(handle.description_label))
                .widget_uid()
                .0;
            let err_uid = root.widget(&cx, ids!(handle.error_label)).widget_uid().0;

            let node = inspect_node::<KitTextInput>(&cx, &input_ref);
            assert_eq!(node.role, a11y_tree::Role::TextField);
            assert_eq!(node.name, "Workspace handle");
            assert_eq!(node.placeholder, "acme-team");
            assert!(node.states.contains(a11y_tree::States::REQUIRED));
            assert!(node.states.contains(a11y_tree::States::INVALID));
            assert_eq!(
                node.relations.labelled_by,
                vec![a11y_tree::NodeId::widget(label_uid)]
            );
            assert_eq!(
                node.relations.error_message,
                vec![a11y_tree::NodeId::widget(err_uid)]
            );
            assert!(node
                .relations
                .described_by
                .contains(&a11y_tree::NodeId::widget(desc_uid)));
            assert!(node
                .relations
                .described_by
                .contains(&a11y_tree::NodeId::widget(err_uid)));

            // Error label must wrap onto multiple lines inside 220px without shrinking the 32px input.
            let input_rect = field.input().area().rect(&cx);
            assert_eq!(input_rect.size.y, 32.0);
            assert!((input_rect.size.x - 220.0).abs() <= 0.5);

            let err_node = inspect_node::<Label>(&cx, &root.widget(&cx, ids!(handle.error_label)));
            assert_eq!(err_node.live, a11y_tree::Live::Polite);
            let err_lines = &err_node.text.expect("error layout").lines;
            assert!(
                err_lines.len() >= 2,
                "expected long CJK error to wrap in 220px field, got {} line(s)",
                err_lines.len()
            );

            // Clearing the error clears INVALID while preserving REQUIRED.
            field.set_error(&mut cx, "");
            draw_headless(&mut cx, &mut root, 1.25);
            let cleared_node = inspect_node::<KitTextInput>(&cx, &input_ref);
            assert!(!cleared_node.states.contains(a11y_tree::States::INVALID));
            assert!(cleared_node.states.contains(a11y_tree::States::REQUIRED));

            // Disabled field marks its input disabled and navigable-filter recognizable.
            let locked_input = root.widget(&cx, ids!(locked.input));
            assert!(navigation::is_kit(&cx, &locked_input));
            let locked_node = inspect_node::<KitTextInput>(&cx, &locked_input);
            assert!(locked_node.states.contains(a11y_tree::States::DISABLED));
            assert!(!locked_node.states.contains(a11y_tree::States::EDITABLE));
        });
    }

    #[test]
    fn check_box_and_switch_expose_toggle_semantics_space_activation_and_controlled_rollback() {
        makepad_widgets::test_cx::on_test_cx(|| {
            let mut cx = makepad_widgets::test_cx::checkout_test_cx(register_kit);
            let mut root = cx.with_vm(|vm| {
                let val = script_eval!(vm, {
                    use mod.prelude.widgets.*
                    use mod.widgets.*
                    use mod.kit.*
                    View{
                        width: 480 height: 220 flow: Down spacing: 12
                        cb_off := KitCheckBox{text: "Accept terms"}
                        cb_on := KitCheckBox{text: "Email alerts" checked: true}
                        cb_mix := KitCheckBox{text: "Select all permissions" indeterminate: true}
                        cb_ctrl := KitCheckBox{text: "Guarded policy" controlled: true}
                        cb_dis := KitCheckBox{text: "Archived policy" enabled: false checked: true}
                        sw_def := KitSwitch{text: "Airplane mode"}
                        sw_lead := KitSwitch{width: Fill text: "Automatic backups" checked: true label_before: true}
                        sw_sm := KitSwitchSm{a11y_name: "Compact toggle" checked: true}
                        sw_ctrl := KitSwitch{text: "Require 2FA" controlled: true}
                        sw_dis := KitSwitch{text: "Managed SSO" enabled: false}
                    }
                });
                WidgetRef::script_from_value(vm, val)
            });

            draw_headless(&mut cx, &mut root, 2.0);

            // 1. CheckBox tri-state semantics & navigation recognition
            for (id, expected_toggle) in [
                (ids!(cb_off), a11y_tree::Toggle::Off),
                (ids!(cb_on), a11y_tree::Toggle::On),
                (ids!(cb_mix), a11y_tree::Toggle::Mixed),
            ] {
                let w = root.widget(&cx, id);
                assert!(navigation::is_kit(&cx, &w));
                let node = inspect_node::<KitCheckBox>(&cx, &w);
                assert_eq!(node.role, a11y_tree::Role::CheckBox);
                assert_eq!(node.toggle, expected_toggle);
                assert!(node.actions.contains(a11y_tree::Actions::TOGGLE));
            }

            let dis_cb_node = inspect_node::<KitCheckBox>(&cx, &root.widget(&cx, ids!(cb_dis)));
            assert!(dis_cb_node.states.contains(a11y_tree::States::DISABLED));
            assert!(dis_cb_node.actions.is_empty());

            // Pressing Space on Mixed resolves to Checked (Change(true)), and app rollback
            // restores Mixed with zero echo actions.
            let cb_mix = root.kit_check_box(&cx, ids!(cb_mix));
            cb_mix.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let space = Event::KeyDown(KeyEvent {
                key_code: KeyCode::Space,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.1,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(cb_mix.changed(&actions), Some(true));
            assert_eq!(cb_mix.state(), CheckBoxState::Checked);

            let rollback_actions = cx.capture_actions(|cx| {
                cb_mix.set_state(cx, CheckBoxState::Mixed);
            });
            assert_eq!(cb_mix.changed(&rollback_actions), None);
            assert_eq!(
                inspect_node::<KitCheckBox>(&cx, &root.widget(&cx, ids!(cb_mix))).toggle,
                a11y_tree::Toggle::Mixed
            );

            // Strict controlled CheckBox emits Change(true) without mutating until accepted.
            let cb_ctrl = root.kit_check_box(&cx, ids!(cb_ctrl));
            cb_ctrl.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(cb_ctrl.changed(&actions), Some(true));
            assert!(!cb_ctrl.checked());

            // 2. Switch Role::Switch, dimensions, Space/Enter parity & controlled rejection
            let sw_def = root.kit_switch(&cx, ids!(sw_def));
            let sw_sm = root.kit_switch(&cx, ids!(sw_sm));
            let sw_ctrl = root.kit_switch(&cx, ids!(sw_ctrl));
            assert!(sw_sm.checked());

            let sw_def_node = inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_def)));
            assert_eq!(sw_def_node.role, a11y_tree::Role::Switch);
            assert_eq!(sw_def_node.name, "Airplane mode");
            assert_eq!(sw_def_node.toggle, a11y_tree::Toggle::Off);

            let sw_sm_w = root.widget(&cx, ids!(sw_sm));
            assert!(navigation::is_kit(&cx, &sw_sm_w));
            let sw_sm_rect = sw_sm_w.area().rect(&cx);
            assert_eq!((sw_sm_rect.size.x, sw_sm_rect.size.y), (24.0, 14.0));

            let sw_lead_w = root.widget(&cx, ids!(sw_lead));
            let sw_lead_rect = sw_lead_w.area().rect(&cx);
            assert!((sw_lead_rect.size.x - 480.0).abs() <= 0.5);
            let pill_rect = sw_lead_w
                .borrow::<KitSwitch>()
                .expect("KitSwitch")
                .track_rect(&cx);
            assert!(
                (pill_rect.pos.x + pill_rect.size.x - (sw_lead_rect.pos.x + sw_lead_rect.size.x))
                    .abs()
                    <= 0.5,
                "trailing switch pill overflowed container: pill={pill_rect:?}, row={sw_lead_rect:?}"
            );
            let sw_sm_node = inspect_node::<KitSwitch>(&cx, &sw_sm_w);
            assert_eq!(sw_sm_node.role, a11y_tree::Role::Switch);
            assert_eq!(sw_sm_node.name, "Compact toggle");
            assert_eq!(sw_sm_node.toggle, a11y_tree::Toggle::On);

            sw_def.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let enter = Event::KeyDown(KeyEvent {
                key_code: KeyCode::ReturnKey,
                is_repeat: false,
                modifiers: KeyModifiers::default(),
                time: 0.2,
            });
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(sw_def.changed(&actions), Some(true));
            assert!(sw_def.checked());
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &enter, &mut Scope::empty());
            });
            assert_eq!(sw_def.changed(&actions), Some(false));
            assert!(!sw_def.checked());

            // Controlled Switch rejected by host stays Off across both Space and a11y TOGGLE.
            sw_ctrl.focus(&mut cx);
            settle_focus(&mut cx, &root);
            let actions = cx.capture_actions(|cx| {
                root.handle_event(cx, &space, &mut Scope::empty());
            });
            assert_eq!(sw_ctrl.changed(&actions), Some(true));
            assert!(!sw_ctrl.checked());
            assert_eq!(
                inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_ctrl))).toggle,
                a11y_tree::Toggle::Off
            );

            let dis_sw_node = inspect_node::<KitSwitch>(&cx, &root.widget(&cx, ids!(sw_dis)));
            assert!(dis_sw_node.states.contains(a11y_tree::States::DISABLED));
            assert!(dis_sw_node.actions.is_empty());
        });
    }
}
