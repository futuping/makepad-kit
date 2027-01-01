//! Pure Markdown AST parser, line-number-free code block model, and URL/resource safety
//! classifier (`K-048 KitMarkdownView`, `features = ["rich-text"]`).
//!
//! Enforces safe local degradation by default:
//! - Never executes embedded `<script>` / HTML event handlers or arbitrary local `file://` / `..` paths.
//! - Classifies links and image/resource references into safe host-handled intents vs locally degraded
//!   badges so a malformed link or broken resource never blocks sibling paragraphs or code blocks.
//! - Separates `raw_code` (copied to clipboard with zero line numbers!) from numbered display lines.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownUrlSafety {
    AllowedExternal,
    AllowedAnchor,
    AllowedRelative,
    BlockedDangerousScheme(String),
    BlockedArbitraryLocalPath,
    MalformedUrl,
}

impl MarkdownUrlSafety {
    pub fn is_allowed(&self) -> bool {
        matches!(
            self,
            Self::AllowedExternal | Self::AllowedAnchor | Self::AllowedRelative
        )
    }

    pub fn degradation_note(&self) -> Option<&'static str> {
        match self {
            Self::AllowedExternal | Self::AllowedAnchor | Self::AllowedRelative => None,
            Self::BlockedDangerousScheme(_) => Some("Blocked executable URI scheme"),
            Self::BlockedArbitraryLocalPath => Some("Blocked arbitrary local filesystem path"),
            Self::MalformedUrl => Some("Malformed or empty target URL"),
        }
    }
}

/// Classifies a link or resource target without performing any network or filesystem I/O.
pub fn classify_markdown_url(raw: &str) -> MarkdownUrlSafety {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return MarkdownUrlSafety::MalformedUrl;
    }
    if let Some(rest) = trimmed.strip_prefix('#') {
        return if rest.is_empty() {
            MarkdownUrlSafety::MalformedUrl
        } else {
            MarkdownUrlSafety::AllowedAnchor
        };
    }
    let lower = trimmed.to_ascii_lowercase();
    for bad in ["javascript:", "vbscript:", "data:"] {
        if lower.starts_with(bad) {
            return MarkdownUrlSafety::BlockedDangerousScheme(bad.trim_end_matches(':').to_owned());
        }
    }
    if lower.starts_with("file:")
        || trimmed.starts_with('/')
        || trimmed.starts_with("~/")
        || trimmed.starts_with('\\')
        || trimmed.contains("..")
        || (trimmed.len() >= 3
            && trimmed.as_bytes()[0].is_ascii_alphabetic()
            && trimmed.as_bytes()[1] == b':')
    {
        return MarkdownUrlSafety::BlockedArbitraryLocalPath;
    }
    if let Some((scheme, rest)) = lower.split_once(':') {
        return match scheme {
            "https" | "http" => {
                if rest.starts_with("//") && rest.len() > 2 {
                    MarkdownUrlSafety::AllowedExternal
                } else {
                    MarkdownUrlSafety::MalformedUrl
                }
            }
            "mailto" => {
                if rest.contains('@') && rest.len() >= 3 {
                    MarkdownUrlSafety::AllowedExternal
                } else {
                    MarkdownUrlSafety::MalformedUrl
                }
            }
            other => MarkdownUrlSafety::BlockedDangerousScheme(other.to_owned()),
        };
    }
    MarkdownUrlSafety::AllowedRelative
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownLinkSpec {
    pub link_id: String,
    pub label: String,
    pub raw_url: String,
    pub safety: MarkdownUrlSafety,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownResourceSpec {
    pub resource_id: String,
    pub alt: String,
    pub raw_src: String,
    pub safety: MarkdownUrlSafety,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownSpan {
    Plain(String),
    Bold(String),
    Italic(String),
    InlineCode(String),
    Link(MarkdownLinkSpec),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownCodeBlock {
    pub block_id: String,
    pub language: String,
    /// Pure source code copied to clipboard (NEVER prefixed with line numbers!).
    pub raw_code: String,
    pub line_count: usize,
}

impl MarkdownCodeBlock {
    pub fn numbered_gutter(&self) -> String {
        (1..=self.line_count.max(1))
            .map(|n| format!("{n:>2}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading {
        level: u8,
        text: String,
        spans: Vec<MarkdownSpan>,
    },
    Paragraph {
        spans: Vec<MarkdownSpan>,
    },
    ListItem {
        ordered_index: Option<usize>,
        spans: Vec<MarkdownSpan>,
    },
    Quote {
        spans: Vec<MarkdownSpan>,
    },
    Code(MarkdownCodeBlock),
    Resource(MarkdownResourceSpec),
    SanitizedEmbedWarning {
        tag_summary: String,
    },
    ThematicBreak,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkdownDocument {
    pub epoch: u64,
    pub blocks: Vec<MarkdownBlock>,
    pub links: Vec<MarkdownLinkSpec>,
    pub resources: Vec<MarkdownResourceSpec>,
    pub code_blocks: Vec<MarkdownCodeBlock>,
}

impl MarkdownDocument {
    pub fn parse(source: &str, epoch: u64) -> Self {
        let mut blocks = Vec::new();
        let mut links = Vec::new();
        let mut resources = Vec::new();
        let mut code_blocks = Vec::new();

        let mut in_fence: Option<(String, Vec<String>)> = None;
        let mut in_script_block = false;
        let mut para_buf: Vec<String> = Vec::new();

        let flush_paragraph = |para_buf: &mut Vec<String>,
                               blocks: &mut Vec<MarkdownBlock>,
                               links: &mut Vec<MarkdownLinkSpec>| {
            if para_buf.is_empty() {
                return;
            }
            let joined = para_buf.join(" ");
            para_buf.clear();
            let spans = parse_inline_spans(&joined, links);
            if !spans.is_empty() {
                blocks.push(MarkdownBlock::Paragraph { spans });
            }
        };

        for raw_line in source.lines() {
            let trimmed = raw_line.trim();

            if let Some((lang, mut code_lines)) = in_fence.take() {
                if trimmed.starts_with("```") {
                    let raw_code = code_lines.join("\n");
                    let line_count = code_lines.len().max(1);
                    let block_id = format!("code-{}", code_blocks.len() + 1);
                    let cb = MarkdownCodeBlock {
                        block_id,
                        language: lang,
                        raw_code,
                        line_count,
                    };
                    code_blocks.push(cb.clone());
                    blocks.push(MarkdownBlock::Code(cb));
                } else {
                    code_lines.push(raw_line.to_owned());
                    in_fence = Some((lang, code_lines));
                }
                continue;
            }

            let lower_trim = trimmed.to_ascii_lowercase();
            if in_script_block {
                if lower_trim.contains("</script>") {
                    in_script_block = false;
                }
                continue;
            }
            if lower_trim.starts_with("<script") || lower_trim.starts_with("<iframe") {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                let tag = if lower_trim.starts_with("<script") {
                    if !lower_trim.contains("</script>") {
                        in_script_block = true;
                    }
                    "<script>"
                } else {
                    "<iframe>"
                };
                blocks.push(MarkdownBlock::SanitizedEmbedWarning {
                    tag_summary: format!("Embedded {tag} blocked by default content policy"),
                });
                continue;
            }

            if let Some(fence_lang) = trimmed.strip_prefix("```") {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                in_fence = Some((fence_lang.trim().to_owned(), Vec::new()));
                continue;
            }

            if trimmed.is_empty() {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                continue;
            }

            if trimmed == "---" || trimmed == "***" {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                blocks.push(MarkdownBlock::ThematicBreak);
                continue;
            }

            // Standalone image / resource (`![alt](src)`):
            if let Some(res) = try_parse_standalone_resource(trimmed, resources.len() + 1) {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                resources.push(res.clone());
                blocks.push(MarkdownBlock::Resource(res));
                continue;
            }

            // Headings `#`..`####`:
            let hash_count = trimmed.bytes().take_while(|&b| b == b'#').count();
            if (1..=4).contains(&hash_count) && trimmed.as_bytes().get(hash_count) == Some(&b' ') {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                let htext = trimmed[hash_count + 1..].trim();
                let spans = parse_inline_spans(htext, &mut links);
                blocks.push(MarkdownBlock::Heading {
                    level: hash_count as u8,
                    text: plain_text_of_spans(&spans),
                    spans,
                });
                continue;
            }

            // Blockquote `> ...`:
            if let Some(qtext) = trimmed.strip_prefix("> ") {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                let spans = parse_inline_spans(qtext.trim(), &mut links);
                blocks.push(MarkdownBlock::Quote { spans });
                continue;
            }

            // Unordered list `- ...` or `* ...`:
            if let Some(item_txt) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                let spans = parse_inline_spans(item_txt.trim(), &mut links);
                blocks.push(MarkdownBlock::ListItem {
                    ordered_index: None,
                    spans,
                });
                continue;
            }

            // Ordered list `1. ...`:
            if let Some((num_part, rest)) = trimmed.split_once(". ") {
                if !num_part.is_empty() && num_part.bytes().all(|b| b.is_ascii_digit()) {
                    if let Ok(idx) = num_part.parse::<usize>() {
                        flush_paragraph(&mut para_buf, &mut blocks, &mut links);
                        let spans = parse_inline_spans(rest.trim(), &mut links);
                        blocks.push(MarkdownBlock::ListItem {
                            ordered_index: Some(idx),
                            spans,
                        });
                        continue;
                    }
                }
            }

            para_buf.push(trimmed.to_owned());
        }

        if let Some((lang, code_lines)) = in_fence.take() {
            let raw_code = code_lines.join("\n");
            let line_count = code_lines.len().max(1);
            let block_id = format!("code-{}", code_blocks.len() + 1);
            let cb = MarkdownCodeBlock {
                block_id,
                language: lang,
                raw_code,
                line_count,
            };
            code_blocks.push(cb.clone());
            blocks.push(MarkdownBlock::Code(cb));
        }
        flush_paragraph(&mut para_buf, &mut blocks, &mut links);

        Self {
            epoch,
            blocks,
            links,
            resources,
            code_blocks,
        }
    }
}

fn try_parse_standalone_resource(trimmed: &str, next_idx: usize) -> Option<MarkdownResourceSpec> {
    let rest = trimmed.strip_prefix("![")?;
    let (alt, after_alt) = rest.split_once("](")?;
    let raw_src = after_alt.strip_suffix(')')?;
    let safety = classify_markdown_url(raw_src);
    Some(MarkdownResourceSpec {
        resource_id: format!("res-{next_idx}"),
        alt: alt.trim().to_owned(),
        raw_src: raw_src.trim().to_owned(),
        safety,
    })
}

pub fn plain_text_of_spans(spans: &[MarkdownSpan]) -> String {
    let mut out = String::new();
    for sp in spans {
        match sp {
            MarkdownSpan::Plain(s)
            | MarkdownSpan::Bold(s)
            | MarkdownSpan::Italic(s)
            | MarkdownSpan::InlineCode(s) => out.push_str(s),
            MarkdownSpan::Link(l) => out.push_str(&l.label),
        }
    }
    out
}

pub fn parse_inline_spans(input: &str, links_out: &mut Vec<MarkdownLinkSpec>) -> Vec<MarkdownSpan> {
    let mut spans = Vec::new();
    let mut rest = input;
    let mut plain = String::new();

    let flush_plain = |plain: &mut String, spans: &mut Vec<MarkdownSpan>| {
        if !plain.is_empty() {
            spans.push(MarkdownSpan::Plain(std::mem::take(plain)));
        }
    };

    while !rest.is_empty() {
        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some((code, tail)) = after_tick.split_once('`') {
                flush_plain(&mut plain, &mut spans);
                spans.push(MarkdownSpan::InlineCode(code.to_owned()));
                rest = tail;
                continue;
            }
        }
        if let Some(after_bold) = rest.strip_prefix("**") {
            if let Some((bold, tail)) = after_bold.split_once("**") {
                flush_plain(&mut plain, &mut spans);
                spans.push(MarkdownSpan::Bold(bold.to_owned()));
                rest = tail;
                continue;
            }
        }
        if let Some(after_open) = rest.strip_prefix('[') {
            if let Some((label, url, tail)) = try_split_markdown_link(after_open) {
                flush_plain(&mut plain, &mut spans);
                let link_id = format!("lnk-{}", links_out.len() + 1);
                let safety = classify_markdown_url(url);
                let spec = MarkdownLinkSpec {
                    link_id,
                    label: if label.trim().is_empty() {
                        url.trim().to_owned()
                    } else {
                        label.to_owned()
                    },
                    raw_url: url.trim().to_owned(),
                    safety,
                };
                links_out.push(spec.clone());
                spans.push(MarkdownSpan::Link(spec));
                rest = tail;
                continue;
            }
        }
        if let Some(after_ital) = rest.strip_prefix('*') {
            if !after_ital.starts_with('*') {
                if let Some((ital, tail)) = after_ital.split_once('*') {
                    if !ital.is_empty() {
                        flush_plain(&mut plain, &mut spans);
                        spans.push(MarkdownSpan::Italic(ital.to_owned()));
                        rest = tail;
                        continue;
                    }
                }
            }
        }

        let ch = rest.chars().next().unwrap_or('\0');
        plain.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    flush_plain(&mut plain, &mut spans);
    spans
}

fn try_split_markdown_link(after_open_bracket: &str) -> Option<(&str, &str, &str)> {
    let close_bracket = after_open_bracket.find(']')?;
    let label = &after_open_bracket[..close_bracket];
    if label.contains('[') {
        return None;
    }
    let after_label = after_open_bracket[close_bracket + 1..].strip_prefix('(')?;
    let mut depth = 1usize;
    for (idx, ch) in after_label.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((label, &after_label[..idx], &after_label[idx + 1..]));
                }
            }
            _ => {}
        }
    }
    None
}

pub fn sample_c3_markdown_primary() -> &'static str {
    r#"# Operator Specification

This document defines the **Streaming Feature Normalization** (`NormalizeOp`) contract across *desktop & WebGL2* runtimes. All external navigation and resource loads emit host-owned intents rather than executing directly.

- Input ports: `rows (Row)` and `scale (f64)`, with full UTF-8 identifier wrapping and column clipping.
- Security boundary: blocks `javascript:`, embedded `<script>`, and arbitrary local filesystem paths by default, degrading unsafe links locally without blocking sibling prose.

<script>window.__never_executed = true;</script>

```rust
pub fn normalize_zscore(x: f64, mean: f64, std_dev: f64) -> f64 {
    let denom = if std_dev.abs() < 1e-12 { 1.0 } else { std_dev };
    (x - mean) / denom
}
```

See [Architecture Docs](https://ui.shadcn.com/docs), in-page anchor [Platform Limits](#platform-limits), and the safely degraded unsafe link [Dangerous Script Link](javascript:alert(1)).

![Operator Topology Diagram](assets/operator-dag.svg)

![Local Resource Blocked](file:///etc/passwd)
"#
}

pub fn sample_c3_markdown_secondary() -> &'static str {
    r#"# Release Notes v0.4

Switching documents increments `doc_epoch` immediately and clears cached link and code-block state from the previous document without stale flashes.

1. Atomic multi-node move and connection undo roundtrip parity verified.
2. Property inspector supports multi-target `Mixed` display and single-commit batch writes.

```toml
[dependencies]
makepad-kit = { features = ["graph", "inspector", "rich-text"] }
```
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_parser_strips_scripts_degrades_bad_links_locally_and_copies_code_without_line_numbers(
    ) {
        let doc = MarkdownDocument::parse(sample_c3_markdown_primary(), 1);
        assert_eq!(doc.epoch, 1);

        // 1. Embedded `<script>` is blocked and replaced by a sanitized warning block:
        assert!(doc
            .blocks
            .iter()
            .any(|b| matches!(b, MarkdownBlock::SanitizedEmbedWarning { .. })));

        // 2. Code block `raw_code` has ZERO line numbers even though `numbered_gutter()` formats ` 1\n 2...`:
        assert_eq!(doc.code_blocks.len(), 1);
        let cb = &doc.code_blocks[0];
        assert_eq!(cb.language, "rust");
        assert!(cb.raw_code.starts_with("pub fn normalize_zscore"));
        assert!(!cb.raw_code.contains(" 1 "));
        assert_eq!(cb.line_count, 4);
        assert_eq!(cb.numbered_gutter(), " 1\n 2\n 3\n 4");

        // 3. Valid external & anchor links coexist on the same paragraph as a locally degraded `javascript:` link!
        assert_eq!(doc.links.len(), 3);
        assert_eq!(doc.links[0].safety, MarkdownUrlSafety::AllowedExternal);
        assert_eq!(doc.links[1].safety, MarkdownUrlSafety::AllowedAnchor);
        assert_eq!(
            doc.links[2].safety,
            MarkdownUrlSafety::BlockedDangerousScheme("javascript".to_owned())
        );
        assert_eq!(doc.links[2].raw_url, "javascript:alert(1)");

        // Balanced parentheses in Wikipedia-style URLs and preceding bracketed text `[0]`:
        let mut extra_links = Vec::new();
        let extra_spans = parse_inline_spans(
            "Slot [0] see [Rust](https://en.wikipedia.org/wiki/Rust_(programming_language)).",
            &mut extra_links,
        );
        assert_eq!(extra_links.len(), 1);
        assert_eq!(extra_links[0].label, "Rust");
        assert_eq!(
            extra_links[0].raw_url,
            "https://en.wikipedia.org/wiki/Rust_(programming_language)"
        );
        assert_eq!(plain_text_of_spans(&extra_spans), "Slot [0] see Rust.");

        // 4. Relative resource intent vs blocked `file://` local path degradation:
        assert_eq!(doc.resources.len(), 2);
        assert_eq!(doc.resources[0].safety, MarkdownUrlSafety::AllowedRelative);
        assert_eq!(
            doc.resources[1].safety,
            MarkdownUrlSafety::BlockedArbitraryLocalPath
        );

        // 5. Document switch replaces blocks atomically under incremented epoch:
        let doc2 = MarkdownDocument::parse(sample_c3_markdown_secondary(), 2);
        assert_eq!(doc2.epoch, 2);
        assert_eq!(doc2.links.len(), 0);
        assert_eq!(doc2.code_blocks.len(), 1);
        assert_eq!(doc2.code_blocks[0].language, "toml");
    }
}
