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
        divider::DividerOrientation,
        icon::{IconSize, KitIcon, KitIconRef, KitIconWidgetExt, KitIconWidgetRefExt},
        icon_button::{IconButtonMetrics, IconButtonSize, IconButtonVariant},
        label::{LabelMetrics, LabelVariant},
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;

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
        cx2d.begin_root_turtle(dvec2(640.0, 320.0), Layout::flow_down());
        let _ = root.draw_walk(&mut cx2d, &mut Scope::empty(), Walk::fill());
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
}
