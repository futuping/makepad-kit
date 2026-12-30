//! Standalone external consumer for Candidate Batch `X2` (`--features candidates`):
//! - `K-058 CodeEditor` (`code-editor/default`, `code-editor/large-file-ime`)
//! - `K-059 RichTextEditor` (`rich-text-editor/default`, `rich-text-editor/paste-roundtrip`)

pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
use std::time::Instant;

kit_app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.kit.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "Makepad Kit — Candidate Experiments X2 (CodeEditor · RichTextEditor)"
                window.inner_size: vec2(1180, 760)
                pass.clear_color: mod.kit.palette.surface
                body +: {
                    padding: 16
                    flow: Down
                    spacing: 10
                    clip_x: false
                    clip_y: false

                    View{
                        width: Fill height: Fit flow: Right align: Align{ y: 0.5 } spacing: 8
                        clip_x: false clip_y: false
                        KitLabelTitle{ text: "Candidate Experiments X2 · K-058 CodeEditor (50k Lines) / K-059 RichTextEditor" }
                        View{ width: Fill height: 1 }
                        toggle_theme := KitButtonOutline{
                            height: 28 draw_bg.border_radius: 8.0 text: "Toggle theme"
                        }
                    }

                    View{
                        width: Fill height: Fit flow: Right{ wrap: true } spacing: 6
                        clip_x: false clip_y: false
                        code_ime_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Code CJK IME" }
                        code_indent_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Indent L10..12" }
                        code_long_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Jump 20k Line" }
                        code_grammar_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Grammar Fail Fallback" }
                        code_undo_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Code Undo" }
                        rich_ime_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Rich CJK IME" }
                        rich_bold_link_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Bold + Safe Link" }
                        rich_paste_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Cross-Para <script> Paste" }
                        rich_roundtrip_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Export/Import Roundtrip" }
                        rich_undo_btn := KitButtonOutline{ height: 28 draw_bg.border_radius: 8.0 text: "Rich Undo" }
                        reset_x2_btn := KitButtonGhost{ height: 28 draw_bg.border_radius: 8.0 text: "Reset X2" }
                    }

                    View{
                        width: Fill height: Fit flow: Right spacing: 14
                        clip_x: false clip_y: false

                        RoundedView{
                            width: 575 height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ width: Fill text: "K-058 CodeEditor · 50k Lines + 20k-Col Long Line + Atomic IME Undo" }
                            View{
                                width: Fill height: Fit flow: Right spacing: 6 align: Align{ y: 0.5 }
                                clip_x: false clip_y: false
                                code_search_in := KitTextInput{
                                    width: Fill
                                    inner.empty_text: "Search 50k lines..."
                                    a11y_name: "CodeEditor incremental search"
                                }
                            }
                            code_viewport := KitLabelCaption{ width: Fill text: "" }
                            code_bench_lbl := KitLabelCaption{ width: Fill text: "" }
                            code_status := KitLabelCaption{ width: Fill text: "CodeEditor: pending" }
                        }

                        RoundedView{
                            width: Fill height: Fit flow: Down padding: 12 spacing: 8
                            clip_x: false clip_y: false
                            draw_bg +: {
                                color_dither: 0.0
                                color: mod.kit.palette.popover
                                border_color: mod.kit.palette.popover_stroke
                                border_size: 1.0
                                border_radius: 12.0
                            }
                            KitLabel{ width: Fill text: "K-059 RichTextEditor · Structured Blocks+Spans, Safe Paste & Roundtrip" }
                            rich_blocks_lbl := KitLabelCaption{ width: Fill text: "" }
                            rich_canonical_lbl := KitLabelCaption{ width: Fill text: "" }
                            rich_status := KitLabelCaption{ width: Fill text: "RichTextEditor: pending" }
                        }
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
    seeded: bool,
    #[rust]
    code_ed: Option<CodeEditorExperiment>,
    #[rust]
    code_top_line: usize,
    #[rust]
    open_50k_us: u128,
    #[rust]
    slice_20k_us: u128,
    #[rust]
    search_50k_us: u128,
    #[rust]
    rich_ed: Option<RichTextEditorExperiment>,
    #[rust]
    rich_js_rejected: bool,
    #[rust]
    rich_roundtrip_equal: bool,
}

impl App {
    fn init_x2(&mut self, cx: &mut Cx) {
        let raw_50k = CodeEditorExperiment::generate_large_50k_file_with_20k_long_line();
        let t0 = Instant::now();
        let ed = CodeEditorExperiment::open_document(&raw_50k, "rust", false);
        self.open_50k_us = t0.elapsed().as_micros();

        let t1 = Instant::now();
        let _ = ed.visible_window(24_998, 8, 96);
        self.slice_20k_us = t1.elapsed().as_micros();

        let t2 = Instant::now();
        let _ = ed.search_literal("shard_handler_49999", 8);
        self.search_50k_us = t2.elapsed().as_micros();

        self.code_ed = Some(ed);
        self.code_top_line = 8;
        self.ui
            .kit_text_input(cx, ids!(code_search_in))
            .set_text(cx, "shard_handler_49999");

        self.rich_ed = Some(RichTextEditorExperiment::default());
        self.rich_js_rejected = false;
        self.rich_roundtrip_equal = false;
        self.sync_ui(cx);
    }

    fn sync_ui(&self, cx: &mut Cx) {
        if let Some(ref ed) = self.code_ed {
            let rows = ed.visible_window(self.code_top_line, 6, 68);
            let formatted = rows
                .iter()
                .map(|(ln, txt)| format!("L{ln:05} | {txt}"))
                .collect::<Vec<_>>()
                .join("\n");
            self.ui
                .label(cx, ids!(code_viewport))
                .set_text(cx, &formatted);
            self.ui.label(cx, ids!(code_bench_lbl)).set_text(
                cx,
                &format!(
                    "50k Bench: bytes={} open_us={} slice20k_us={} search50k_us={}",
                    ed.total_bytes(),
                    self.open_50k_us,
                    self.slice_20k_us,
                    self.search_50k_us
                ),
            );
            let q = self.ui.kit_text_input(cx, ids!(code_search_in)).text();
            let hits = ed.search_literal(&q, 16);
            let fallback = matches!(
                ed.syntax_status(),
                SyntaxEngineStatus::FallbackPlainText { .. }
            );
            self.ui.label(cx, ids!(code_status)).set_text(
                cx,
                &format!(
                    "CodeEditor: lines={} long25000_chars={} undo={} hits={} plain_fallback={fallback}",
                    ed.line_count(),
                    ed.line(25_000).map_or(0, |s| s.chars().count()),
                    ed.undo_depth(),
                    hits.len(),
                ),
            );
        }

        if let Some(ref doc) = self.rich_ed {
            let preview = doc
                .blocks()
                .iter()
                .enumerate()
                .map(|(i, b)| format!("P{i} (spans={}): {}", b.spans.len(), b.text))
                .collect::<Vec<_>>()
                .join("\n");
            self.ui
                .label(cx, ids!(rich_blocks_lbl))
                .set_text(cx, &preview);
            let canon = doc.export_canonical();
            self.ui
                .label(cx, ids!(rich_canonical_lbl))
                .set_text(cx, canon.trim());
            self.ui.label(cx, ids!(rich_status)).set_text(
                cx,
                &format!(
                    "RichTextEditor: blocks={} undo={} js_rejected={} script_stripped={} roundtrip_equal={}",
                    doc.blocks().len(),
                    doc.undo_depth(),
                    self.rich_js_rejected,
                    !canon.contains("steal"),
                    self.rich_roundtrip_equal
                ),
            );
        }
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(toggle_theme)).clicked(actions) {
            let next = match base_theme(cx) {
                BaseTheme::Dark => BaseTheme::Light,
                _ => BaseTheme::Dark,
            };
            set_base_theme(cx, next);
            cx.request_style_reload();
            return;
        }
        if self.ui.button(cx, ids!(reset_x2_btn)).clicked(actions) {
            self.init_x2(cx);
            return;
        }
        if self.ui.button(cx, ids!(code_ime_btn)).clicked(actions) {
            if let Some(ref mut ed) = self.code_ed {
                ed.set_cursor(10, 0);
                ed.update_ime_preedit("zh");
                ed.update_ime_preedit("zhongwen");
                ed.commit_ime_preedit("// 中文IME落词 ");
            }
            self.code_top_line = 8;
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(code_indent_btn)).clicked(actions) {
            if let Some(ref mut ed) = self.code_ed {
                ed.indent_lines(10, 12, false);
            }
            self.code_top_line = 8;
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(code_long_btn)).clicked(actions) {
            self.code_top_line = 24_998;
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(code_grammar_btn)).clicked(actions) {
            let raw_50k = CodeEditorExperiment::generate_large_50k_file_with_20k_long_line();
            self.code_ed = Some(CodeEditorExperiment::open_document(
                &raw_50k,
                "unknown-dsl",
                true,
            ));
            self.code_top_line = 8;
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(code_undo_btn)).clicked(actions) {
            if let Some(ref mut ed) = self.code_ed {
                let _ = ed.undo();
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(rich_ime_btn)).clicked(actions) {
            if let Some(ref mut doc) = self.rich_ed {
                doc.set_selection(0, 12, 12);
                doc.update_ime_preedit("bian");
                doc.update_ime_preedit("bianji");
                doc.commit_ime_preedit("编辑器");
            }
            self.sync_ui(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(rich_bold_link_btn))
            .clicked(actions)
        {
            if let Some(ref mut doc) = self.rich_ed {
                doc.set_selection(0, 0, 11);
                let _ = doc.toggle_bold_on_selection();
                self.rich_js_rejected = doc.set_link_on_selection("javascript:alert(1)").is_err();
                doc.set_selection(0, 12, 15);
                let _ = doc.set_link_on_selection("https://github.com/futuping/makepad-kit");
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(rich_paste_btn)).clicked(actions) {
            if let Some(ref mut doc) = self.rich_ed {
                doc.set_selection(1, 3, 3);
                let _ = doc.paste_payload(
                    "text/html",
                    "<script>steal()</script><p>跨段首行</p><p>跨段次行 Safe</p>",
                );
            }
            self.sync_ui(cx);
            return;
        }
        if self
            .ui
            .button(cx, ids!(rich_roundtrip_btn))
            .clicked(actions)
        {
            if let Some(ref doc) = self.rich_ed {
                let exported = doc.export_canonical();
                if let Ok(reimported) = RichTextEditorExperiment::import_canonical(&exported) {
                    self.rich_roundtrip_equal = reimported.blocks() == doc.blocks()
                        && reimported.selection() == doc.selection();
                }
            }
            self.sync_ui(cx);
            return;
        }
        if self.ui.button(cx, ids!(rich_undo_btn)).clicked(actions) {
            if let Some(ref mut doc) = self.rich_ed {
                let _ = doc.undo();
            }
            self.sync_ui(cx);
            return;
        }
        if self
            .ui
            .kit_text_input(cx, ids!(code_search_in))
            .changed(actions)
            .is_some()
        {
            self.sync_ui(cx);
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
        if !self.seeded {
            self.seeded = true;
            self.init_x2(cx);
        }
        let actions = cx.capture_actions(|cx| {
            self.ui.handle_event(cx, event, &mut Scope::empty());
        });
        if !actions.is_empty() {
            self.handle_actions(cx, &actions);
        }
    }
}
