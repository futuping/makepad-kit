//! Resident `shadcn/ui Base` documentation pages (`v0.6`):
//! - `K-065 AspectRatio` (`#aspect-ratio`, `aspect-ratio/default`)
//! - `K-066 ButtonGroup` (`#button-group`, `button-group/default`)
//! - `K-067 Card` (`#card`, `card/default`)
//! - `K-068 CodeBlock` (`#code-block`, `code-block/default`)
//! - `K-069 Direction` (`#direction`, `direction/default`)
//! - `K-070 Item` (`#item`, `item/default`)
//! - `K-071 Kbd` (`#kbd`, `kbd/default`)
//! - `K-072 ScrollArea` (`#scroll-area`, `scroll-area/default`)
//! - `K-073 Typography` (`#typography`, `typography/default`)

use makepad_kit::prelude::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.kit.*
    use mod.web.*
    use mod.web_ui.*
    let wp = mod.web_palette

    // 1. Aspect Ratio
    mod.web_pages.AspectRatioPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 12
                    shx_ar_box := KitAspectRatio{
                        width: Fill
                        ratio: 1.7777778
                        align: Align{ x: 0.5, y: 0.5 }
                        padding: 20.0
                        FlowView{
                            width: Fit height: Fit flow: Down align: Align{ x: 0.5, y: 0.5 } spacing: 4
                            shx_ar_title := KitLabelTitle{ text: "16 : 9 Widescreen Frame" }
                            KitLabelMuted{ text: "Exact proportional height derived from live width" }
                        }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        shx_ar_16_9 := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "16 : 9" }
                        shx_ar_4_3 := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "4 : 3" }
                        shx_ar_1_1 := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "1 : 1" }
                    }
                    shx_ar_status := KitLabelCaption{
                        text: "aspect-ratio/default · Ratio: 16:9 (1.78)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitAspectRatio{\n    width: Fill\n    ratio: 16.0 / 9.0\n}"
                }
            }
        }

        H2{ text: "Proportional Geometry" }
        BodyCopy{
            text: "`KitAspectRatio` measures available container width and locks height to `width / ratio`, preserving crisp `DrawKitEuclideanBox` corners across responsive column resizes."
        }
    }

    // 2. Button Group
    mod.web_pages.ButtonGroupPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 480 height: Fit flow: Down spacing: 14
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 12
                        KitButtonGroup{
                            shx_bg_archive := KitButtonGhost{ height: 32 text: "Archive" }
                            SolidView{ width: 1 height: 20 draw_bg.color: wp.border }
                            shx_bg_report := KitButtonGhost{ height: 32 text: "Report" }
                            SolidView{ width: 1 height: 20 draw_bg.color: wp.border }
                            shx_bg_snooze := KitButtonGhost{ height: 32 text: "Snooze" }
                        }
                        KitButtonGroup{
                            shx_bg_prev := KitButtonGhost{ height: 32 text: "← Prev" }
                            SolidView{ width: 1 height: 20 draw_bg.color: wp.border }
                            shx_bg_next := KitButtonGhost{ height: 32 text: "Next →" }
                        }
                    }
                    shx_bg_status := KitLabelCaption{
                        text: "button-group/default · Shared 1px Euclidean perimeter · Last: Ready"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitButtonGroup{\n    KitButtonGhost{ text: \"Archive\" }\n    KitDividerVertical{ height: 20.0 }\n    KitButtonGhost{ text: \"Snooze\" }\n}"
                }
            }
        }

        H2{ text: "Horizontal & Vertical Clusters" }
        BodyCopy{
            text: "`KitButtonGroup` and `KitButtonGroupVertical` unify adjacent action buttons inside a single `9px` Euclidean border frame without double-thick interior seams."
        }
    }

    // 3. Card
    mod.web_pages.CardPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 400 height: Fit flow: Down spacing: 10
                    KitCard{
                        KitCardHeader{
                            KitCardTitle{ text: "Deploy WebGL2 Bundle" }
                            KitCardDescription{
                                text: "Single-threaded Wasm artifact ready for static CDN or GitHub Pages."
                            }
                        }
                        KitCardContent{
                            KitField{
                                label: "Project domain"
                                input +: { text: "futuping.github.io/makepad-kit" }
                            }
                        }
                        KitCardFooter{
                            align: Align{ x: 1.0, y: 0.5 }
                            shx_card_cancel := KitButtonOutline{ text: "Cancel" }
                            shx_card_deploy := KitButton{ text: "Deploy" }
                        }
                    }
                    shx_card_status := KitLabelCaption{
                        text: "card/default · 14px Euclidean corners · Clicks: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8\n 9\n10" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitCard{\n    KitCardHeader{\n        KitCardTitle{ text: \"Deploy WebGL2 Bundle\" }\n        KitCardDescription{ text: \"Ready for GitHub Pages.\" }\n    }\n    KitCardContent{ ... }\n    KitCardFooter{ KitButton{ text: \"Deploy\" } }\n}"
                }
            }
        }

        H2{ text: "Symmetric Euclidean Corner Curvature" }
        BodyCopy{
            text: "`KitCard` and `KitCardSm` use `DrawKitEuclideanBox` (`14px` / `12px` true circular-arc SDF snapped to device pixels) with composable `KitCardHeader`, `KitCardContent`, and `KitCardFooter` slots."
        }
    }

    // 4. Code Block
    mod.web_pages.CodeBlockPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 520 height: Fit flow: Down spacing: 12
                    shx_cb_hero := KitCodeBlock{
                        title: "src/main.rs"
                        language: "rust"
                        code: "pub use makepad_kit::makepad_widgets;\nuse makepad_kit::prelude::*;\n\nkit_app_main!(App);\n// Drag-select text, double-click words, or click [Copy]!"
                    }
                    shx_cb_status := KitLabelCaption{
                        text: "code-block/default · Drag-select, Cmd/Ctrl+C, or click top-right [Copy] (line gutter excluded)"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitCodeBlock{\n    title: \"src/main.rs\"\n    language: \"rust\"\n    code: \"kit_app_main!(App);\"\n}"
                }
            }
        }

        H2{ text: "Subpixel Selection & Pure-Source Clipboard Copy" }
        BodyCopy{
            text: "`KitCodeBlock` and `KitCodeContainer` keep `CodeNums` (`selectable: false`) strictly outside clipboard ranges while supporting mouse-drag character selection, double-click word selection, triple-click line selection, `Cmd/Ctrl+A`, `Cmd/Ctrl+C`, and a 1-click `[Copy] -> [✓]` copy button."
        }
    }

    // 5. Direction
    mod.web_pages.DirectionPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 12
                    shx_dir_row := KitDirection{
                        width: Fill
                        padding: 12.0
                        rtl: false
                        KitButton{ height: 32 text: "1 · Primary" }
                        KitButtonSecondary{ height: 32 text: "2 · Secondary" }
                        KitButtonOutline{ height: 32 text: "3 · Trailing" }
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 10
                        shx_dir_sw := KitSwitchSm{ text: "Right-to-Left (RTL)", checked: false }
                    }
                    shx_dir_status := KitLabelCaption{
                        text: "direction/default · Active direction: LTR"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitDirection{\n    rtl: true\n    KitButton{ text: \"Primary\" }\n    KitButtonOutline{ text: \"Trailing\" }\n}"
                }
            }
        }

        H2{ text: "Bidirectional Horizontal Mirroring" }
        BodyCopy{
            text: "`KitDirection` mirrors horizontal child order and horizontal alignment (`1.0 - align.x`) when `rtl: true`, preserving live child state across theme reloads."
        }
    }

    // 6. Item
    mod.web_pages.ItemPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 460 height: Fit flow: Down spacing: 8
                    shx_item_a := KitItemOutline{
                        title: "Two-factor hardware key"
                        description: "FIDO2 / WebAuthn passkey enrolled for production deploys."
                        meta: "Active"
                        action_text: "Configure"
                    }
                    shx_item_b := KitItemMuted{
                        title: "Audit log retention"
                        description: "Immutable 90-day regional event sink."
                        meta: "90 days"
                        action_text: "Manage"
                    }
                    shx_item_status := KitLabelCaption{
                        text: "item/default · Outline & Muted structured rows · Clicks: 0"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitItemOutline{\n    title: \"Two-factor hardware key\"\n    description: \"FIDO2 / WebAuthn passkey enrolled.\"\n    action_text: \"Configure\"\n}"
                }
            }
        }

        H2{ text: "Structured Media, Content & Action Slots" }
        BodyCopy{
            text: "`KitItem`, `KitItemOutline`, `KitItemMuted`, and `KitItemSm` align leading icons, title/description stacks, trailing metadata, and action triggers with consistent `shadcn/ui Base` spacing."
        }
    }

    // 7. Kbd
    mod.web_pages.KbdPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 440 height: Fit flow: Down spacing: 14
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 14
                        KitKbdGroup{
                            KitKbd{ text: "⌘" }
                            KitKbd{ text: "K" }
                        }
                        KitKbdGroup{
                            KitKbd{ text: "⇧" }
                            KitKbd{ text: "⌘" }
                            KitKbd{ text: "P" }
                        }
                        KitKbdGroup{
                            KitKbd{ text: "Ctrl" }
                            KitKbd{ text: "F" }
                        }
                        KitKbd{ text: "Esc" }
                    }
                    KitLabelCaption{
                        text: "kbd/default · Monospace keycaps with 1px border & subtle keycap surface"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitKbdGroup{\n    KitKbd{ text: \"⌘\" }\n    KitKbd{ text: \"K\" }\n}"
                }
            }
        }

        H2{ text: "Keyboard Shortcut Keycaps" }
        BodyCopy{
            text: "`KitKbd` and `KitKbdGroup` render crisp monospace shortcut hints inside menus, command palettes, tooltips, and documentation prose."
        }
    }

    // 8. Scroll Area
    mod.web_pages.ScrollAreaPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                FlowView{
                    width: 340 height: Fit flow: Down spacing: 10
                    KitScrollArea{
                        width: Fill
                        height: 176.0
                        KitLabel{ text: "Release Tags" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.6.0-shadcn · Full 90-component Base parity" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.5.2-hig · 120fps Apple HIG scroll & Vimium C" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.5.1-ime · Inline CJK pinyin preedit underline" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.5.0 · Adaptive Drawer, Pickers & FileDrop" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.4.0 · Rebased CanvasViewport & NodeGraph" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.3.0 · 10k DataGrid, VirtualList & DockLayout" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.2.0 · Form validation, ComboBox & Toast" }
                        KitDivider{}
                        KitLabelMuted{ text: "v0.1.0 · Frozen 99.7% M0 Button baseline" }
                    }
                    KitLabelCaption{
                        text: "scroll-area/default · Pill overlay scrollbar inside 12px Euclidean frame"
                    }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitScrollArea{\n    width: 320.0\n    height: 180.0\n    // Children scroll smoothly with custom pill scrollbar\n}"
                }
            }
        }

        H2{ text: "Vertical, Horizontal & Bidirectional Scroll Containers" }
        BodyCopy{
            text: "`KitScrollArea`, `KitScrollAreaHorizontal`, and `KitScrollAreaBoth` pair Makepad's GPU-clipped `ScrollBars` with thin `6px` rounded pill thumbs and `0.998` momentum deceleration."
        }
    }

    // 9. Typography
    mod.web_pages.TypographyPage = FlowView{
        width: Fill height: Fit flow: Down spacing: 22

        ShowcaseFigure{
            PreviewStage{
                KitTypography{
                    width: 500
                    KitTypoH1{ text: "Taxing Laughter: The Joke Tax Chronicles" }
                    KitTypoLead{
                        text: "Clean typographic hierarchy pairing Geist Sans, KitText CJK, and LiberationMono."
                    }
                    KitTypoH3{ text: "The King's Plan" }
                    KitTypoP{
                        text: "Once upon a time, in a far-off kingdom, every component shared identical device-pixel-snapped metrics across macOS Metal and Chromium WebGL2."
                    }
                    KitTypoBlockquote{
                        text: "\"After all,\" he said, \"everyone enjoys crisp 99.7% pixel parity and sub-3ms selection.\""
                    }
                    FlowView{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        KitTypoSmall{ text: "Inline token:" }
                        KitTypoInlineCode{ text: "mod.kit.palette.foreground" }
                    }
                    KitTypoMuted{ text: "typography/default · H1–H4, Lead, P, Blockquote, InlineCode & Muted" }
                }
            }
            CodeTray{
                CodeNums{ text: " 1\n 2\n 3\n 4\n 5\n 6\n 7\n 8" }
                CodeBody{
                    text: "use mod.kit.*\n\nKitTypography{\n    KitTypoH1{ text: \"Heading 1\" }\n    KitTypoLead{ text: \"Lead summary paragraph.\" }\n    KitTypoBlockquote{ text: \"Quoted callout.\" }\n    KitTypoInlineCode{ text: \"kit_app_main!(App);\" }\n}"
                }
            }
        }

        H2{ text: "Semantic Prose Scale" }
        BodyCopy{
            text: "`KitTypoH1`..`KitTypoH4`, `KitTypoLead`, `KitTypoP`, `KitTypoLarge`, `KitTypoSmall`, `KitTypoMuted`, `KitTypoBlockquote`, and `KitTypoInlineCode` give long-form documents consistent vertical rhythm in Light and Dark themes."
        }
    }
}

#[derive(Default)]
pub(crate) struct ShadcnResidentState {
    card_clicks: usize,
    item_clicks: usize,
}

impl ShadcnResidentState {
    pub(crate) fn handle_actions(
        &mut self,
        cx: &mut Cx,
        ui: &WidgetRef,
        actions: &Actions,
    ) -> Option<String> {
        if ui.button(cx, ids!(shx_ar_16_9)).clicked(actions) {
            ui.kit_aspect_ratio(cx, ids!(shx_ar_box))
                .set_ratio(cx, 16.0 / 9.0);
            ui.label(cx, ids!(shx_ar_title))
                .set_text(cx, "16 : 9 Widescreen Frame");
            ui.label(cx, ids!(shx_ar_status))
                .set_text(cx, "aspect-ratio/default · Ratio: 16:9 (1.78)");
            return Some("AspectRatio 16:9".to_owned());
        }
        if ui.button(cx, ids!(shx_ar_4_3)).clicked(actions) {
            ui.kit_aspect_ratio(cx, ids!(shx_ar_box))
                .set_ratio(cx, 4.0 / 3.0);
            ui.label(cx, ids!(shx_ar_title))
                .set_text(cx, "4 : 3 Classic Frame");
            ui.label(cx, ids!(shx_ar_status))
                .set_text(cx, "aspect-ratio/default · Ratio: 4:3 (1.33)");
            return Some("AspectRatio 4:3".to_owned());
        }
        if ui.button(cx, ids!(shx_ar_1_1)).clicked(actions) {
            ui.kit_aspect_ratio(cx, ids!(shx_ar_box)).set_ratio(cx, 1.0);
            ui.label(cx, ids!(shx_ar_title))
                .set_text(cx, "1 : 1 Square Frame");
            ui.label(cx, ids!(shx_ar_status))
                .set_text(cx, "aspect-ratio/default · Ratio: 1:1 (1.00)");
            return Some("AspectRatio 1:1".to_owned());
        }

        for (btn_id, name) in [
            (ids!(shx_bg_archive), "Archive"),
            (ids!(shx_bg_report), "Report"),
            (ids!(shx_bg_snooze), "Snooze"),
            (ids!(shx_bg_prev), "Prev"),
            (ids!(shx_bg_next), "Next"),
        ] {
            if ui.button(cx, btn_id).clicked(actions) {
                ui.label(cx, ids!(shx_bg_status)).set_text(
                    cx,
                    &format!(
                        "button-group/default · Shared 1px Euclidean perimeter · Last: {name}"
                    ),
                );
                return Some(format!("ButtonGroup: {name}"));
            }
        }

        if ui.button(cx, ids!(shx_card_deploy)).clicked(actions)
            || ui.button(cx, ids!(shx_card_cancel)).clicked(actions)
        {
            self.card_clicks += 1;
            ui.label(cx, ids!(shx_card_status)).set_text(
                cx,
                &format!(
                    "card/default · 14px Euclidean corners · Clicks: {}",
                    self.card_clicks
                ),
            );
            return Some(format!("Card action #{}", self.card_clicks));
        }

        if let Some(copied) = ui.kit_code_block(cx, ids!(shx_cb_hero)).copied(actions) {
            let lines = copied.lines().count();
            ui.label(cx, ids!(shx_cb_status)).set_text(
                cx,
                &format!(
                    "code-block/default · Copied {lines} lines ({} bytes, 0 line-gutter prefixes)",
                    copied.len()
                ),
            );
            return Some("Copied KitCodeBlock".to_owned());
        }

        if let Some(rtl) = ui.kit_switch(cx, ids!(shx_dir_sw)).changed(actions) {
            ui.kit_direction(cx, ids!(shx_dir_row)).set_rtl(cx, rtl);
            let dir = if rtl { "RTL" } else { "LTR" };
            ui.label(cx, ids!(shx_dir_status))
                .set_text(cx, &format!("direction/default · Active direction: {dir}"));
            return Some(format!("Direction: {dir}"));
        }

        if ui.kit_item(cx, ids!(shx_item_a)).clicked(actions)
            || ui.kit_item(cx, ids!(shx_item_b)).clicked(actions)
        {
            self.item_clicks += 1;
            ui.label(cx, ids!(shx_item_status)).set_text(
                cx,
                &format!(
                    "item/default · Outline & Muted structured rows · Clicks: {}",
                    self.item_clicks
                ),
            );
            return Some(format!("Item action #{}", self.item_clicks));
        }

        None
    }
}
