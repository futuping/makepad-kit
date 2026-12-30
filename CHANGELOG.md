# Changelog

All notable changes to `makepad-kit` are documented in this file.

> **Distribution Status**: Workspace crates currently remain at `version = "0.0.1"` with `publish = false` (not yet published to `crates.io`). External applications consume `makepad-kit` via a local workspace `path` or an exact pinned Git `rev`. See [docs/migration.md](docs/migration.md) and [docs/release-audit.md](docs/release-audit.md).

## [Unreleased · v0.5 + Q + X1–X3 + R1/R2 Release-Readiness Baseline]

### Added
- **v0.5 Adaptive, Pickers & Content Input (`D1`–`D4`, `K-049`..`K-056`)**:
  - `adaptive` feature: `KitDrawer` (`KitDrawerLeft`, `KitDrawerBottom` with `Docked` ↔ `Modal` live-draft preservation, single scrim `sweep_lock`, `SafeAreaInsets`, and inner-scroll-safe swipe dismiss) and `KitNavigationStack` (identity-based scroll anchor `R812` & selection restoration, deep-link recovery, and anti-double-pop).
  - `pickers` feature: `KitDatePicker` / `KitDateRangePicker` (leap-year & month-end clamp, week-start, timezone-free `CalendarDate`), `KitTimePicker` / `KitTimePicker12h` (`00:00`/`12:00`/`23:59` 12h/24h roundtrip & 15-min end-of-day policy), `KitColorPicker` (alpha=0 RGB preservation, preview vs single commit, `Escape` rollback), and `KitTagInput` (CJK IME comma/backspace guard, stable ID vs label, paste dedup & max-tag policy).
  - `feedback` & `dropzone` additions: `KitSkeleton` (`KitSkeletonCircle`, `KitSkeletonText`, `KitSkeletonRegion` with `reserved_height` `0.0px` layout shift, `120ms` anti-flash delay, parent-only `States::BUSY`, and `reduced_motion` frame halt) and `KitFileDrop` (shared drag-and-drop & keyboard/button `FileIntakeIntent`, direct-slot nested drop single-claim isolation, per-file rejection reasons, and cancel-safe accepted list).
  - End-to-end **Adaptive Workspace** Block (`#adaptive-workspace` & `examples/adaptive_workspace.rs`), completing all **56 / 56** planned components and **5** interactive Blocks (`63` Web portal pages), plus the per-platform & mobile boundary matrix in [docs/compatibility.md](docs/compatibility.md).
- **Candidate Experiments (`X1`–`X3`, `K-057`..`K-064`)**:
  - Opt-in `candidates` feature (default OFF; `0` candidate symbols in default consumers) delivering isolated models, GPU experiment widgets, `2.0×`/`1.25×` native scenarios, and [docs/candidates.md](docs/candidates.md) disposition decisions for `Chart`, `CodeEditor`, `RichTextEditor`, `MathView`, `ImageViewer`, `EdgeEditor`, `TreeSelect`, and `Kanban`.
- **Visual, Fractional-DPI & Release Readiness (`Q`, `R1`, `R2`)**:
  - Offline SHA-256 locks for both frozen Button suites (`shadcn-base` and `shadcn-captions`) in `tests/visual/test_compare.py`, plus `resident_dual_window.rs` / `resident_audit_q.py` auditing `:focus-visible` `3px` outer halos, `1.25×` hairlines, popup `shadow-md`, `320px` translated layouts, and resident dual-window overlay isolation.
  - Two standalone external consumer workspaces with independent `Cargo.lock` files (`tests/consumers/lite-settings` and `tests/consumers/studio-workspace`), [docs/release-audit.md](docs/release-audit.md), [docs/migration.md](docs/migration.md), and [CONTRIBUTING.md](CONTRIBUTING.md).

### Fixed
- **Multi-window overlay `sweep_lock` & `Escape` isolation (`Q`)**: `pass_id_for_area` now walks `DrawList::codeflow_parent_id` so `Overlay` sub-drawlists (`KitHost`, `KitDialog`, `KitDrawer`) resolve their owning window `DrawPassId` accurately, and `KitDialog` / `KitDrawer` verify `navigation::window_receives_keys` before consuming `Escape`.
- **Layered `Escape` inside modal `KitDrawer` / `KitDialog` (`D4`, `R2`)**: `has_composing_or_dragging_in` yields `Escape` to open `DatePicker`/`TimePicker`/`ColorPicker` popups, active `InlineRename`/`ShortcutRecorder` sessions, and active `SplitPane` drags, `DataGrid` cell edits, or `NodeGraph` transactions before closing the enclosing modal.
- **Portal `Cmd+K` 5-tier search relevance ranking (`R2`)**: `rank_search_pages` prioritizes exact title/slug/compact-PascalCase/`Kit*` identity matches above substring matches in Block descriptions so every one of all 63 pages (including tail components such as `FileDrop`, `Select`, `Switch`, `TreeView`, and `VirtualList`) ranks first.
- **Responsive narrow Web portal (`320px` / `390px`, `D4`)**: `apply_responsive_chrome` collapses top-bar chrome below `560px` and clamps `center_column` (`272..704px`) so `Menu`, search modal, and `Copy DSL` remain unclipped.

## [v0.4 Milestone · `7de714c`] — Graph Studio, Inspector & MarkdownView (`K-041`..`K-048`)
- Added experimental `graph` feature (`KitCanvasViewport`, `KitNodeGraph`, `KitMiniMap`, `KitGraphControls`) built on power-of-two locally rebased `RebasedCanvasCamera` (`<= 1/16 lpx` GPU drift at `±10^9`), dual spatial grid index, and 3-tier LOD (`1k/3k` & `10k/30k` 5-round Release Metal benchmarks).
- Added `KitInlineRename` (`workbench`), `KitPropertyGrid` & `KitInspectorPanel` (`inspector`), `KitMarkdownView` (`rich-text`), and the **Graph Studio** Block (`#graph-studio`) with mouse+keyboard and 100% pure-keyboard step-by-step undo byte parity.

## [v0.3 Milestone · `22f0349`] — Data Workbench, Virtualization & Dock (`K-027`..`K-040`)
- Added `workbench` (`CommandRegistry`, `KitToolbar`, `KitTabs`, `KitSidebar`, `KitSplitPane`, `KitCommandPalette`, `KitShortcutRecorder`, `KitBreadcrumb`), `data` (`KitVirtualList`, `KitTreeView`, `KitTable`, `KitDataGrid`, `KitPagination`), `KitEmptyState` (`feedback`), and `dock` (`KitDockLayout` `schema: 1` JSON persistence & 6-stage degraded recovery).
- Added **Data Workbench** Block (`#data-workbench`), dual-window `examples/workbench.rs`, `10,000`-option virtualized `KitComboBox` windowing, and 5-round Release Metal `10,000 × 12` benchmarks (`DrawPass` P95 `<= 8.34 ms`).

## [v0.2 Milestone · `0797e4a`] — Advanced Forms, Overlays & Feedback (`K-013`..`K-026`)
- Added `forms` (`KitTextArea`, `KitPasswordInput`, `KitNumberInput`, `KitRadioGroup`, `KitSlider`, `KitSearchInput`, `KitComboBox`, `KitForm`), `overlays` (`KitPopover`, `KitContextMenu`), `feedback` (`KitToast`, `KitAlert`, `KitBadge`, `KitProgress`), and the **Create Project** Block (`#create-project`) plus portal hash/TOC routing.

## [v0.1 Milestone · `0492647` / `26af2ed` / `ad5fe82`] — Resident Foundation & Unified Web Portal (`K-001`..`K-012`)
- Delivered 12 resident controls (`KitLabel`, `KitIcon`, `KitDivider`, `KitButton`, `KitIconButton`, `KitTextInput`, `KitCheckBox`, `KitSwitch`, `KitField`, `KitSelect`, `KitTooltip`, `KitDialog`) + per-window `KitHost`, frozen M0 Button parity (`99.693%` / `99.738%`), subpixel CJK/Latin drag selection (`Web p95 < 3 ms`), single-threaded WebGL2 portal (`makepad-kit-web` & `makepad-kit-settings`), and permanent retirement of the legacy desktop gallery (`26af2ed`).
