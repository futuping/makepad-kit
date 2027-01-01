//! Candidate Experiments `X2` (`HANDOFF.md` §10, isolated under `features = ["candidates"]`):
//! - `K-058 CodeEditor` (`code-editor/default`, `code-editor/large-file-ime`): line-indexed code
//!   buffer evaluating open, CJK/Latin atomic IME preedit, multi-line indent/outdent, multi-step
//!   undo/redo, incremental search, syntax-grammar load failure fallback to plain text, and
//!   50,000-line + 20,000-char long-line memory & slicing benchmark.
//! - `K-059 RichTextEditor` (`rich-text-editor/default`, `rich-text-editor/paste-roundtrip`):
//!   structured block+span document editor with atomic IME composition history, Bold & validated
//!   Link range toggling, cross-paragraph paste, undo/redo restoring text + style ranges + cursor,
//!   canonical export/import roundtrip, and safe plain-text fallback for unknown/unsafe paste formats.

// ============================================================================
// K-058 CodeEditor · Line-Indexed Buffer, IME Undo, Syntax Fallback & 50k Bench
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyntaxEngineStatus {
    Loaded {
        language: String,
        token_spans: usize,
    },
    FallbackPlainText {
        language: String,
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CodeUndoEntry {
    lines: Vec<String>,
    cursor: (usize, usize),
}

#[derive(Clone, Debug)]
pub struct CodeEditorExperiment {
    lines: Vec<String>,
    cursor: (usize, usize),
    syntax_status: SyntaxEngineStatus,
    ime_preedit_snapshot: Option<CodeUndoEntry>,
    ime_preedit_len_chars: usize,
    undo_stack: Vec<CodeUndoEntry>,
    redo_stack: Vec<CodeUndoEntry>,
}

impl CodeEditorExperiment {
    pub fn open_document(source: &str, language: &str, simulate_grammar_failure: bool) -> Self {
        let mut lines: Vec<String> = source.split('\n').map(str::to_owned).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let syntax_status = if simulate_grammar_failure || language == "unknown-dsl" {
            SyntaxEngineStatus::FallbackPlainText {
                language: language.to_owned(),
                reason: format!("Grammar `{language}` unavailable; degraded safely to plain text."),
            }
        } else {
            let approx_tokens = lines
                .iter()
                .take(512)
                .map(|l| l.split_whitespace().count())
                .sum();
            SyntaxEngineStatus::Loaded {
                language: language.to_owned(),
                token_spans: approx_tokens,
            }
        };
        Self {
            lines,
            cursor: (0, 0),
            syntax_status,
            ime_preedit_snapshot: None,
            ime_preedit_len_chars: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Generates a deterministic 50,000-line Rust/CJK source file including a 20,000-character
    /// single long line at line 25,000 for large-file & long-line latency/memory benchmarking.
    pub fn generate_large_50k_file_with_20k_long_line() -> String {
        let mut out = String::with_capacity(2_350_000);
        for i in 0..50_000 {
            if i > 0 {
                out.push('\n');
            }
            if i == 25_000 {
                out.push_str("let ultra_long_line = \"");
                for _ in 0..2_000 {
                    out.push_str("ShardCode0");
                }
                out.push_str("\";");
            } else {
                out.push_str(&format!(
                    "fn shard_handler_{i:05}(ctx: &mut Context) -> usize {{ /* shard handler #{i} */ {i} }}"
                ));
            }
        }
        out
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn total_bytes(&self) -> usize {
        self.lines
            .iter()
            .map(|l| l.len() + 1)
            .sum::<usize>()
            .saturating_sub(1)
    }

    pub const fn cursor(&self) -> (usize, usize) {
        self.cursor
    }

    pub fn syntax_status(&self) -> &SyntaxEngineStatus {
        &self.syntax_status
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn line(&self, idx: usize) -> Option<&str> {
        self.lines.get(idx).map(String::as_str)
    }

    /// Virtualized viewport line window (`O(visible_rows)` + horizontal long-line char clipping
    /// so a 20,000-char single line never blows up GPU glyph shaping!).
    pub fn visible_window(
        &self,
        top_line: usize,
        max_rows: usize,
        max_cols_chars: usize,
    ) -> Vec<(usize, String)> {
        let start = top_line.min(self.lines.len());
        let end = (start + max_rows).min(self.lines.len());
        self.lines[start..end]
            .iter()
            .enumerate()
            .map(|(off, line)| {
                let clipped: String = line.chars().take(max_cols_chars).collect();
                (start + off, clipped)
            })
            .collect()
    }

    pub fn set_cursor(&mut self, line: usize, char_col: usize) {
        let l = line.min(self.lines.len().saturating_sub(1));
        let max_c = self.lines[l].chars().count();
        self.cursor = (l, char_col.min(max_c));
    }

    fn push_undo_snapshot(&mut self) {
        self.undo_stack.push(CodeUndoEntry {
            lines: self.lines.clone(),
            cursor: self.cursor,
        });
        self.redo_stack.clear();
    }

    fn char_to_byte_idx(s: &str, char_col: usize) -> usize {
        s.char_indices().nth(char_col).map_or(s.len(), |(b, _)| b)
    }

    pub fn insert_committed_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.push_undo_snapshot();
        self.insert_raw_no_history(text);
    }

    fn insert_raw_no_history(&mut self, text: &str) {
        let (line_idx, col_chars) = self.cursor;
        let b_idx = Self::char_to_byte_idx(&self.lines[line_idx], col_chars);
        let tail = self.lines[line_idx][b_idx..].to_owned();
        self.lines[line_idx].truncate(b_idx);

        let parts: Vec<&str> = text.split('\n').collect();
        if parts.len() == 1 {
            self.lines[line_idx].push_str(parts[0]);
            let new_col = col_chars + parts[0].chars().count();
            self.lines[line_idx].push_str(&tail);
            self.cursor = (line_idx, new_col);
        } else {
            self.lines[line_idx].push_str(parts[0]);
            for (i, mid) in parts[1..parts.len() - 1].iter().enumerate() {
                self.lines.insert(line_idx + 1 + i, (*mid).to_owned());
            }
            let last_part = parts[parts.len() - 1];
            let last_col = last_part.chars().count();
            let mut final_line = last_part.to_owned();
            final_line.push_str(&tail);
            self.lines.insert(line_idx + parts.len() - 1, final_line);
            self.cursor = (line_idx + parts.len() - 1, last_col);
        }
    }

    /// Atomic CJK IME preedit session: intermediate pinyin updates do NOT push broken undo entries!
    pub fn update_ime_preedit(&mut self, preedit: &str) {
        if self.ime_preedit_snapshot.is_none() {
            self.ime_preedit_snapshot = Some(CodeUndoEntry {
                lines: self.lines.clone(),
                cursor: self.cursor,
            });
            self.ime_preedit_len_chars = 0;
        }
        // Remove previous preedit chars on current line:
        if self.ime_preedit_len_chars > 0 {
            let (l, c) = self.cursor;
            let start_c = c.saturating_sub(self.ime_preedit_len_chars);
            let b0 = Self::char_to_byte_idx(&self.lines[l], start_c);
            let b1 = Self::char_to_byte_idx(&self.lines[l], c);
            self.lines[l].replace_range(b0..b1, "");
            self.cursor = (l, start_c);
        }
        let n_chars = preedit.chars().count();
        self.insert_raw_no_history(preedit);
        self.ime_preedit_len_chars = n_chars;
    }

    pub fn commit_ime_preedit(&mut self, final_text: &str) {
        if let Some(snap) = self.ime_preedit_snapshot.take() {
            self.lines = snap.lines.clone();
            self.cursor = snap.cursor;
            self.ime_preedit_len_chars = 0;
            if !final_text.is_empty() {
                self.undo_stack.push(snap);
                self.redo_stack.clear();
                self.insert_raw_no_history(final_text);
            }
        } else {
            self.insert_committed_text(final_text);
        }
    }

    pub fn indent_lines(&mut self, start_line: usize, end_line_inclusive: usize, outdent: bool) {
        if self.lines.is_empty() {
            return;
        }
        self.push_undo_snapshot();
        let s = start_line.min(self.lines.len() - 1);
        let e = end_line_inclusive.min(self.lines.len() - 1);
        for line in &mut self.lines[s..=e] {
            if outdent {
                let strip = line.chars().take(4).take_while(|&c| c == ' ').count();
                if strip > 0 {
                    line.drain(..strip);
                }
            } else {
                line.insert_str(0, "    ");
            }
        }
    }

    pub fn search_literal(&self, needle: &str, max_hits: usize) -> Vec<(usize, usize)> {
        if needle.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for (line_idx, line) in self.lines.iter().enumerate() {
            for (byte_idx, _) in line.match_indices(needle) {
                hits.push((line_idx, line[..byte_idx].chars().count()));
                if hits.len() >= max_hits {
                    return hits;
                }
            }
        }
        hits
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(CodeUndoEntry {
            lines: self.lines.clone(),
            cursor: self.cursor,
        });
        self.lines = prev.lines;
        self.cursor = prev.cursor;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(CodeUndoEntry {
            lines: self.lines.clone(),
            cursor: self.cursor,
        });
        self.lines = next.lines;
        self.cursor = next.cursor;
        true
    }
}

// ============================================================================
// K-059 RichTextEditor · Structured Document, IME Undo, Paste & Roundtrip
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RichStyleMarks {
    pub bold: bool,
    pub link_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichStyleRange {
    pub start_char: usize,
    pub end_char: usize,
    pub marks: RichStyleMarks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichParagraph {
    pub text: String,
    pub spans: Vec<RichStyleRange>,
}

impl RichParagraph {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            spans: Vec::new(),
        }
    }

    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RichSelection {
    pub block_idx: usize,
    pub start_char: usize,
    pub end_char: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RichDocSnapshot {
    blocks: Vec<RichParagraph>,
    selection: RichSelection,
}

#[derive(Clone, Debug)]
pub struct RichTextEditorExperiment {
    blocks: Vec<RichParagraph>,
    selection: RichSelection,
    ime_base: Option<RichDocSnapshot>,
    undo_stack: Vec<RichDocSnapshot>,
    redo_stack: Vec<RichDocSnapshot>,
}

impl Default for RichTextEditorExperiment {
    fn default() -> Self {
        Self::new(vec![
            RichParagraph::plain("Makepad Kit Structured Rich Text Editor"),
            RichParagraph::plain("Paragraph two supports cross-block paste and style roundtrips."),
        ])
    }
}

impl RichTextEditorExperiment {
    pub fn new(mut blocks: Vec<RichParagraph>) -> Self {
        if blocks.is_empty() {
            blocks.push(RichParagraph::plain(""));
        }
        Self {
            blocks,
            selection: RichSelection {
                block_idx: 0,
                start_char: 0,
                end_char: 0,
            },
            ime_base: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn blocks(&self) -> &[RichParagraph] {
        &self.blocks
    }

    pub const fn selection(&self) -> RichSelection {
        self.selection
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn set_selection(&mut self, block_idx: usize, start_char: usize, end_char: usize) {
        let b = block_idx.min(self.blocks.len() - 1);
        let max_c = self.blocks[b].char_len();
        let s = start_char.min(max_c);
        let e = end_char.clamp(s, max_c);
        self.selection = RichSelection {
            block_idx: b,
            start_char: s,
            end_char: e,
        };
    }

    fn save_undo(&mut self) {
        self.undo_stack.push(RichDocSnapshot {
            blocks: self.blocks.clone(),
            selection: self.selection,
        });
        self.redo_stack.clear();
    }

    fn char_to_byte(s: &str, c: usize) -> usize {
        s.char_indices().nth(c).map_or(s.len(), |(b, _)| b)
    }

    fn insert_in_block_no_history(&mut self, block_idx: usize, at_char: usize, ins: &str) {
        let ins_chars = ins.chars().count();
        let b = Self::char_to_byte(&self.blocks[block_idx].text, at_char);
        self.blocks[block_idx].text.insert_str(b, ins);
        for sp in &mut self.blocks[block_idx].spans {
            if sp.start_char >= at_char {
                sp.start_char += ins_chars;
                sp.end_char += ins_chars;
            } else if sp.end_char > at_char {
                sp.end_char += ins_chars;
            }
        }
    }

    /// Atomic IME preedit update: never creates per-keystroke undo entries during pinyin composition!
    pub fn update_ime_preedit(&mut self, preedit: &str) {
        if self.ime_base.is_none() {
            self.ime_base = Some(RichDocSnapshot {
                blocks: self.blocks.clone(),
                selection: self.selection,
            });
        }
        let base = self.ime_base.as_ref().unwrap().clone();
        self.blocks = base.blocks;
        self.selection = base.selection;
        let b = self.selection.block_idx;
        let c = self.selection.start_char;
        self.insert_in_block_no_history(b, c, preedit);
        let end = c + preedit.chars().count();
        self.selection = RichSelection {
            block_idx: b,
            start_char: end,
            end_char: end,
        };
    }

    pub fn commit_ime_preedit(&mut self, committed: &str) {
        if let Some(base) = self.ime_base.take() {
            self.blocks = base.blocks.clone();
            self.selection = base.selection;
            if !committed.is_empty() {
                self.undo_stack.push(base);
                self.redo_stack.clear();
                let b = self.selection.block_idx;
                let c = self.selection.start_char;
                self.insert_in_block_no_history(b, c, committed);
                let end = c + committed.chars().count();
                self.selection = RichSelection {
                    block_idx: b,
                    start_char: end,
                    end_char: end,
                };
            }
        }
    }

    pub fn toggle_bold_on_selection(&mut self) -> bool {
        let sel = self.selection;
        if sel.start_char >= sel.end_char {
            return false;
        }
        self.save_undo();
        let spans = &mut self.blocks[sel.block_idx].spans;
        if let Some(pos) = spans.iter().position(|s| {
            s.start_char == sel.start_char && s.end_char == sel.end_char && s.marks.bold
        }) {
            if spans[pos].marks.link_url.is_none() {
                spans.remove(pos);
            } else {
                spans[pos].marks.bold = false;
            }
        } else {
            spans.push(RichStyleRange {
                start_char: sel.start_char,
                end_char: sel.end_char,
                marks: RichStyleMarks {
                    bold: true,
                    link_url: None,
                },
            });
            spans.sort_by_key(|s| (s.start_char, s.end_char));
        }
        true
    }

    /// Applies an `https://` or `mailto:` link to the current selection; rejects unsafe `javascript:` URLs!
    pub fn set_link_on_selection(&mut self, url: &str) -> Result<(), &'static str> {
        let trimmed = url.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("javascript:") || lower.starts_with("data:") {
            return Err("Unsafe URL scheme rejected");
        }
        if !(lower.starts_with("https://")
            || lower.starts_with("http://")
            || lower.starts_with("mailto:"))
        {
            return Err("Only http(s) and mailto links are permitted");
        }
        let sel = self.selection;
        if sel.start_char >= sel.end_char {
            return Err("Select a non-empty range first");
        }
        self.save_undo();
        self.blocks[sel.block_idx].spans.push(RichStyleRange {
            start_char: sel.start_char,
            end_char: sel.end_char,
            marks: RichStyleMarks {
                bold: false,
                link_url: Some(trimmed.to_owned()),
            },
        });
        self.blocks[sel.block_idx]
            .spans
            .sort_by_key(|s| (s.start_char, s.end_char));
        Ok(())
    }

    /// Sanitizes unknown / HTML / RTF clipboard payloads safely down to plain text (stripping
    /// `<script>...</script>` blocks and unknown HTML tags) and performs cross-paragraph splitting
    /// on `\n`!
    pub fn paste_payload(&mut self, mime_type: &str, raw_payload: &str) -> bool {
        let clean = match mime_type {
            "text/plain" => raw_payload.replace("\r\n", "\n"),
            _ => Self::strip_unknown_markup_to_safe_plain_text(raw_payload),
        };
        if clean.is_empty() {
            return false;
        }
        self.save_undo();
        let b = self.selection.block_idx;
        let s = self.selection.start_char;
        let e = self.selection.end_char;
        let b0 = Self::char_to_byte(&self.blocks[b].text, s);
        let b1 = Self::char_to_byte(&self.blocks[b].text, e);
        let tail_text = self.blocks[b].text[b1..].to_owned();
        self.blocks[b].text.truncate(b0);
        // Keep only spans strictly before `s` on the split head paragraph:
        self.blocks[b].spans.retain(|sp| sp.end_char <= s);

        let lines: Vec<&str> = clean.split('\n').collect();
        if lines.len() == 1 {
            self.blocks[b].text.push_str(lines[0]);
            let next_c = s + lines[0].chars().count();
            self.blocks[b].text.push_str(&tail_text);
            self.selection = RichSelection {
                block_idx: b,
                start_char: next_c,
                end_char: next_c,
            };
        } else {
            self.blocks[b].text.push_str(lines[0]);
            for (i, mid) in lines[1..lines.len() - 1].iter().enumerate() {
                self.blocks.insert(b + 1 + i, RichParagraph::plain(*mid));
            }
            let last_line = lines[lines.len() - 1];
            let end_c = last_line.chars().count();
            let mut last_para = last_line.to_owned();
            last_para.push_str(&tail_text);
            let new_b = b + lines.len() - 1;
            self.blocks.insert(new_b, RichParagraph::plain(last_para));
            self.selection = RichSelection {
                block_idx: new_b,
                start_char: end_c,
                end_char: end_c,
            };
        }
        true
    }

    pub fn strip_unknown_markup_to_safe_plain_text(raw: &str) -> String {
        // First strip any `<script ...>...</script>` or `<style ...>...</style>` blocks completely:
        let mut work = raw.replace("\r\n", "\n");
        for forbidden in ["script", "style"] {
            let open_pat = format!("<{forbidden}");
            let close_pat = format!("</{forbidden}>");
            loop {
                let lower = work.to_ascii_lowercase();
                let Some(s_idx) = lower.find(&open_pat) else {
                    break;
                };
                if let Some(rel_end) = lower[s_idx..].find(&close_pat) {
                    work.replace_range(s_idx..(s_idx + rel_end + close_pat.len()), "");
                } else {
                    work.truncate(s_idx);
                    break;
                }
            }
        }
        // Strip remaining `<...>` tags while converting `<p>` / `<br>` to `\n`:
        let mut out = String::with_capacity(work.len());
        let mut in_tag = false;
        let mut tag_buf = String::new();
        for ch in work.chars() {
            if ch == '<' {
                in_tag = true;
                tag_buf.clear();
            } else if ch == '>' && in_tag {
                in_tag = false;
                let tl = tag_buf.trim().to_ascii_lowercase();
                if (tl == "br" || tl == "br/" || tl == "/p" || tl == "/div")
                    && !out.ends_with('\n')
                    && !out.is_empty()
                {
                    out.push('\n');
                }
            } else if in_tag {
                tag_buf.push(ch);
            } else {
                out.push(ch);
            }
        }
        out.trim().to_owned()
    }

    /// Canonical line-oriented serialization preserving exact block text, style ranges, and selection!
    pub fn export_canonical(&self) -> String {
        let mut out = format!(
            "RICH_V1|sel={}:{}:{}\n",
            self.selection.block_idx, self.selection.start_char, self.selection.end_char
        );
        for blk in &self.blocks {
            let escaped = blk.text.replace('\\', "\\\\").replace('\n', "\\n");
            let mut span_parts = Vec::with_capacity(blk.spans.len());
            for sp in &blk.spans {
                let kind = if let Some(ref url) = sp.marks.link_url {
                    format!("L:{url}")
                } else if sp.marks.bold {
                    "B".to_owned()
                } else {
                    "N".to_owned()
                };
                span_parts.push(format!("{}-{}:{kind}", sp.start_char, sp.end_char));
            }
            out.push_str(&format!("P|{}|{}\n", span_parts.join(","), escaped));
        }
        out
    }

    pub fn import_canonical(serialized: &str) -> Result<Self, &'static str> {
        let mut lines = serialized.lines();
        let header = lines.next().ok_or("Missing RICH_V1 header")?;
        let sel_str = header
            .strip_prefix("RICH_V1|sel=")
            .ok_or("Invalid RICH_V1 header")?;
        let mut sel_nums = sel_str.split(':');
        let b_idx: usize = sel_nums
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or("Bad block_idx")?;
        let s_ch: usize = sel_nums
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or("Bad start_char")?;
        let e_ch: usize = sel_nums
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or("Bad end_char")?;

        let mut blocks = Vec::new();
        for line in lines {
            let rest = line.strip_prefix("P|").ok_or("Invalid paragraph line")?;
            let (spans_raw, text_esc) = rest.split_once('|').ok_or("Malformed paragraph")?;
            let text = text_esc.replace("\\n", "\n").replace("\\\\", "\\");
            let mut spans = Vec::new();
            if !spans_raw.is_empty() {
                for item in spans_raw.split(',') {
                    let (rng, kind) = item.split_once(':').ok_or("Bad span")?;
                    let (sc, ec) = rng.split_once('-').ok_or("Bad span range")?;
                    let start_char: usize = sc.parse().map_err(|_| "Bad start")?;
                    let end_char: usize = ec.parse().map_err(|_| "Bad end")?;
                    let marks = if let Some(url) = kind.strip_prefix("L:") {
                        RichStyleMarks {
                            bold: false,
                            link_url: Some(url.to_owned()),
                        }
                    } else {
                        RichStyleMarks {
                            bold: kind == "B",
                            link_url: None,
                        }
                    };
                    spans.push(RichStyleRange {
                        start_char,
                        end_char,
                        marks,
                    });
                }
            }
            blocks.push(RichParagraph { text, spans });
        }
        let mut doc = Self::new(blocks);
        doc.set_selection(b_idx, s_ch, e_ch);
        Ok(doc)
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(RichDocSnapshot {
            blocks: self.blocks.clone(),
            selection: self.selection,
        });
        self.blocks = prev.blocks;
        self.selection = prev.selection;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(RichDocSnapshot {
            blocks: self.blocks.clone(),
            selection: self.selection,
        });
        self.blocks = next.blocks;
        self.selection = next.selection;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x2_code_editor_handles_50k_lines_20k_long_line_atomic_ime_undo_and_syntax_fallback() {
        let big = CodeEditorExperiment::generate_large_50k_file_with_20k_long_line();
        let mut ed = CodeEditorExperiment::open_document(&big, "unknown-dsl", true);
        assert_eq!(ed.line_count(), 50_000);
        assert!(ed.line(25_000).unwrap().chars().count() >= 20_000);
        assert!(matches!(
            ed.syntax_status(),
            SyntaxEngineStatus::FallbackPlainText { .. }
        ));

        // Virtualized window clips long line 25,000 cleanly to 160 chars:
        let win = ed.visible_window(24_998, 5, 160);
        assert_eq!(win.len(), 5);
        assert_eq!(win[2].1.chars().count(), 160);

        // Multi-step IME preedit creates strictly 1 undo step:
        ed.set_cursor(10, 0);
        ed.update_ime_preedit("zh");
        ed.update_ime_preedit("zhongwen");
        assert_eq!(ed.undo_depth(), 0);
        ed.commit_ime_preedit("// 中文注释 ");
        assert_eq!(ed.undo_depth(), 1);
        assert!(ed.line(10).unwrap().starts_with("// 中文注释 "));

        ed.indent_lines(10, 12, false);
        assert_eq!(ed.undo_depth(), 2);
        let hits = ed.search_literal("shard_handler_49999", 8);
        assert_eq!(hits, vec![(49_999, 3)]);

        assert!(ed.undo());
        assert!(ed.undo());
        assert!(ed.line(10).unwrap().starts_with("fn shard_handler_00010"));
    }

    #[test]
    fn x2_rich_text_editor_preserves_atomic_ime_undo_cross_para_paste_roundtrip_and_safe_fallback()
    {
        let mut doc = RichTextEditorExperiment::default();
        // 1. Atomic IME input -> strictly 1 undo step!
        doc.set_selection(0, 12, 12);
        doc.update_ime_preedit("bian");
        doc.update_ime_preedit("bianji");
        assert_eq!(doc.undo_depth(), 0);
        doc.commit_ime_preedit("编辑器");
        assert_eq!(doc.undo_depth(), 1);

        // 2. Bold & validated Link range toggle (rejects `javascript:`!):
        doc.set_selection(0, 0, 11);
        assert!(doc.toggle_bold_on_selection());
        assert!(doc.set_link_on_selection("javascript:alert(1)").is_err());
        doc.set_selection(0, 12, 15);
        assert!(doc
            .set_link_on_selection("https://github.com/futuping/makepad-kit")
            .is_ok());

        // 3. Cross-paragraph paste with unsafe HTML `<script>` stripped safely to plain text:
        doc.set_selection(1, 3, 3);
        assert!(doc.paste_payload(
            "text/html",
            "<script>steal()</script><p>跨段首行</p><p>跨段次行 Safe</p>"
        ));
        assert_eq!(doc.blocks().len(), 3);
        assert!(!doc.export_canonical().contains("steal"));

        // 4. Export -> Import roundtrip preserves text, style spans, and selection byte-for-byte:
        doc.set_selection(0, 0, 11);
        let exported = doc.export_canonical();
        let imported = RichTextEditorExperiment::import_canonical(&exported).unwrap();
        assert_eq!(imported.blocks(), doc.blocks());
        assert_eq!(imported.selection(), doc.selection());

        // 5. Undo/redo restores structured state cleanly:
        assert!(doc.undo());
        assert_eq!(doc.blocks().len(), 2);
        assert!(doc.redo());
        assert_eq!(doc.blocks().len(), 3);
    }
}
