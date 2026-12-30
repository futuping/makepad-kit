//! Candidate Experiments `X1` (`HANDOFF.md` §10, isolated under `features = ["candidates"]`):
//! - `K-057 Chart` (`chart/default`, `chart/outlier`): extrema-preserving 4-point bucket downsampling
//!   over dense series with isolated spikes, deep negative dips, and `None` gaps, with exact
//!   hit-back mapping to original data indices, zoom windowing, keyboard stepping, and text summary.
//! - `K-060 MathView` (`math-view/default`, `math-view/bad-expression`): inline & block formula AST
//!   with isolated per-expression error fallback preserving copyable source without blocking siblings.
//! - `K-061 ImageViewer` (`image-viewer/default`, `image-viewer/cancel-large`): fit/1:1/pan/zoom
//!   viewer with explicit pixel & byte caps, monotonic async ticket cancellation on `A -> B` switch,
//!   and bounded LRU cache release on close.

use std::collections::VecDeque;

// ============================================================================
// K-057 Chart · Extrema-Preserving Downsampling & Hit-Back Mapping
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartSample {
    pub original_index: usize,
    pub x: f64,
    /// `None` represents an explicit data gap / missing telemetry interval (never bridged across!).
    pub y: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPlottedVertex {
    pub original_index: usize,
    pub x: f64,
    pub y: f64,
    /// Starts a new disconnected polyline segment after a `None` gap.
    pub segment_id: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartSummaryTable {
    pub visible_range: (usize, usize),
    pub finite_count: usize,
    pub gap_count: usize,
    pub min_sample: Option<(usize, f64)>,
    pub max_sample: Option<(usize, f64)>,
    pub active_sample: Option<(usize, f64, Option<f64>)>,
}

#[derive(Clone, Debug)]
pub struct ChartSeriesModel {
    samples: Vec<ChartSample>,
    zoom_range: (usize, usize),
    active_index: usize,
}

impl ChartSeriesModel {
    /// Deterministic 10,000-sample benchmark series with isolated single-sample spike (`+987.5` at
    /// `3141`), isolated negative dip (`-742.25` at `7207`), `None` gap (`5000..5025`), and negative
    /// baseline segment (`8000..9000`).
    pub fn sample_dense_10k_with_outliers_and_gaps() -> Self {
        let n = 10_000;
        let mut samples = Vec::with_capacity(n);
        for i in 0..n {
            let x = i as f64;
            let y = if (5000..5025).contains(&i) {
                None
            } else if i == 3141 {
                Some(987.5)
            } else if i == 7207 {
                Some(-742.25)
            } else {
                let wave = ((i as f64) * 0.017).sin() * 42.0 + ((i as f64) * 0.003).cos() * 18.0;
                let offset = if (8000..9000).contains(&i) {
                    -120.0
                } else {
                    25.0
                };
                Some(wave + offset)
            };
            samples.push(ChartSample {
                original_index: i,
                x,
                y,
            });
        }
        Self {
            samples,
            zoom_range: (0, n),
            active_index: 3141,
        }
    }

    pub fn samples(&self) -> &[ChartSample] {
        &self.samples
    }

    pub const fn zoom_range(&self) -> (usize, usize) {
        self.zoom_range
    }

    pub const fn active_index(&self) -> usize {
        self.active_index
    }

    pub fn set_zoom_range(&mut self, start: usize, end: usize) {
        let len = self.samples.len().max(1);
        let s = start.min(len - 1);
        let e = end.clamp(s + 1, len);
        self.zoom_range = (s, e);
        self.active_index = self.active_index.clamp(s, e - 1);
    }

    pub fn step_keyboard_cursor(&mut self, delta: isize) -> ChartSample {
        let (s, e) = self.zoom_range;
        let next =
            (self.active_index as isize + delta).clamp(s as isize, (e - 1) as isize) as usize;
        self.active_index = next;
        self.samples[next]
    }

    /// Naive uniform stride sampling (used ONLY as a negative comparison baseline in `X1` to
    /// demonstrate why naive stride sampling drops isolated spikes & valleys!).
    pub fn downsample_naive_stride(&self, max_buckets: usize) -> Vec<ChartPlottedVertex> {
        let (s, e) = self.zoom_range;
        let slice = &self.samples[s..e];
        let stride = (slice.len() / max_buckets.max(1)).max(1);
        let mut out = Vec::new();
        let mut seg = 0usize;
        let mut in_gap = true;
        for idx in (0..slice.len()).step_by(stride) {
            let smp = slice[idx];
            if let Some(y) = smp.y.filter(|v| v.is_finite()) {
                if in_gap {
                    seg += 1;
                    in_gap = false;
                }
                out.push(ChartPlottedVertex {
                    original_index: smp.original_index,
                    x: smp.x,
                    y,
                    segment_id: seg,
                });
            } else {
                in_gap = true;
            }
        }
        out
    }

    /// Production extrema-preserving 4-point (`first`, `min`, `max`, `last` in chronological order)
    /// bucket downsampler: guarantees 100% peak & valley preservation, breaks cleanly across `None`
    /// gaps, and keeps exact `original_index` on every vertex!
    pub fn downsample_extrema_preserving(&self, target_buckets: usize) -> Vec<ChartPlottedVertex> {
        let (s, e) = self.zoom_range;
        let slice = &self.samples[s..e];
        let buckets = target_buckets.max(1);
        let bucket_len = slice.len().div_ceil(buckets).max(1);

        let mut out = Vec::with_capacity(buckets * 4);
        let mut seg = 0usize;
        let mut prev_was_gap = true;

        for chunk in slice.chunks(bucket_len) {
            // Split chunk on `None` gaps so we NEVER connect across a gap inside a bucket!
            let mut sub_start = 0usize;
            while sub_start < chunk.len() {
                if chunk[sub_start].y.filter(|v| v.is_finite()).is_none() {
                    prev_was_gap = true;
                    sub_start += 1;
                    continue;
                }
                let mut sub_end = sub_start + 1;
                while sub_end < chunk.len() && chunk[sub_end].y.filter(|v| v.is_finite()).is_some()
                {
                    sub_end += 1;
                }
                if prev_was_gap {
                    seg += 1;
                    prev_was_gap = false;
                }
                let run = &chunk[sub_start..sub_end];
                let first = run[0];
                let last = run[run.len() - 1];
                let mut min_s = first;
                let mut max_s = first;
                for &pt in run {
                    let y = pt.y.unwrap();
                    if y < min_s.y.unwrap() {
                        min_s = pt;
                    }
                    if y > max_s.y.unwrap() {
                        max_s = pt;
                    }
                }
                let mut candidates = [first, min_s, max_s, last];
                candidates.sort_by_key(|c| c.original_index);
                let mut last_pushed: Option<usize> = None;
                for c in candidates {
                    if last_pushed != Some(c.original_index) {
                        out.push(ChartPlottedVertex {
                            original_index: c.original_index,
                            x: c.x,
                            y: c.y.unwrap(),
                            segment_id: seg,
                        });
                        last_pushed = Some(c.original_index);
                    }
                }
                sub_start = sub_end;
            }
        }
        out
    }

    /// Maps a normalized screen point `(norm_x, norm_y)` in `[0..1] × [0..1]` back to the nearest
    /// plotted vertex's **exact `original_index`** in `self.samples`.
    pub fn hit_back_original_index(
        &self,
        plotted: &[ChartPlottedVertex],
        norm_x: f64,
        norm_y: f64,
        y_bounds: (f64, f64),
    ) -> Option<ChartSample> {
        if plotted.is_empty() {
            return None;
        }
        let (s, e) = self.zoom_range;
        let x_min = self.samples[s].x;
        let x_span = (self.samples[e - 1].x - x_min).max(1e-9);
        let y_span = (y_bounds.1 - y_bounds.0).max(1e-9);

        let mut best: Option<(f64, usize)> = None;
        for v in plotted {
            let vx = (v.x - x_min) / x_span;
            let vy = 1.0 - ((v.y - y_bounds.0) / y_span);
            let d2 = (vx - norm_x).powi(2) + (vy - norm_y).powi(2);
            if best.is_none_or(|(b, _)| d2 < b) {
                best = Some((d2, v.original_index));
            }
        }
        best.map(|(_, idx)| self.samples[idx])
    }

    pub fn accessible_summary(&self) -> ChartSummaryTable {
        let (s, e) = self.zoom_range;
        let mut finite_count = 0usize;
        let mut gap_count = 0usize;
        let mut min_sample: Option<(usize, f64)> = None;
        let mut max_sample: Option<(usize, f64)> = None;
        for smp in &self.samples[s..e] {
            if let Some(y) = smp.y.filter(|v| v.is_finite()) {
                finite_count += 1;
                if min_sample.is_none_or(|(_, my)| y < my) {
                    min_sample = Some((smp.original_index, y));
                }
                if max_sample.is_none_or(|(_, my)| y > my) {
                    max_sample = Some((smp.original_index, y));
                }
            } else {
                gap_count += 1;
            }
        }
        let act = self
            .samples
            .get(self.active_index)
            .map(|a| (a.original_index, a.x, a.y));
        ChartSummaryTable {
            visible_range: (s, e),
            finite_count,
            gap_count,
            min_sample,
            max_sample,
            active_sample: act,
        }
    }
}

// ============================================================================
// K-060 MathView · Formula Layout AST & Per-Expression Local Degradation
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathErrorKind {
    EmptyExpression,
    ExceedsMaxLength { len: usize, max: usize },
    ExceedsMaxNesting { max_depth: usize },
    UnbalancedBraces,
    UnknownCommand(String),
    MissingCommandArgument(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathAst {
    Text(String),
    Symbol(String),
    Fraction {
        numer: Box<MathAst>,
        denom: Box<MathAst>,
    },
    Sqrt(Box<MathAst>),
    SupSub {
        base: Box<MathAst>,
        sup: Option<Box<MathAst>>,
        sub: Option<Box<MathAst>>,
    },
    Row(Vec<MathAst>),
}

impl MathAst {
    /// Renders an accessible / plain-Unicode math projection alongside visual layout boxes.
    pub fn display_unicode(&self) -> String {
        match self {
            Self::Text(t) | Self::Symbol(t) => t.clone(),
            Self::Fraction { numer, denom } => {
                format!(
                    "({}) / ({})",
                    numer.display_unicode(),
                    denom.display_unicode()
                )
            }
            Self::Sqrt(inner) => format!("√({})", inner.display_unicode()),
            Self::SupSub { base, sup, sub } => {
                let mut s = base.display_unicode();
                if let Some(b) = sub {
                    s.push('_');
                    s.push_str(&b.display_unicode());
                }
                if let Some(p) = sup {
                    s.push('^');
                    s.push_str(&p.display_unicode());
                }
                s
            }
            Self::Row(items) => items
                .iter()
                .map(Self::display_unicode)
                .collect::<Vec<_>>()
                .join(""),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MathEvalOutcome {
    Valid {
        block_mode: bool,
        raw_source: String,
        ast: MathAst,
        rendered_preview: String,
    },
    /// Local degradation: displays error indicator + keeps 100% copyable `raw_source` without
    /// blocking any sibling formulas or prose on the same page!
    FallbackError {
        block_mode: bool,
        raw_source: String,
        error: MathErrorKind,
    },
}

impl MathEvalOutcome {
    pub fn copyable_source(&self) -> &str {
        match self {
            Self::Valid { raw_source, .. } | Self::FallbackError { raw_source, .. } => raw_source,
        }
    }
}

pub const MAX_MATH_SOURCE_CHARS: usize = 2048;
pub const MAX_MATH_NESTING_DEPTH: usize = 20;

pub fn parse_math_expression(raw: &str, block_mode: bool) -> MathEvalOutcome {
    let raw_owned = raw.to_owned();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return MathEvalOutcome::FallbackError {
            block_mode,
            raw_source: raw_owned,
            error: MathErrorKind::EmptyExpression,
        };
    }
    if trimmed.chars().count() > MAX_MATH_SOURCE_CHARS {
        return MathEvalOutcome::FallbackError {
            block_mode,
            raw_source: raw_owned,
            error: MathErrorKind::ExceedsMaxLength {
                len: trimmed.chars().count(),
                max: MAX_MATH_SOURCE_CHARS,
            },
        };
    }

    let chars: Vec<char> = trimmed.chars().collect();
    // Pre-check brace balance & nesting depth:
    let mut depth = 0isize;
    for &ch in &chars {
        if ch == '{' {
            depth += 1;
            if depth as usize > MAX_MATH_NESTING_DEPTH {
                return MathEvalOutcome::FallbackError {
                    block_mode,
                    raw_source: raw_owned,
                    error: MathErrorKind::ExceedsMaxNesting {
                        max_depth: MAX_MATH_NESTING_DEPTH,
                    },
                };
            }
        } else if ch == '}' {
            depth -= 1;
            if depth < 0 {
                return MathEvalOutcome::FallbackError {
                    block_mode,
                    raw_source: raw_owned,
                    error: MathErrorKind::UnbalancedBraces,
                };
            }
        }
    }
    if depth != 0 {
        return MathEvalOutcome::FallbackError {
            block_mode,
            raw_source: raw_owned,
            error: MathErrorKind::UnbalancedBraces,
        };
    }

    fn parse_group(chars: &[char], pos: &mut usize) -> Result<MathAst, MathErrorKind> {
        while *pos < chars.len() && chars[*pos].is_whitespace() {
            *pos += 1;
        }
        if *pos >= chars.len() {
            return Err(MathErrorKind::EmptyExpression);
        }
        if chars[*pos] == '{' {
            *pos += 1;
            let start = *pos;
            let mut d = 1usize;
            while *pos < chars.len() && d > 0 {
                if chars[*pos] == '{' {
                    d += 1;
                } else if chars[*pos] == '}' {
                    d -= 1;
                }
                *pos += 1;
            }
            let inner = &chars[start..(*pos - 1)];
            let mut sub_pos = 0usize;
            parse_seq(inner, &mut sub_pos)
        } else {
            let ch = chars[*pos];
            *pos += 1;
            Ok(MathAst::Text(ch.to_string()))
        }
    }

    fn parse_atom(chars: &[char], pos: &mut usize) -> Result<Option<MathAst>, MathErrorKind> {
        while *pos < chars.len() && chars[*pos].is_whitespace() {
            *pos += 1;
        }
        if *pos >= chars.len() {
            return Ok(None);
        }
        let ch = chars[*pos];
        if ch == '\\' {
            *pos += 1;
            let start = *pos;
            while *pos < chars.len() && chars[*pos].is_ascii_alphabetic() {
                *pos += 1;
            }
            let cmd: String = chars[start..*pos].iter().collect();
            match cmd.as_str() {
                "frac" => {
                    let numer = parse_group(chars, pos)
                        .map_err(|_| MathErrorKind::MissingCommandArgument("\\frac"))?;
                    let denom = parse_group(chars, pos)
                        .map_err(|_| MathErrorKind::MissingCommandArgument("\\frac"))?;
                    Ok(Some(MathAst::Fraction {
                        numer: Box::new(numer),
                        denom: Box::new(denom),
                    }))
                }
                "sqrt" => {
                    let inner = parse_group(chars, pos)
                        .map_err(|_| MathErrorKind::MissingCommandArgument("\\sqrt"))?;
                    Ok(Some(MathAst::Sqrt(Box::new(inner))))
                }
                "alpha" => Ok(Some(MathAst::Symbol("α".to_owned()))),
                "beta" => Ok(Some(MathAst::Symbol("β".to_owned()))),
                "gamma" => Ok(Some(MathAst::Symbol("γ".to_owned()))),
                "delta" => Ok(Some(MathAst::Symbol("δ".to_owned()))),
                "sigma" => Ok(Some(MathAst::Symbol("σ".to_owned()))),
                "omega" => Ok(Some(MathAst::Symbol("ω".to_owned()))),
                "pi" => Ok(Some(MathAst::Symbol("π".to_owned()))),
                "sum" => Ok(Some(MathAst::Symbol("∑".to_owned()))),
                "int" => Ok(Some(MathAst::Symbol("∫".to_owned()))),
                "pm" => Ok(Some(MathAst::Symbol("±".to_owned()))),
                "cdot" => Ok(Some(MathAst::Symbol("·".to_owned()))),
                "leq" => Ok(Some(MathAst::Symbol("≤".to_owned()))),
                "geq" => Ok(Some(MathAst::Symbol("≥".to_owned()))),
                "neq" => Ok(Some(MathAst::Symbol("≠".to_owned()))),
                "infty" => Ok(Some(MathAst::Symbol("∞".to_owned()))),
                _ => Err(MathErrorKind::UnknownCommand(format!("\\{cmd}"))),
            }
        } else if ch == '{' {
            parse_group(chars, pos).map(Some)
        } else {
            *pos += 1;
            Ok(Some(MathAst::Text(ch.to_string())))
        }
    }

    fn parse_seq(chars: &[char], pos: &mut usize) -> Result<MathAst, MathErrorKind> {
        let mut items = Vec::new();
        while let Some(mut atom) = parse_atom(chars, pos)? {
            let mut sup: Option<Box<MathAst>> = None;
            let mut sub: Option<Box<MathAst>> = None;
            loop {
                while *pos < chars.len() && chars[*pos].is_whitespace() {
                    *pos += 1;
                }
                if *pos < chars.len() && chars[*pos] == '^' {
                    *pos += 1;
                    sup = Some(Box::new(parse_group(chars, pos)?));
                } else if *pos < chars.len() && chars[*pos] == '_' {
                    *pos += 1;
                    sub = Some(Box::new(parse_group(chars, pos)?));
                } else {
                    break;
                }
            }
            if sup.is_some() || sub.is_some() {
                atom = MathAst::SupSub {
                    base: Box::new(atom),
                    sup,
                    sub,
                };
            }
            items.push(atom);
        }
        Ok(if items.len() == 1 {
            items.pop().unwrap()
        } else {
            MathAst::Row(items)
        })
    }

    let mut pos = 0usize;
    match parse_seq(&chars, &mut pos) {
        Ok(ast) => {
            let preview = ast.display_unicode();
            MathEvalOutcome::Valid {
                block_mode,
                raw_source: raw_owned,
                ast,
                rendered_preview: preview,
            }
        }
        Err(error) => MathEvalOutcome::FallbackError {
            block_mode,
            raw_source: raw_owned,
            error,
        },
    }
}

// ============================================================================
// K-061 ImageViewer · Memory Caps, Async Switch Cancel & Bounded LRU Cache
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFitMode {
    FitToWindow,
    Original1To1,
    CustomZoom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageAssetMeta {
    pub id: String,
    pub width_px: u32,
    pub height_px: u32,
    pub rgba_bytes: u64,
}

impl ImageAssetMeta {
    pub fn new(id: impl Into<String>, width_px: u32, height_px: u32) -> Self {
        let rgba_bytes = (width_px as u64)
            .saturating_mul(height_px as u64)
            .saturating_mul(4);
        Self {
            id: id.into(),
            width_px,
            height_px,
            rgba_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageRejectError {
    DimensionsExceeded {
        width: u32,
        height: u32,
        max_side: u32,
    },
    DecodedBytesExceeded {
        bytes: u64,
        max_bytes: u64,
    },
    CorruptImageData(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLoadTicket {
    pub epoch: u64,
    pub image_id: String,
}

#[derive(Clone, Debug)]
pub struct ImageViewerModel {
    max_side_px: u32,
    max_single_bytes: u64,
    max_cache_bytes: u64,
    fit_mode: ImageFitMode,
    zoom: f64,
    pan: (f64, f64),
    request_epoch: u64,
    in_flight: Option<ImageLoadTicket>,
    active_image: Option<ImageAssetMeta>,
    last_error: Option<ImageRejectError>,
    lru_cache: VecDeque<ImageAssetMeta>,
    cached_bytes: u64,
}

impl Default for ImageViewerModel {
    fn default() -> Self {
        Self::new(8192, 64 * 1024 * 1024, 128 * 1024 * 1024)
    }
}

impl ImageViewerModel {
    pub fn new(max_side_px: u32, max_single_bytes: u64, max_cache_bytes: u64) -> Self {
        Self {
            max_side_px,
            max_single_bytes,
            max_cache_bytes,
            fit_mode: ImageFitMode::FitToWindow,
            zoom: 1.0,
            pan: (0.0, 0.0),
            request_epoch: 0,
            in_flight: None,
            active_image: None,
            last_error: None,
            lru_cache: VecDeque::new(),
            cached_bytes: 0,
        }
    }

    pub const fn fit_mode(&self) -> ImageFitMode {
        self.fit_mode
    }

    pub const fn zoom(&self) -> f64 {
        self.zoom
    }

    pub const fn pan(&self) -> (f64, f64) {
        self.pan
    }

    pub fn active_image(&self) -> Option<&ImageAssetMeta> {
        self.active_image.as_ref()
    }

    pub fn last_error(&self) -> Option<&ImageRejectError> {
        self.last_error.as_ref()
    }

    pub const fn cached_bytes(&self) -> u64 {
        self.cached_bytes
    }

    pub fn cached_count(&self) -> usize {
        self.lru_cache.len()
    }

    /// Starts loading `image_id`, immediately cancelling any older in-flight request!
    pub fn begin_load(&mut self, image_id: impl Into<String>) -> ImageLoadTicket {
        self.request_epoch += 1;
        let id = image_id.into();
        self.last_error = None;
        if let Some(hit) = self.lru_cache.iter().find(|m| m.id == id).cloned() {
            self.in_flight = None;
            self.active_image = Some(hit);
            self.fit_mode = ImageFitMode::FitToWindow;
            self.pan = (0.0, 0.0);
        } else {
            let ticket = ImageLoadTicket {
                epoch: self.request_epoch,
                image_id: id.clone(),
            };
            self.in_flight = Some(ticket.clone());
            return ticket;
        }
        ImageLoadTicket {
            epoch: self.request_epoch,
            image_id: id,
        }
    }

    /// Resolves an async decode. Returns `Ok(false)` (stale / cancelled!) if `ticket` does not
    /// match the current active request — NEVER overwriting `B` with a late `A` callback and NEVER
    /// inserting cancelled `A` into the bounded cache!
    pub fn complete_load(
        &mut self,
        ticket: &ImageLoadTicket,
        result: Result<ImageAssetMeta, String>,
    ) -> Result<bool, ImageRejectError> {
        let Some(ref cur) = self.in_flight else {
            return Ok(false);
        };
        if cur != ticket {
            return Ok(false);
        }
        self.in_flight = None;

        let meta = match result {
            Ok(m) => m,
            Err(msg) => {
                let err = ImageRejectError::CorruptImageData(msg);
                self.active_image = None;
                self.last_error = Some(err.clone());
                return Err(err);
            }
        };

        if meta.width_px > self.max_side_px || meta.height_px > self.max_side_px {
            let err = ImageRejectError::DimensionsExceeded {
                width: meta.width_px,
                height: meta.height_px,
                max_side: self.max_side_px,
            };
            self.active_image = None;
            self.last_error = Some(err.clone());
            return Err(err);
        }
        if meta.rgba_bytes > self.max_single_bytes {
            let err = ImageRejectError::DecodedBytesExceeded {
                bytes: meta.rgba_bytes,
                max_bytes: self.max_single_bytes,
            };
            self.active_image = None;
            self.last_error = Some(err.clone());
            return Err(err);
        }

        // Insert into bounded LRU cache, evicting oldest entries first:
        while self.cached_bytes.saturating_add(meta.rgba_bytes) > self.max_cache_bytes {
            let Some(evicted) = self.lru_cache.pop_front() else {
                break;
            };
            self.cached_bytes = self.cached_bytes.saturating_sub(evicted.rgba_bytes);
        }
        if meta.rgba_bytes <= self.max_cache_bytes {
            self.cached_bytes = self.cached_bytes.saturating_add(meta.rgba_bytes);
            self.lru_cache.push_back(meta.clone());
        }

        self.active_image = Some(meta);
        self.fit_mode = ImageFitMode::FitToWindow;
        self.zoom = 1.0;
        self.pan = (0.0, 0.0);
        self.last_error = None;
        Ok(true)
    }

    pub fn set_fit_to_window(&mut self, viewport: (f64, f64)) {
        self.fit_mode = ImageFitMode::FitToWindow;
        self.pan = (0.0, 0.0);
        if let Some(ref img) = self.active_image {
            let sx = viewport.0.max(1.0) / (img.width_px.max(1) as f64);
            let sy = viewport.1.max(1.0) / (img.height_px.max(1) as f64);
            self.zoom = sx.min(sy).clamp(0.05, 16.0);
        } else {
            self.zoom = 1.0;
        }
    }

    pub fn set_original_1_to_1(&mut self) {
        self.fit_mode = ImageFitMode::Original1To1;
        self.zoom = 1.0;
        self.pan = (0.0, 0.0);
    }

    pub fn zoom_by(&mut self, factor: f64) {
        self.fit_mode = ImageFitMode::CustomZoom;
        self.zoom = (self.zoom * factor).clamp(0.05, 16.0);
    }

    pub fn pan_by(&mut self, dx: f64, dy: f64) {
        self.pan = (self.pan.0 + dx, self.pan.1 + dy);
    }

    /// Cancels in-flight loads and releases 100% of cached decoded image memory on page/viewer close.
    pub fn close_and_release_cache(&mut self) {
        self.request_epoch += 1;
        self.in_flight = None;
        self.active_image = None;
        self.lru_cache.clear();
        self.cached_bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x1_chart_preserves_isolated_peaks_and_valleys_breaks_gaps_and_hits_back_original_index() {
        let mut chart = ChartSeriesModel::sample_dense_10k_with_outliers_and_gaps();
        let naive = chart.downsample_naive_stride(64);
        let extrema = chart.downsample_extrema_preserving(64);

        // Naive 64-bucket stride misses isolated spike 3141 (+987.5) and dip 7207 (-742.25):
        assert!(!naive.iter().any(|v| v.original_index == 3141));
        assert!(!naive.iter().any(|v| v.original_index == 7207));

        // Extrema-preserving 4-point downsampler keeps BOTH 3141 and 7207 AND splits segments across gap 5000..5025!
        let spike_v = extrema.iter().find(|v| v.original_index == 3141).unwrap();
        let dip_v = extrema.iter().find(|v| v.original_index == 7207).unwrap();
        assert_eq!(spike_v.y, 987.5);
        assert_eq!(dip_v.y, -742.25);
        assert_ne!(spike_v.segment_id, dip_v.segment_id);

        // Hit-back near spike normalized coordinates maps back to exact original sample 3141:
        let hit = chart
            .hit_back_original_index(&extrema, 3141.0 / 9999.0, 0.0, (-742.25, 987.5))
            .unwrap();
        assert_eq!(hit.original_index, 3141);

        let summary = chart.accessible_summary();
        assert_eq!(summary.gap_count, 25);
        assert_eq!(summary.max_sample, Some((3141, 987.5)));
        assert_eq!(summary.min_sample, Some((7207, -742.25)));
        assert_eq!(chart.step_keyboard_cursor(1).original_index, 3142);
    }

    #[test]
    fn x1_math_view_degrades_malformed_and_overlong_formulas_locally_preserving_source_and_siblings(
    ) {
        let page = [
            parse_math_expression(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}", true),
            parse_math_expression(r"\unknownMacro{x + 1}", false),
            parse_math_expression(r"\frac{1 + \alpha}{2", true),
            parse_math_expression(&"x+".repeat(1500), true),
            parse_math_expression(r"\sum_{i=1}^{n} x_i^2 \leq \infty", false),
        ];

        assert!(matches!(page[0], MathEvalOutcome::Valid { .. }));
        assert!(matches!(
            page[1],
            MathEvalOutcome::FallbackError {
                error: MathErrorKind::UnknownCommand(_),
                ..
            }
        ));
        assert_eq!(page[1].copyable_source(), r"\unknownMacro{x + 1}");
        assert!(matches!(
            page[2],
            MathEvalOutcome::FallbackError {
                error: MathErrorKind::UnbalancedBraces,
                ..
            }
        ));
        assert!(matches!(
            page[3],
            MathEvalOutcome::FallbackError {
                error: MathErrorKind::ExceedsMaxLength { .. },
                ..
            }
        ));
        // Sibling formula after 3 consecutive errors still parses and renders cleanly!
        assert!(matches!(page[4], MathEvalOutcome::Valid { .. }));
    }

    #[test]
    fn x1_image_viewer_enforces_caps_discards_late_switched_callback_and_releases_bounded_cache() {
        let mut viewer = ImageViewerModel::new(4096, 32 * 1024 * 1024, 48 * 1024 * 1024);

        // Start slow load A, then switch to B before A finishes:
        let ticket_a = viewer.begin_load("photo-a-slow");
        let ticket_b = viewer.begin_load("photo-b-active");
        assert_eq!(
            viewer.complete_load(
                &ticket_b,
                Ok(ImageAssetMeta::new("photo-b-active", 1600, 1200))
            ),
            Ok(true)
        );
        // Late callback from A must return Ok(false) and NEVER overwrite B or pollute cache!
        assert_eq!(
            viewer.complete_load(
                &ticket_a,
                Ok(ImageAssetMeta::new("photo-a-slow", 2000, 2000))
            ),
            Ok(false)
        );
        assert_eq!(
            viewer.active_image().map(|m| m.id.as_str()),
            Some("photo-b-active")
        );
        assert_eq!(viewer.cached_count(), 1);

        // Oversized image (> 4096 side) rejected with explicit error placeholder:
        let ticket_huge = viewer.begin_load("gigapixel");
        assert!(matches!(
            viewer.complete_load(
                &ticket_huge,
                Ok(ImageAssetMeta::new("gigapixel", 12000, 9000))
            ),
            Err(ImageRejectError::DimensionsExceeded { .. })
        ));

        // Close viewer -> bounded cache drops to 0 bytes:
        viewer.close_and_release_cache();
        assert_eq!(viewer.cached_bytes(), 0);
        assert_eq!(viewer.cached_count(), 0);
    }
}
