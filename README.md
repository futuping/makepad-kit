# Makepad Kit

A community UI kit for [Makepad](https://github.com/makepad/makepad), written in Rust. Building on the M0 Button baseline and **v0.1**'s 12 resident controls (`KitLabel`, `KitIcon`, `KitDivider`, `KitButton`, `KitIconButton`, `KitTextInput`, `KitCheckBox`, `KitSwitch`, `KitField`, `KitSelect`, `KitTooltip`, `KitDialog`) plus per-window `KitHost`, **v0.2** delivers 14 optional feature-gated controls across `forms` (`KitTextArea`, `KitPasswordInput`, `KitNumberInput`, `KitRadioGroup`, `KitSlider`, `KitSearchInput`, `KitComboBox`, `KitForm`), `overlays` (`KitPopover`, `KitContextMenu`), and `feedback` (`KitToast`, `KitAlert`, `KitBadge`, `KitProgress`), and **v0.3** (`B1`..`B6`) adds 7 `workbench` controls (`KitToolbar`, `KitTabs`, `KitSidebar`, `KitSplitPane`, `KitCommandPalette`, `KitShortcutRecorder`, `KitBreadcrumb`), 5 `data` controls (`KitVirtualList`, `KitTreeView`, `KitTable`, `KitDataGrid`, `KitPagination`), `KitEmptyState` (`feedback`), and `KitDockLayout` (`dock`), while **v0.4** (`C1`..`C4`) adds experimental `graph` controls (`KitCanvasViewport`, `KitNodeGraph`, `KitMiniMap`, `KitGraphControls`), `KitInlineRename` (`workbench`), `inspector` controls (`KitPropertyGrid`, `KitInspectorPanel`), `KitMarkdownView` (`rich-text`), and the end-to-end **Graph Studio** Block, and **v0.5** (`D1`..`D4`) adds `adaptive` controls (`KitDrawer`, `KitNavigationStack`), `pickers` (`KitDatePicker`, `KitTimePicker`, `KitColorPicker`, `KitTagInput`), `KitSkeleton` (`feedback`), `KitFileDrop` (`dropzone`), and the end-to-end **Adaptive Workspace** Block, while **v0.6** completes **100% (`66 / 66`) parity with `ui.shadcn.com/docs/components/base/*`** by adding 34 controls (`KitAspectRatio`, `KitButtonGroup`, `KitCard`, `KitCodeBlock`, `KitDirection`, `KitItem`, `KitKbd`, `KitScrollArea`, `KitTypography`, `KitAccordion`, `KitCollapsible`, `KitInputGroup`, `KitInputOtp`, `KitNativeSelect`, `KitQuestionnaire`, `KitToggle`, `KitToggleGroup`, `KitAvatar`, `KitSpinner`, `KitCalendar`, `KitAttachment`, `KitAlertDialog`, `KitDropdownMenu`, `KitHoverCard`, `KitMenubar`, `KitNavigationMenu`, `KitCarousel`, `KitSheet`, `KitChart`, `KitBubble`, `KitMarker`, `KitMessage`, `KitMessageScroller`, `KitTrace`) — **90** GPU-rendered components in total — alongside the [Workspace Settings sample](tests/fixtures/kit-only/examples/settings.rs), [Create Project integration sample](tests/fixtures/kit-only/examples/create_project.rs), [Data Workbench dual-window sample](tests/fixtures/kit-only/examples/workbench.rs), [Graph Studio sample](tests/fixtures/kit-only/examples/graph_studio.rs), [Adaptive Workspace sample](tests/fixtures/kit-only/examples/adaptive_workspace.rs), [Adaptive Controls consumer](tests/fixtures/kit-only/examples/adaptive_controls.rs), [Picker Controls consumer](tests/fixtures/kit-only/examples/picker_controls.rs), [Content Input consumer](tests/fixtures/kit-only/examples/content_input_controls.rs), [Inspector & Markdown consumer](tests/fixtures/kit-only/examples/inspector_controls.rs), [NodeGraph & MiniMap consumer](tests/fixtures/kit-only/examples/node_graph.rs), [Graph Controls consumer](tests/fixtures/kit-only/examples/graph_controls.rs), [Workbench Controls consumer](tests/fixtures/kit-only/examples/workbench_controls.rs), [Data Controls consumer](tests/fixtures/kit-only/examples/data_controls.rs), [Dock Controls consumer](tests/fixtures/kit-only/examples/dock_controls.rs), [Advanced Forms consumer](tests/fixtures/kit-only/examples/advanced_forms.rs), [Advanced Overlays consumer](tests/fixtures/kit-only/examples/advanced_overlays.rs), [Feedback consumer](tests/fixtures/kit-only/examples/feedback.rs), and [compatibility matrix](docs/compatibility.md), with light and dark palettes aligned to [shadcn/ui Base](https://ui.shadcn.com/docs/components/base/button).

[**Live Web Gallery**](https://futuping.github.io/makepad-kit/) · [**Live Settings Demo**](https://futuping.github.io/makepad-kit/settings.html) · [Run the portal locally](#run-the-web-portal) · [Settings sample](tests/fixtures/kit-only/examples/settings.rs) · [Minimal consumer](tests/fixtures/kit-only/src/main.rs) · [Foundation consumer](tests/fixtures/kit-only/examples/foundation.rs) · [Forms consumer](tests/fixtures/kit-only/examples/forms.rs) · [Overlays consumer](tests/fixtures/kit-only/examples/overlays.rs) · [Compatibility](docs/compatibility.md) · [Visual checks](tests/visual/README.md) · [路线与开发交接](HANDOFF.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/portal-dark.png">
  <img alt="Makepad Kit documentation portal showing the interactive Button preview, source and variants" src="docs/portal-light.png" width="100%">
</picture>

## Run the Web portal

The [public portal](https://futuping.github.io/makepad-kit/) is the component showcase. Explore all **90** component pages (covering every official `shadcn/ui Base` control), open search with `Cmd+K` / `Ctrl+K` or `/`, use native browser Find-in-Page (`Cmd+F` / `Ctrl+F`) with pixel-aligned Geist line boxes, drag-select or 1-click copy any code block without line numbers, switch Light/Dark themes, and test the 5 interactive Blocks.

For a local preview, use the locked Nix development shell on Apple Silicon macOS or x86-64 Linux. The project pins [Makepad 15cf31c](https://github.com/makepad/makepad/tree/15cf31c3a0f67f762acf7c382b8322554b6415d3).

```sh
git clone https://github.com/futuping/makepad-kit.git
cd makepad-kit
nix develop --no-update-lock-file --command ./scripts/build-web
nix develop --no-update-lock-file --command python3 -m http.server 8080 --bind 127.0.0.1 --directory target/web-dist
```

Open [the portal](http://127.0.0.1:8080/) or [Settings](http://127.0.0.1:8080/settings.html). With direnv, review `.envrc` and the flake, run `direnv allow .` and use `direnv exec .` for the commands. The single-threaded Wasm build needs no cross-origin isolation headers. Pushes to `main` deploy through [GitHub Pages](.github/workflows/pages.yml).

## Use the components

The [external consumer](tests/fixtures/kit-only) depends only on `makepad-kit`. In a sibling workspace use a path dependency. For a remote dependency, pin the tested Git revision. There is no crates.io release yet.

```toml
[dependencies]
makepad-kit = { path = "../makepad-kit/crates/kit", default-features = false }
# Enable optional v0.2+ families as needed, e.g.:
# makepad-kit = { path = "../makepad-kit/crates/kit", default-features = false, features = ["forms", "overlays", "feedback"] }
```

Expose the Makepad crate at the app root for macro expansion.

```rust
pub use makepad_kit::makepad_widgets;
use makepad_kit::prelude::*;
```

In the app's `AppMain::script_mod`, register the upstream widgets, then the Kit, then your own templates on every pass, and invoke `kit_app_main!(App);` so `cargo-makepad` packages all four Geist / `KitText` font assets for Web and mobile bundles.

```rust
kit_app_main!(App);

fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    makepad_kit::script_mod(vm);
    self::script_mod(vm)
}
```

In `script_mod!`, import `use mod.kit.*` alongside `use mod.prelude.widgets.*`.

```text
// K-001 Label: shared baseline across Latin, CJK fallback and empty strings
KitLabelTitle{text: "Workspace Settings"}
KitLabel{text: "Email address"}
KitLabelMuted{text: "Used for workspace alerts."}
KitLabelCaption{text: "Updated 2m ago"}

// K-002 Icon: decorative by default (hidden from a11y); missing SVGs render a placeholder
KitIcon{draw_icon.svg: mod.kit.icons.settings}
KitIcon{a11y_name: "Sync verified" draw_icon.svg: mod.kit.icons.check}

// K-003 Divider: device-pixel-snapped 1px horizontal, labelled and vertical separators
KitDivider{}
KitDivider{text: "OR"}
KitDividerVertical{}

// K-004 Button & K-005 IconButton: native ButtonRef / ButtonAction + disabled Tab skip
save := KitButton{text: "Save"}
KitButtonSecondary{text: "Later"}
KitButtonOutline{text: "Cancel"}
KitButtonGhost{text: "Close"}
KitButtonDestructive{text: "Delete"}
KitButtonLink{text: "Details"}
add := KitIconButtonOutline{a11y_name: "Add item" draw_icon.svg: mod.kit.icons.plus}

// K-006 TextInput & K-009 Field: IME-safe Enter, selection/undo-preserving write-backs & a11y wiring
email := KitTextInput{a11y_name: "Email" empty_text: "name@example.com"}
slug := KitField{
    label: "Workspace slug"
    placeholder: "acme-design"
    required: true
    description: "Shown in public workspace URLs."
}

// K-007 CheckBox & K-008 Switch: tri-state / Role::Switch semantics & controlled rollback
terms := KitCheckBox{text: "Accept terms"}
all_scopes := KitCheckBox{text: "Select all scopes" indeterminate: true}
backups := KitSwitch{width: Fill text: "Automatic backups" checked: true label_before: true}

// K-010 Select, K-011 Tooltip, K-012 Dialog & per-window KitHost (mount once at end of Window.body)
region := KitSelect{
    a11y_name: "Deployment region"
    option_ids: ["us-east", "gov-locked", "eu-central"]
    options: ["US East", "GovCloud (Unsupported)", "EU Central"]
    disabled_ids: ["gov-locked"]
    selected_id: "us-east"
}
KitTooltip{
    text: "Revealed on hover or keyboard focus"
    placement: KitTooltipSide.Top
    search_btn := KitIconButtonOutline{a11y_name: "Search" draw_icon.svg: mod.kit.icons.search}
}
rollout_dialog := KitDialog{
    title: "Confirm rollout"
    description: "Review target region before applying."
    confirm_text: "Apply"
    cancel_text: "Cancel"
}
host := KitHost{}
```

`KitButton` and `KitIconButton` derive from Makepad’s `ButtonFlat` and preserve its native action API (`self.ui.button(cx, ids!(save)).clicked(actions)`). `KitTextInput` and `KitField` expose `changed(actions)` and `returned(actions)` over `TextInputAction`, guard IME candidate `Enter` from premature submission, and preserve selection and undo history across `set_text` / `sync_external_text` write-backs. `KitCheckBox` and `KitSwitch` expose `changed(actions) -> Option<bool>` over `CheckBoxAction`, report distinct `Role::CheckBox` (`Toggle::{Off, On, Mixed}`) and `Role::Switch` (`Toggle::{Off, On}`) semantics, and support both echo-free programmatic rollback and `controlled: true` value gating. `KitSelect` tracks options by stable `SelectOption::id` across reordering (`changed(actions) -> Option<String>`), blocks disabled options from committing (`set_selected_id` rejects disabled IDs while `restore_selected_id` restores saved grandfathered values without echo actions), clips and scrolls tall option lists inside short viewports, and cancels on `Escape` while restoring trigger focus. `KitTooltip` reveals on pointer hover or keyboard focus with multi-line layout, automatic viewport edge flipping and immediate dismissal when its anchor hides or unmounts, without overwriting the anchor's `a11y_name`. `KitDialog` traps Tab focus on registered `NavStop` controls inside the modal, yields `Escape` to active IME preedit and open `KitSelect` menus before unwinding one modal per `Escape`, restores opener focus regardless of DSL declaration order, and prevents backdrop click-through. All runtime flags survive `cx.request_style_reload()` theme switches. Mount `KitHost{}` once as the last child of each `Window`'s `body` to host the window's single popup-menu layer and single tooltip layer. Kit registration installs a [keyboard navigation filter](crates/kit/src/navigation.rs) that skips disabled Kit controls on Tab and Shift+Tab.

| Recipe family | Sizes (logical px) | Typography / Icon | Corner radius |
| --- | --- | --- | --- |
| `KitButtonXs` / `Sm` / `KitButton` / `Lg` | Height `24` / `28` / `32` / `36` | Geist Medium `12` / `12.8` / `14` / `14` | `8` / `8` / `10` / `10` |
| `KitIconButtonXs` / `Sm` / `KitIconButton` / `Lg` | Square `24` / `28` / `32` / `36` | Icon `12` / `16` / `16` / `16` | `8` / `8` / `10` / `10` |
| `KitLabelCaption` / `KitLabel` / `Muted` / `Title` | `Fit` (`line_spacing: 1.0`) | Geist `12` (400) / `14` (500) / `14` (400) / `16` (600) | — |
| `KitIconXs` / `Sm` / `KitIcon` / `Lg` | Square `12` / `14` / `16` / `20` | 24×24 Lucide stroke (`stroke-width="2"`) | — |
| `KitDivider` / `KitDividerVertical` | `1px` hairline (`Fill` along axis) | Optional `12px` Geist Regular inline caption | — |
| `KitTextInputSm` / `KitTextInput` / `Lg` | Height `28` / `32` / `36` (`Fill` width) | Geist Regular `12.8` / `14` / `14` | `8` / `10` / `10` |
| `KitTextArea` (`features = ["forms"]`) | Min height `64` (`default 84`, `min_rows: 3`, `10×8` pad) | Geist Regular `14` (`line_spacing: 1.35`) | `10` |
| `KitPasswordInput` (`features = ["forms"]`) | Height `32` (`Fill` width, `24×24` reveal button) | Geist Regular `14` + `16px` `eye` / `eye-off` | `10` (toggle `8`) |
| `KitNumberInput` (`features = ["forms"]`) | Height `32` (`Fill` width, two `24×24` steppers) | Geist Regular `14` + `14px` `minus` / `plus` | `10` (stepper `7`) |
| `KitRadioGroup` / `Horizontal` (`features = ["forms"]`) | `16×16` circle (`8×8` inner dot, `8` / `16px` gap) | Geist Medium `14` | Circle (`8`) |
| `KitSlider` (`features = ["forms"]`) | Height `20` (`4px` track, `12×12` thumb) | Quantized `Role::Slider` `RangeValue` | Track `2` / Thumb `6` |
| `KitSearchInput` (`features = ["forms"]`) | Height `32` (`Fill` width, `24×24` clear button) | Geist Regular `14` + `16px` `search` / `14px` `close` | `10` (clear `8`) |
| `KitComboBox` (`features = ["forms"]`) | Height `32` (`24×24` clear + chevron; `28px` rows, `4px` popup pad) | Geist Regular `14` + `14px` `close` / `15px` chevron | `10` (popup `10`, item `8`) |
| `KitForm` (`features = ["forms"]`) | `Fill` × `Fit` (`16px` field gap, `8px` footer gap, `12×10` alert pad) | `14px` Regular `Role::Alert` banner + coordinated field errors | `10` (alert banner) |
| `KitCheckBox` | `16×16` box (`14×14` mark, `8px` gap) | Geist Medium `14` | `4` |
| `KitSwitchSm` / `KitSwitch` | `24×14` (`12` thumb) / `32×18` (`16` thumb) | Geist Medium `14` (`8px` gap) | Pill (`7` / `9`) |
| `KitField` | `Fill` × `Fit` (`6px` vertical gap) | `14px` Medium label + `32px` input + `14px` Regular description/error | `10` (input) |
| `KitSelectSm` / `KitSelect` | Trigger `28` / `32`; item `28` (`4px` popup pad) | Geist Regular `12.8` / `14` + `16px` chevron | `8` / `10` (popup `10`, item `8`) |
| `KitPopover` (`features = ["overlays"]`) | Default `288` (`min 160`, `10px` pad/gap, `4px` offset) | `14px` Medium title + `14px` Regular description | `10` |
| `KitContextMenu` (`features = ["overlays"]`) | Min `144` (`max 320`, `4px` pad, `28px` rows, `9px` sep) | Geist Regular `14` + `12px` shortcut / `14px` chevron | `10` (item `8`) |
| `KitToast` / `KitToaster` (`features = ["feedback"]`) | Card `356` (`14×12` pad, `10px` gap, `8px` stack gap) | `14px` Medium title + `12.8px` Regular description + `16px` tone icon | `10` (action/close `7`) |
| `KitAlert` + `Info`/`Success`/`Warning`/`Destructive` (`features = ["feedback"]`) | `Fill` × `Fit` (`12×10` pad, `10px` col gap, `< 360px` / `200%` action wrap) | `14px` Medium title + `14px` Regular body + `16px` tone icon | `10` |
| `KitBadge` + `Secondary`/`Outline`/`Destructive`/`Button` (`features = ["feedback"]`) | Height `20` (`8px` pad, max `180px`, `99+` visual / exact a11y) | Geist Medium `12` | Pill (`10`) |
| `KitProgress` (`features = ["feedback"]`) | `Fill` × `Fit` (`4px` track, `8px` header gap, reduced-motion static halt) | `14px` Medium label + `14px` Regular percent | Track `2` |
| `KitEmptyState` (`features = ["feedback"]`) | `Fill` × `Fit` (`24×28` pad, `36×36` icon badge, `32px` CTA, dashed border) | `14px` Medium title + `13.5px` Regular description + `18px` mode icon | `12` (icon box `10`) |
| `KitToolbar` (`features = ["workbench"]`) | Height `36` (`6px` pad, `28px` action/overflow buttons, `1px` vertical sep) | Geist Medium `13` + `16px` `ellipsis` | `10` (button `7`) |
| `KitTabs` / `KitTabsLine` (`features = ["workbench"]`) | Height `32` (`3px` pad, `26px` tab pill, `6px` dirty dot, `16×16` close) | Geist Medium `13` + `12px` `close` | `10` (tab `7`) |
| `KitSidebar` (`features = ["workbench"]`) | Expanded `224` ↔ collapsed `48` rail (`32px` items, `28px` group headers) | Geist Medium `13` + `16px` Lucide icons + `11px` badge | `12` (item `8`) |
| `KitSplitPane` / `Vertical` (`features = ["workbench"]`) | `Fill` × `Fill` (`8px` hit bar, `1px` hairline, `4×24` centered grip pill) | `Role::Splitter` (`RangeValue` percent) | Grip `2` |
| `KitCommandPalette` (`features = ["workbench"]`) | Card `480` (`4px` pad, `32px` search bar, `28px` rows, max list `288px`) | `14px` Regular item + `12px` Medium group/shortcut | `12` (search/item `8`) |
| `KitShortcutRecorder` (`features = ["workbench"]`) | Height `32` (`Fill` width, `22px` `<kbd>` keycap, `22px` inline actions) | `14px` Medium label + `12px` Medium keycap (`⌃⌥⇧⌘` / `Ctrl+Shift`) | `10` (keycap `6`) |
| `KitBreadcrumb` (`features = ["workbench"]`) | Height `28` (`24px` link/ellipsis buttons, `6px` gap, `14px` chevron) | Geist Regular/Medium `13` + `16px` `ellipsis` | Link/ellipsis `6` |
| `KitVirtualList` (`features = ["data"]`) | `Fill` × `288` (`4px` pad, `>= 28px` variable rows, `overscan: 3`, `6px` thumb) | `13.5px` Medium title + `12px` Regular wrapped subtitle | `10` (row `8`) |
| `KitTreeView` (`features = ["data"]`) | `Fill` × `288` (`4px` pad, `30px` rows, `16px/level` indent, `14px` chevron) | `13.5px` Regular/Medium + `16px` folder/file/error icons | `10` (row `7`) |
| `KitTable` (`features = ["data"]`) | `Fill` × `Fit` (`40px` header, `38px` rows/footer, `10px` cell pad) | `13.5px` Medium header/footer + Regular cells + `12.5px` caption | `10` (action `7`) |
| `KitDataGrid` (`features = ["data"]`) | `Fill` × `312` (`36px` sticky header, `34px` pooled rows, `28px` cell editor) | `13px` Regular cells + `12.5px` Medium header + `6px` scrollbars | `10` |
| `KitPagination` (`features = ["data"]`) | `Fit` × `32` (`32px` Ghost/Outline page links, `4px` gap) | Geist Medium `13.5` (`1`-indexed pages + `…` ellipsis) | `10` |
| `KitDockLayout` (`features = ["dock"]`) | `Fill` × `360` (`32px` tab bar, `26px` tab pill, `8px` splitter, `Dock ▾` menu) | `13px` Medium tab + `13.5px` Medium panel header + `12.5px` recovery banner | `10` (tab `7`) |
| `KitCanvasViewport` (`features = ["graph"]`, experimental) | `Fill` × `320` (`24px` fit pad, adaptive dot grid, `0×0`-safe rebased camera) | `10pt` SemiBold node title + `8.75pt` Regular subtitle + `7.75pt` badge | `12` (node `10`) |
| `KitNodeGraph` (`features = ["graph"]`, experimental) | `Fill` × `360` (`54px` node header, `26px` port rows, `12lpx` port pick, `10lpx` wire pick) | `10pt` SemiBold title + `8.5pt` subtitle + `8pt` port + `7.5pt` badge | `12` (node `10`, hub `5.5`) |
| `KitMiniMap` (`features = ["graph"]`, experimental) | `176` × `118` (`8px` pad, `1.4px` lens stroke, frozen-drag envelope) | `8.5pt` Regular empty-graph caption | `10` (node `2`, lens `3`) |
| `KitGraphControls` (`features = ["graph"]`, experimental) | `Fit` × `36` (`4px` pad, five `28×28` Ghost icon buttons, `52px` readout) | `12px` Medium tabular zoom readout + `16px` Lucide icons | `10` (button `8`) |
| `KitInlineRename` (`features = ["workbench"]`) | `Fill` × `Fit` (`28px` Ghost trigger / `28px` `KitTextInputSm`, `4px` err gap) | Geist Medium/Regular `12.8` + `12px` error caption | `8` |
| `KitPropertyGrid` (`features = ["inspector"]`) | `Fill` × `Fit` (`12px` pad, `10px` row gap, `Mixed` zero-write rows) | `13px` Medium label + `11.7px` `Mixed`/read-only note | `10` |
| `KitInspectorPanel` (`features = ["inspector"]`) | `Fill` × `Fit` (`12px` pad, `26px` Apply/Discard/Switch actions, group pills) | `14px` SemiBold header + `12px` dirty-switch guard banner | `12` (banner `8`) |
| `KitMarkdownView` (`features = ["rich-text"]`) | `Fill` × `Fit` (`16px` pad, `12px` block gap, `10px` code card pad) | `18`/`15.3px` SemiBold headings + `13.7px` body + `12.3px` code | `12` (code `8`) |
| `KitDrawer` / `Left` / `Bottom` (`features = ["adaptive"]`) | Side `360` / Bottom `320` (`20px` pad, `40×4` pill, `>= 900px` docked) | `16px` SemiBold title + `14px` Regular description | `14` |
| `KitNavigationStack` (`features = ["adaptive"]`) | `Fill` × `308` (`42px` header, `28px` Back pill, `34px` virtual rows) | `14px` SemiBold route title + `13.5px` Medium rows + `12px` depth | `12` (row `8`) |
| `KitDatePicker` / `Range` (`features = ["pickers"]`) | Height `32` (`268×266` 6×7 calendar popup, `34×31` day cells) | Geist Regular `14` + `16px` `calendar` + `13px` day grid | `10` (cell `7`) |
| `KitTimePicker` / `12h` (`features = ["pickers"]`) | Height `32` (`212px` virtualized slot popup, `28px` rows) | Geist Regular `14` + `16px` `clock` + `13.3px` slots | `10` (row `7`) |
| `KitColorPicker` (`features = ["pickers"]`) | Height `32` (`32×32` swatch, `264×236` SV/Hue/Alpha studio popup) | Geist Regular `14` + `12.7px` sRGB/alpha readout | `10` (swatch `8`) |
| `KitTagInput` (`features = ["pickers"]`) | `Fill` × `Fit` (`24px` removable chips, `6px` gap, IME-safe editor) | Geist Regular `12.8` input + `12px` chip label + `11px` `close` | `10` (chip `6`) |
| `KitSkeleton` / `Circle` / `Text` / `Region` (`features = ["feedback"]`) | Bar `Fill` × `20` / Circle `40×40` / Text `15` (`reserved_height` `0px` shift) | Decorative (`States::HIDDEN`, `0` Tab stops; `Region` owns `States::BUSY`) | `8` / Circle / `6` |
| `KitFileDrop` (`features = ["dropzone"]`) | `Fill` × `Fit` (`18×16` pad, `30px` picker button & queued rows, dashed border) | `14px` Medium title + `12px` caption/reject + `20px` `upload` / `14px` `file` | `12` (row `8`) |
| `KitTooltip` | `Fit` (`12×6` pad, `6px` gap, max `260px`) | Geist Regular `12` | `8` |
| `KitDialog` + `KitHost` | Card `420` (`20px` pad, `16px` gap); host `0×0` | `16px` SemiBold title + `14px` Regular description | `14` |

See [theme mapping](crates/kit/src/theme.rs), [component modules](crates/kit/src/components), [KitText font strikes](crates/kit/resources/fonts/README.md) and [bundled Lucide icons](crates/kit/resources/icons/README.md). The [Button measurement protocol](tests/visual/README.md) documents 99.693% exact RGB matches on the original 14 resting-state regions and 99.738% on 22 independent ones at 2× on Apple Silicon.

## Verify

```sh
nix flake check --no-update-lock-file
nix develop --command cargo test --workspace --locked
nix develop --command cargo clippy --workspace --all-targets --locked -- -D warnings
nix develop --command cargo test --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example navigation
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example foundation
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example forms
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example overlays
nix develop --command cargo run --locked --manifest-path tests/fixtures/kit-only/Cargo.toml --example settings
nix develop --command python3 -m unittest discover -s tests/visual
nix develop --command scripts/check-ui
```

Close interactive samples to continue. The [independent fixtures](tests/fixtures/kit-only/examples) exercise the native library with only the public Kit dependency. `scripts/check-ui` requires a graphical session and installs the matching Makepad Remote CLI under `target/tools`. It checks the Button geometry, focus and activation, compares the two sets of reference captions, then covers `foundation`, `forms`, `overlays` and `settings` at both 2× and 1.25×.

## Scope and licensing

[Component backlog](docs/components.csv) tracks staged targets, [64-item release audit](docs/release-audit.md) maps every component and stability tier (`26 Stable`, `26 Preview`, `4 Experimental`, `8 Candidate`), [candidate experiments](docs/candidates.md) documents `K-057`..`K-064`, [migration guide](docs/migration.md) records the two-round `v0.1 -> v0.3 -> v0.5` upgrade and rollback rehearsal, and [compatibility matrix](docs/compatibility.md) separates verified Apple Silicon macOS native and WebAssembly (`wasm32-unknown-unknown` / WebGL2) evidence from pending Linux, Windows and mobile hardware checks. Two standalone external consumer workspaces ([lite-settings](tests/consumers/lite-settings) and [studio-workspace](tests/consumers/studio-workspace)) maintain independent `Cargo.lock` files alongside `tests/fixtures/kit-only`. See [CHANGELOG.md](CHANGELOG.md) and [CONTRIBUTING.md](CONTRIBUTING.md). Note that workspace packages remain `publish = false` (not yet published to `crates.io`; consume via local `path` or pinned Git `rev`). Original code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). [Geist](crates/kit/resources/fonts/OFL.txt) is covered by SIL OFL 1.1. Bundled icons from [Lucide](crates/kit/resources/icons/LICENSE-lucide) are ISC-licensed. The [reference UI](tests/visual/LICENSE-shadcn) is MIT-licensed.
